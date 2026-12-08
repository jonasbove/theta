//! `GET /api/v1/events/{id}/host-groups`: the groups behind an event the
//! viewer cannot open (#23).
//!
//! The snapshot has two events, both in a public, open, top-level group
//! (the replay holds those for every persona). The arms it does not have
//! are made here, each test in its own clone of the snapshot: an event in a
//! private group, in a secret group, in a members-only sub-group, one shared
//! by several groups, a deleted event, an event whose host group is deleted
//! and an event with no group at all. The original's own tests of the route
//! (`backend/test/api-v1-events.test.ts`, run over HTTP by the suite gate)
//! are the other half of the proof.
//!
//! NEEDS the replay template (`rust/scripts/replay/setup-template.sh`). The
//! people and groups are in `slice0.rs`'s header and
//! `rust/scripts/replay/personas.mts`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::Response;
use base64::Engine;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use theta_server::config::Settings;
use theta_server::crypto::KeyRing;
use theta_server::db;
use theta_server::events::get_host_groups;
use theta_server::request::{self, Incoming};
use theta_server::session::Freshness;
use theta_server::shared_state::SharedState;
use theta_server::{AppState, Error};

fn env(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_owned())
}
fn url(user: &str, password: &str, database: &str) -> String {
    format!(
        "postgres://{user}:{password}@{}:{}/{database}",
        env("REPLAY_PGHOST", "127.0.0.1"),
        env("REPLAY_PGPORT", "5432")
    )
}
fn admin_url(database: &str) -> String {
    url(
        &env("REPLAY_ADMIN_USER", "theta"),
        &env("REPLAY_ADMIN_PASSWORD", "theta"),
        database,
    )
}

/// `replayToken` in make-fixtures.mts.
fn token(persona: &str) -> String {
    let digest = Sha256::digest(format!("theta-replay-session:{persona}"));
    format!(
        "k1.{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest)
    )
}

/// A private clone of the snapshot, dropped when the test ends.
struct World {
    name: String,
    state: AppState,
    admin: PgPool,
}

impl World {
    async fn new(test: &str) -> Self {
        let name = format!("theta_rust_events_{}_{test}", std::process::id());
        let template = env("REPLAY_TEMPLATE_DB", "theta_replay_template");
        let mut root = PgConnection::connect(&admin_url("postgres"))
            .await
            .expect("Postgres is not reachable: run `docker compose up -d`");
        sqlx::query(&format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))
            .execute(&mut root)
            .await
            .unwrap();
        // The template can be busy for a moment when tests start together.
        let mut attempt = 0;
        loop {
            match sqlx::query(&format!("CREATE DATABASE {name} TEMPLATE {template}"))
                .execute(&mut root)
                .await
            {
                Ok(_) => break,
                Err(e) if attempt < 80 && e.to_string().contains("being accessed") => {
                    attempt += 1;
                    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                }
                Err(e) => panic!(
                    "cannot clone {template} (run rust/scripts/replay/setup-template.sh): {e}"
                ),
            }
        }
        let app = url(
            &env("REPLAY_APP_USER", "theta_app"),
            &env("REPLAY_APP_PASSWORD", "theta_app"),
            &name,
        );
        let pool = PgPoolOptions::new()
            .max_connections(4)
            .connect(&app)
            .await
            .unwrap();
        db::refuse_privileged_role(&pool).await.unwrap();
        let admin = PgPoolOptions::new()
            .max_connections(2)
            .connect(&admin_url(&name))
            .await
            .unwrap();
        Self {
            name,
            state: AppState {
                pool,
                keys: std::sync::Arc::new(KeyRing::dev(b"dev-insecure-master-key-00000000")),
                settings: Settings::default(),
                shared: SharedState::off(),
            },
            admin,
        }
    }

    async fn group(&self, name: &str) -> i64 {
        sqlx::query_scalar("select id from groups where name = $1")
            .bind(name)
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    /// A new event, hosted by `hosts` in this order (each a moment after the
    /// one before, so the order is the hosting order and not the ids').
    async fn event(&self, hosts: &[&str]) -> i64 {
        let author: i64 =
            sqlx::query_scalar("select id from users where email = 'mette@theta.test'")
                .fetch_one(&self.admin)
                .await
                .unwrap();
        let id: i64 = sqlx::query_scalar(
            // A groupless event is public and open by its own check
            // (`events_groupless_shape`); one with hosts is private here.
            "INSERT INTO events (author_id, title, starts_at, is_private, groupless, is_public, open_signup)
             VALUES ($1, 'Lukket arrangement', '2099-06-01T10:00:00Z', NOT $2, $2, $2, $2) RETURNING id",
        )
        .bind(author)
        .bind(hosts.is_empty())
        .fetch_one(&self.admin)
        .await
        .unwrap();
        for (at, host) in hosts.iter().enumerate() {
            let group = self.group(host).await;
            sqlx::query(
                "INSERT INTO event_groups (event_id, group_id, created_at)
                 VALUES ($1, $2, '2026-01-01T00:00:00Z'::timestamptz + make_interval(secs => $3))",
            )
            .bind(id)
            .bind(group)
            .bind(at as f64)
            .execute(&self.admin)
            .await
            .unwrap();
        }
        id
    }

    async fn admin_sql(&self, sql: &str) {
        sqlx::raw_sql(sql).execute(&self.admin).await.unwrap();
    }

    /// The route as `who` ("anonymous" or a persona) for `id`, through
    /// `request::answer` as the front door reaches it.
    async fn answer(&self, who: &str, id: &str) -> Result<Response, Error> {
        let mut headers = HeaderMap::new();
        if who != "anonymous" {
            headers.insert(
                "cookie",
                HeaderValue::from_str(&format!("_t={}", token(who))).unwrap(),
            );
        }
        let incoming = Incoming {
            method: &Method::GET,
            path: "/api/v1/events/x/host-groups",
            headers: &headers,
            peer: std::net::Ipv4Addr::LOCALHOST.into(),
        };
        request::answer(&self.state, &incoming, Freshness::MayBeCached, |caller| {
            get_host_groups(&self.state, caller, id)
        })
        .await
    }

    async fn host_groups(&self, who: &str, id: &str) -> (StatusCode, String) {
        let response = self.answer(who, id).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    /// The names `who` is told, in order; `None` for the 404.
    async fn named(&self, who: &str, event: i64) -> Option<Vec<String>> {
        let (status, body) = self.host_groups(who, &event.to_string()).await;
        match status {
            StatusCode::NOT_FOUND => {
                assert_eq!(stable(&body), NOT_FOUND, "{who} on {event}");
                None
            }
            StatusCode::OK => {
                let doc: Value = serde_json::from_str(&body).unwrap();
                let rows = doc["data"].as_array().unwrap();
                Some(
                    rows.iter()
                        .map(|row| {
                            // `slug` is the id as text, whatever the group's slug.
                            assert_eq!(row["slug"], json!(row["id"].as_i64().unwrap().to_string()));
                            assert_eq!(row.as_object().unwrap().len(), 3, "{row}");
                            row["name"].as_str().unwrap().to_owned()
                        })
                        .collect(),
                )
            }
            other => panic!("{who} on {event}: {other} {body}"),
        }
    }

    async fn drop(self) {
        self.state.pool.close().await;
        self.admin.close().await;
        let mut root = PgConnection::connect(&admin_url("postgres")).await.unwrap();
        sqlx::query(&format!(
            "DROP DATABASE IF EXISTS {} WITH (FORCE)",
            self.name
        ))
        .execute(&mut root)
        .await
        .unwrap();
    }
}

/// The body with its one random part, the request id, blanked.
fn stable(body: &str) -> String {
    let at = body.find("\"requestId\":\"").unwrap() + 13;
    format!("{}…{}", &body[..at], &body[at + 16..])
}

const NOT_FOUND: &str = r#"{"error":{"code":"notFound","message":"Blev ikke fundet.","fields":null,"retryAfter":null},"meta":{"requestId":"…"}}"#;

const PUBLIC: &str = "Haveklubben Østerbro";
const PRIVATE: &str = "Digitale frivillige";
const SECRET: &str = "Planlægning af sommerfesten";
/// Private, members-only sub-group of the public group.
const BOARD: &str = "Bestyrelsen";
/// Soft-deleted.
const GONE: &str = "Nedlagt forening";

fn names(list: &[&str]) -> Option<Vec<String>> {
    Some(list.iter().map(|name| (*name).to_owned()).collect())
}

/// A public or a private group is named to everybody, the anonymous viewer
/// included: the page is for the people who may not open the event.
#[tokio::test]
async fn a_public_or_private_host_is_named_to_everybody() {
    let w = World::new("named").await;
    for host in [PUBLIC, PRIVATE] {
        let event = w.event(&[host]).await;
        for who in [
            "anonymous",
            "mette",
            "ole",
            "karin",
            "stig",
            "pernille",
            "bent",
            "erik",
        ] {
            assert_eq!(w.named(who, event).await, names(&[host]), "{who} on {host}");
        }
    }
    w.drop().await;
}

/// A SECRET group is never named to someone outside it: not to a stranger,
/// not to platform staff outside it, not to the anonymous viewer, not to a
/// pending, invited, banned or expelled person. Its own members are told.
#[tokio::test]
async fn a_secret_host_is_named_to_its_members_only() {
    let w = World::new("secret").await;
    let event = w.event(&[SECRET]).await;
    for who in [
        "anonymous",
        "ole",
        "stig",
        "anne",
        "pernille",
        "ida",
        "bent",
        "erik",
    ] {
        assert_eq!(w.named(who, event).await, None, "{who}");
    }
    for who in ["mette", "karin", "mads"] {
        assert_eq!(w.named(who, event).await, names(&[SECRET]), "{who}");
    }
    w.drop().await;
}

/// A members-only sub-group is named to the members of its parent and its
/// own, never outside its parent: not to the anonymous viewer, a stranger to
/// the parent, or platform staff outside both.
#[tokio::test]
async fn a_members_only_sub_group_is_not_named_outside_its_parent() {
    let w = World::new("subgroup").await;
    let event = w.event(&[BOARD]).await;
    for who in ["anonymous", "pernille", "stig", "karin"] {
        assert_eq!(w.named(who, event).await, None, "{who}");
    }
    for who in ["mette", "ole", "anne", "asta"] {
        assert_eq!(w.named(who, event).await, names(&[BOARD]), "{who}");
    }
    w.drop().await;
}

/// An event shared by several groups names each one the viewer may be told
/// about, in the order the groups came to host it (not the ids' order).
#[tokio::test]
async fn a_shared_event_names_each_host_the_viewer_may_know_in_hosting_order() {
    let w = World::new("shared").await;
    let event = w.event(&[PRIVATE, SECRET, PUBLIC]).await;
    assert_eq!(
        w.named("mette", event).await,
        names(&[PRIVATE, SECRET, PUBLIC])
    );
    assert_eq!(
        w.named("karin", event).await,
        names(&[PRIVATE, SECRET, PUBLIC])
    );
    for who in ["anonymous", "ole", "stig"] {
        assert_eq!(
            w.named(who, event).await,
            names(&[PRIVATE, PUBLIC]),
            "{who}"
        );
    }
    // The other way round, so the order is not an accident of the ids.
    let reversed = w.event(&[PUBLIC, PRIVATE]).await;
    assert_eq!(w.named("ole", reversed).await, names(&[PUBLIC, PRIVATE]));
    w.drop().await;
}

/// A deleted event, an unknown id, an event with no group and one whose only
/// host is a deleted group are the same 404, for everybody.
#[tokio::test]
async fn what_is_not_there_is_one_404() {
    let w = World::new("missing").await;
    let deleted = w.event(&[PUBLIC]).await;
    w.admin_sql(&format!(
        "UPDATE events SET deleted_at = now() WHERE id = {deleted}"
    ))
    .await;
    let groupless = w.event(&[]).await;
    let host_gone = w.event(&[GONE]).await;
    let unknown = 999_999_999_999_999_i64;
    for who in ["anonymous", "mette", "anne", "karin", "stig"] {
        for event in [deleted, groupless, host_gone, unknown] {
            assert_eq!(w.named(who, event).await, None, "{who} on {event}");
        }
    }
    w.drop().await;
}

/// A deleted host is left out of a list that still has another.
#[tokio::test]
async fn a_deleted_host_is_left_out() {
    let w = World::new("hostgone").await;
    let event = w.event(&[GONE, PUBLIC]).await;
    for who in ["anonymous", "anne", "mette"] {
        assert_eq!(w.named(who, event).await, names(&[PUBLIC]), "{who}");
    }
    w.drop().await;
}

/// The id is the operation's integer; anything else is not this handler's
/// to read, and it says so instead of guessing.
#[tokio::test]
async fn an_id_that_is_not_a_number_is_left_to_the_original() {
    let w = World::new("badid").await;
    let answer = w.answer("anonymous", "abc").await;
    assert!(answer.is_err());
    w.drop().await;
}
