//! `GET /email-preferences/{token}` against a real database: the token in
//! the path is the whole credential (`signed`). Whose switches are read is
//! the token's alone; every way a token can be wrong is the same 404; and the
//! read writes nothing.
//!
//! Every request goes through the wired table (`Route::accept`, then
//! `Route::answer`), as the front door sends it.
//!
//! NEEDS the replay template (`rust/scripts/replay/setup-template.sh`), like
//! `tests/slice0.rs`, whose module comment lists the snapshot's personas. No
//! persona has a stored preferences row there; the tests that need one make
//! it in their own clone.
//!
//! The harness below is a cut-down copy of the one in `tests/slice0.rs`, as
//! in `tests/group_rules.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use base64::Engine;
use chrono::Utc;
use sha2::{Digest, Sha256};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use std::collections::HashMap;
use theta_server::AppState;
use theta_server::crypto::{KeyRing, Purpose};
use theta_server::db;
use theta_server::email_preferences::{TOKEN_TTL_SECONDS, token_for};
use theta_server::wired::Table;

const PREFS: &str = "/api/v1/email-preferences/{token}";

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

fn dev_ring() -> KeyRing {
    KeyRing::dev(b"dev-insecure-master-key-00000000")
}

/// A private clone of the snapshot, dropped when the test ends.
struct World {
    name: String,
    state: AppState,
    admin: PgPool,
    table: Table,
}

impl World {
    async fn new(test: &str) -> Self {
        let name = format!("theta_rust_email_{}_{test}", std::process::id());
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
                Err(e) if attempt < 40 && e.to_string().contains("being accessed") => {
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
                keys: std::sync::Arc::new(dev_ring()),
                shared: theta_server::shared_state::SharedState::off(),
                settings: Default::default(),
            },
            admin,
            table: Table::committed().unwrap(),
        }
    }

    async fn user(&self, persona: &str) -> i64 {
        sqlx::query_scalar("select id from users where email = $1")
            .bind(format!("{persona}@theta.test"))
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    /// A link as a mail carries it, minted now.
    async fn link(&self, persona: &str) -> String {
        token_for(
            &self.state.keys,
            self.user(persona).await,
            Utc::now().timestamp(),
        )
    }

    /// The route's answer to `GET /email-preferences/{token}`.
    async fn prefs(&self, headers: &HeaderMap, token: &str) -> (StatusCode, String) {
        let route = self.table.route(&Method::GET, PREFS).unwrap();
        let target = PREFS.replace("{token}", token);
        let path = HashMap::from([("token".to_owned(), token.to_owned())]);
        let call = route
            .accept(&target.parse().unwrap(), &path, headers)
            .unwrap_or_else(|why| panic!("{target}: goes to the original: {why}"));
        let response = route
            .answer(&self.state, &call, std::net::Ipv4Addr::LOCALHOST.into())
            .await
            .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    /// `data` of a 200, as written (in the document's key order).
    async fn data(&self, headers: &HeaderMap, token: &str) -> String {
        let (status, body) = self.prefs(headers, token).await;
        assert_eq!(status, StatusCode::OK, "{token}: {body}");
        let data = body.strip_prefix(r#"{"data":"#).unwrap();
        data[..data.find(r#","meta":"#).unwrap()].to_owned()
    }

    /// What the read could have written: every preferences row, and every
    /// session's and account's last-seen stamp.
    async fn written(&self) -> String {
        sqlx::query_scalar(
            "select concat_ws(' | ',
               (select string_agg(p::text, ',' order by p.id) from notification_preferences p),
               (select string_agg(s.id || ':' || coalesce(s.last_seen_at::text, '-'), ',' order by s.id) from sessions s),
               (select string_agg(u.id || ':' || coalesce(u.last_seen_at::text, '-'), ',' order by u.id) from users u))",
        )
        .fetch_one(&self.admin)
        .await
        .unwrap()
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

/// `replayToken` in make-fixtures.mts.
fn session_token(persona: &str) -> String {
    let digest = Sha256::digest(format!("theta-replay-session:{persona}"));
    format!(
        "k1.{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest)
    )
}
/// The persona's session cookie; `anon` is nobody.
fn cookie(persona: &str) -> HeaderMap {
    let mut map = HeaderMap::new();
    if persona != "anon" {
        let value = format!("_t={}", session_token(persona));
        map.insert("cookie", HeaderValue::from_str(&value).unwrap());
    }
    map
}
/// The body with its one random part, the request id, blanked.
fn stable(body: &str) -> String {
    let at = body.find("\"requestId\":\"").unwrap() + 13;
    format!("{}…{}", &body[..at], &body[at + 16..])
}

const NOT_FOUND: &str = r#"{"error":{"code":"notFound","message":"Blev ikke fundet.","fields":null,"retryAfter":null},"meta":{"requestId":"…"}}"#;
const DEFAULTS: &str = r#"{"emailActivity":false,"emailReactions":false,"emailMentions":false,"emailGroups":false,"emailEvents":false,"emailModeration":false,"emailMessages":true,"emailPosts":false,"emailInvites":false,"emailNews":false,"dailyDigest":true}"#;

/// Ole's stored row: every switch the other way round from the defaults,
/// and the news opted into (a time, not a switch).
async fn store_oles_row(w: &World) {
    sqlx::query(
        "insert into notification_preferences (user_id, email_activity, email_reactions,
           email_mentions, email_groups, email_events, email_moderation, email_messages,
           email_posts, email_invites, daily_digest, news_email_opt_in_at, push_activity)
         values ($1, true, true, true, true, true, true, false, true, true, false, now(), false)",
    )
    .bind(w.user("ole").await)
    .execute(&w.admin)
    .await
    .unwrap();
}

#[tokio::test]
async fn the_token_alone_decides_whose_switches_are_read() {
    let w = World::new("whose").await;
    store_oles_row(&w).await;
    let mette = w.link("mette").await;
    let ole = w.link("ole").await;
    let oles = r#"{"emailActivity":true,"emailReactions":true,"emailMentions":true,"emailGroups":true,"emailEvents":true,"emailModeration":true,"emailMessages":false,"emailPosts":true,"emailInvites":true,"emailNews":true,"dailyDigest":false}"#;

    // With no session, the session of the token's member, somebody else's,
    // and staff's: the token's member's switches every time.
    for who in ["anon", "mette", "ole", "karin", "stig"] {
        let headers = cookie(who);
        assert_eq!(
            w.data(&headers, &mette).await,
            DEFAULTS,
            "mette's link as {who}"
        );
        assert_eq!(w.data(&headers, &ole).await, oles, "ole's link as {who}");
    }
    // Staff's own link reads as a plain member's: the e-mail switches only.
    for staff in ["karin", "stig"] {
        let link = w.link(staff).await;
        assert_eq!(w.data(&cookie(staff), &link).await, DEFAULTS, "{staff}");
    }
    w.drop().await;
}

#[tokio::test]
async fn every_wrong_token_is_the_same_404() {
    let w = World::new("wrong").await;
    let keys = dev_ring();
    let mette = w.user("mette").await;
    let now = Utc::now().timestamp();
    let good = token_for(&keys, mette, now);
    let expires = now + TOKEN_TTL_SECONDS;
    let payload = format!("email-preferences:{mette}:{expires}");
    // The signature's first character changed: six bits of the MAC, not the
    // last character's spare ones.
    let (head, signature) = good.split_at(good.rfind('.').unwrap() + 1);
    let first = if signature.starts_with('A') { 'B' } else { 'A' };
    let flipped = format!("{head}{first}{}", &signature[1..]);
    // Ole's id with Mette's signature.
    let ole = w.user("ole").await;
    let swapped = good.replacen(&mette.to_string(), &ole.to_string(), 1);
    // Another ring's key under the same key id.
    let foreign = KeyRing::dev(b"another-master-key-0000000000000");

    let wrong = [
        ("malformed", "not.a.token".to_owned()),
        ("flipped byte", flipped),
        (
            "another purpose",
            format!(
                "{mette}.{expires}.{}",
                keys.sign_with_key_id(Purpose::MediaUrl, &payload)
            ),
        ),
        ("another key id", good.replacen(".k1.", ".k2.", 1)),
        ("another key", token_for(&foreign, mette, now)),
        (
            "expired",
            token_for(&keys, mette, now - TOKEN_TTL_SECONDS - 1),
        ),
        ("another member", swapped),
        ("a deleted account", w.link("dorte").await),
        (
            "no such account",
            token_for(&keys, 999_999_999_999_999, now),
        ),
    ];
    for (why, token) in &wrong {
        for who in ["anon", "mette"] {
            let (status, body) = w.prefs(&cookie(who), token).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{why} as {who}: {body}");
            assert_eq!(stable(&body), NOT_FOUND, "{why} as {who}");
        }
    }
    // The same token, intact, is Mette's.
    assert_eq!(w.data(&cookie("anon"), &good).await, DEFAULTS);
    w.drop().await;
}

#[tokio::test]
async fn the_read_writes_nothing() {
    let w = World::new("stamps").await;
    store_oles_row(&w).await;
    let before = w.written().await;
    for persona in ["mette", "ole", "stig"] {
        let link = w.link(persona).await;
        w.data(&cookie("anon"), &link).await;
    }
    let (status, _) = w.prefs(&cookie("anon"), "not.a.token").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(w.written().await, before, "no row created, no stamp moved");
    w.drop().await;
}
