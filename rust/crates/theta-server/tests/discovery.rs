//! `GET /group-count` against a real database: the count under the LISTED
//! rule for every session of the snapshot; `parent`, `q` and `public` for the
//! five viewers who differ; who a secret group counts for; a parent the
//! viewer may not open; and the search word, read as the original reads it.
//!
//! Every request goes through the wired table (`Route::accept`, then
//! `Route::answer`), so the query string is read the way the front door reads
//! it. A word the front door leaves to the original (a space, a quote, a
//! Danish letter from a browser: they arrive escaped) is counted through
//! `count_listed_groups` instead, with the word as the original decodes it.
//!
//! EVERY NUMBER HERE IS THE ORIGINAL'S. The same rows (`furnish`) were put in
//! a clone of the snapshot and the same requests sent to the front door twice,
//! once answered by Rust and once by the original
//! (`RUST_ANYTHING_UNIT_THETA_SERVER=original`): 1104 requests (52 queries as
//! each of 21 sessions, and 12 with a bearer token or a locale cookie),
//! identical answers. The escaped words were answered by the original.
//!
//! NEEDS the replay template (`rust/scripts/replay/setup-template.sh`), like
//! `tests/slice0.rs`, whose module comment lists the snapshot's groups and
//! personas (`rust/scripts/replay/personas.mts`). Besides those seven groups
//! the seed has three public ones nobody here is in (Løbeklubben Valby,
//! Fuglekiggere på Amager, Strikkecafé i Aarhus) and a secret one
//! (Begivenheder uden gruppe).
//!
//! The harness below is a cut-down copy of the one in `tests/slice0.rs`, as
//! in `tests/group_rules.rs`; sharing it is left until the tickets that are
//! editing those files in parallel have landed.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use base64::Engine;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use std::collections::HashMap;
use theta_server::AppState;
use theta_server::crypto::KeyRing;
use theta_server::db::{self, ViewerTx};
use theta_server::discovery::{GroupCount, GroupFilter, Parent, count_listed_groups};
use theta_server::openapi::Document;
use theta_server::wired::Table;

const COUNT: &str = "/api/v1/group-count";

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

/// A private clone of the snapshot, dropped when the test ends.
struct World {
    name: String,
    state: AppState,
    admin: PgPool,
    table: Table,
}

impl World {
    async fn new(test: &str) -> Self {
        let name = format!("theta_rust_discovery_{}_{test}", std::process::id());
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
        let keys = std::sync::Arc::new(KeyRing::dev(b"dev-insecure-master-key-00000000"));
        Self {
            name,
            state: AppState {
                pool,
                keys,
                shared: theta_server::shared_state::SharedState::off(),
                settings: Default::default(),
                platform: std::sync::Arc::new(theta_server::platform::Settings::from_lookup(
                    |_| None,
                    None,
                )),
            },
            admin,
            table: Table::committed().unwrap(),
        }
    }

    async fn group(&self, name: &str) -> i64 {
        sqlx::query_scalar("select id from groups where name = $1")
            .bind(name)
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    async fn user(&self, persona: &str) -> i64 {
        sqlx::query_scalar("select id from users where email = $1")
            .bind(format!("{persona}@theta.test"))
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    async fn sql(&self, statement: &str) {
        sqlx::query(statement).execute(&self.admin).await.unwrap();
    }

    /// A live group under `parent` (a group's name), as the owner of the
    /// database; its id.
    async fn add_group(
        &self,
        name: &str,
        privacy: &str,
        audience: &str,
        parent: Option<&str>,
    ) -> i64 {
        let parent = match parent {
            Some(parent) => Some(self.group(parent).await),
            None => None,
        };
        sqlx::query_scalar(
            "insert into groups (name, privacy_level, audience, parent_id)
             values ($1, $2::privacy_level, $3, $4) returning id",
        )
        .bind(name)
        .bind(privacy)
        .bind(audience)
        .bind(parent)
        .fetch_one(&self.admin)
        .await
        .unwrap()
    }

    /// What the snapshot lacks for this route: places (it has none), a
    /// description to search, and sub-groups under the two parents not
    /// everyone may open.
    async fn furnish(&self) {
        for (group, place) in [
            ("Strikkecafé i Aarhus", "kommune:0851"),
            ("Løbeklubben Valby", "postnummer:9000"),
            ("Kompostholdet", "region:1081"),
            ("Planlægning af sommerfesten", "postnummer:9200"),
        ] {
            sqlx::query("update groups set base_location = $2 where name = $1")
                .bind(group)
                .bind(place)
                .execute(&self.admin)
                .await
                .unwrap();
        }
        self.sql(
            "update groups set description = 'Vi har 100% sjov med a_b og strik'
              where name = 'Fuglekiggere på Amager'",
        )
        .await;
        // Under the private, members-only sub-group of Haveklubben.
        self.add_group(
            "Referatgruppen",
            "public_group",
            "open",
            Some("Bestyrelsen"),
        )
        .await;
        // Under the secret group.
        let secret = Some("Planlægning af sommerfesten");
        self.add_group("Madholdet", "public_group", "open", secret)
            .await;
        self.add_group("Pynteholdet", "private_group", "members_only", secret)
            .await;
    }

    /// The route's answer to `GET /group-count{query}` (`query` with its `?`).
    async fn answer(&self, who: &str, headers: &HeaderMap, query: &str) -> (StatusCode, String) {
        let route = self.table.route(&Method::GET, COUNT).unwrap();
        let target = format!("{COUNT}{query}");
        let call = route
            .accept(&target.parse().unwrap(), &HashMap::new(), headers)
            .unwrap_or_else(|why| panic!("{target}: goes to the original: {why}"));
        let response = route
            .answer(&self.state, &call, std::net::Ipv4Addr::LOCALHOST.into())
            .await
            .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(
            status == StatusCode::OK || status == StatusCode::UNPROCESSABLE_ENTITY,
            "{target} as {who}: {status} {body}"
        );
        (status, body)
    }

    /// A 200: `(total, withoutLocation)`.
    async fn count(&self, who: &str, query: &str) -> (i64, i64) {
        let (status, body) = self.answer(who, &cookie(who), query).await;
        assert_eq!(status, StatusCode::OK, "{query} as {who}: {body}");
        let json: Value = serde_json::from_str(&body).unwrap();
        // Nothing but the two numbers and the request id.
        assert_eq!(json["data"].as_object().unwrap().len(), 2, "{body}");
        (
            json["data"]["total"].as_i64().unwrap(),
            json["data"]["withoutLocation"].as_i64().unwrap(),
        )
    }

    /// The count for a search word as the original decodes it, past the
    /// front door's reading of the query string.
    async fn search(&self, who: &str, word: &str) -> (i32, i32) {
        let viewer = match who {
            "anon" => None,
            persona => Some(self.user(persona).await),
        };
        let mut tx = ViewerTx::begin(&self.state.pool, viewer).await.unwrap();
        let filter = GroupFilter {
            parent: Parent::Any,
            q: Some(word.to_owned()),
            public_only: false,
        };
        let GroupCount {
            total,
            without_location,
        } = count_listed_groups(&mut tx, &filter).await.unwrap();
        tx.commit().await.unwrap();
        (total, without_location)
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
fn token(persona: &str) -> String {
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
        let value = format!("_t={}", token(persona));
        map.insert("cookie", HeaderValue::from_str(&value).unwrap());
    }
    map
}
/// The body with its one random part, the request id, blanked.
fn stable(body: &str) -> String {
    let at = body.find("\"requestId\":\"").unwrap() + 13;
    format!("{}…{}", &body[..at], &body[at + 16..])
}

/// The five who differ: nobody; mette, in every group; ole, in the public
/// group only; karin, platform staff and in the private and the secret group;
/// stig, platform staff and in no group.
const FIVE: [&str; 5] = ["anon", "mette", "ole", "karin", "stig"];

/// `query` as each of [`FIVE`], against the original's numbers, in that order.
async fn expect_for_the_five(w: &World, query: &str, counts: [(i64, i64); 5]) {
    for (who, expected) in FIVE.into_iter().zip(counts) {
        assert_eq!(w.count(who, query).await, expected, "{query} as {who}");
    }
}

/// Every session of the snapshot, with no filter. 8 is what nobody in
/// particular finds: the five public top-level groups and the private one,
/// and the open sub-groups (Kompostholdet, Referatgruppen, Madholdet), less
/// Bestyrelsen, Nøgleholdet and Pynteholdet (members-only, from outside their
/// parent) and the two secret groups.
#[tokio::test]
async fn the_count_for_every_persona() {
    let w = World::new("personas").await;
    w.furnish().await;
    for (who, expected) in [
        ("anon", (8, 5)),
        // In every group: the secret one, and the three members-only ones.
        ("mette", (12, 8)),
        ("susanne", (12, 8)),
        ("mads", (12, 8)),
        // In the public parent: its two members-only sub-groups.
        ("ole", (10, 7)),
        ("anne", (10, 7)),
        ("asta", (10, 7)),
        ("ulla", (10, 7)),
        ("emma", (10, 7)),
        ("nuka", (10, 7)),
        ("gorm", (10, 7)),
        // Staff, in the secret group: it and its members-only sub-group.
        ("karin", (10, 6)),
        // Staff, in no group: what nobody in particular finds.
        ("stig", (8, 5)),
        // Pending, invited, banned, expelled: not members.
        ("pernille", (8, 5)),
        ("ida", (8, 5)),
        ("bent", (8, 5)),
        ("erik", (8, 5)),
        // No session that authenticates: a suspended and a deleted account,
        // a revoked and an expired session.
        ("kasper", (8, 5)),
        ("dorte", (8, 5)),
        ("jens-revoked", (8, 5)),
        ("soeren-expired", (8, 5)),
    ] {
        assert_eq!(w.count(who, "").await, expected, "{who}");
    }
    w.drop().await;
}

/// THE NEGATIVE TEST. A new secret group raises the count for its member and
/// for nobody else: not a stranger, not platform staff outside it (a site
/// admin and a site moderator), not someone who has only asked to join, not
/// the anonymous viewer.
#[tokio::test]
async fn a_secret_group_counts_for_its_member_only() {
    let w = World::new("secret").await;
    let outside = ["anon", "anne", "karin", "stig", "mette", "pernille"];
    let mut before = HashMap::new();
    for who in outside.into_iter().chain(["ole"]) {
        before.insert(who, w.count(who, "").await);
    }

    let group = w
        .add_group("Hemmelig læsekreds", "secret_group", "open", None)
        .await;
    for (who, status) in [("ole", "active"), ("pernille", "pending")] {
        sqlx::query(
            "insert into memberships (user_id, group_id, status)
             values ($1, $2, $3::membership_status)",
        )
        .bind(w.user(who).await)
        .bind(group)
        .bind(status)
        .execute(&w.admin)
        .await
        .unwrap();
    }

    let (total, without) = before["ole"];
    assert_eq!(
        w.count("ole", "").await,
        (total + 1, without + 1),
        "its member"
    );
    assert_eq!(w.count("ole", "?q=kreds").await, (1, 1));
    assert_eq!(w.count("ole", &format!("?parent={group}")).await, (0, 0));
    for who in outside {
        assert_eq!(w.count(who, "").await, before[who], "{who} is outside it");
        assert_eq!(w.count(who, "?q=kreds").await, (0, 0), "{who}");
        // "Kun offentlige" never counts it, for its member either.
        assert_eq!(w.count(who, "?public=true&q=kreds").await, (0, 0), "{who}");
    }
    assert_eq!(w.count("ole", "?public=true&q=kreds").await, (0, 0));

    // And it stops counting when it is deleted.
    sqlx::query("update groups set deleted_at = now() where id = $1")
        .bind(group)
        .execute(&w.admin)
        .await
        .unwrap();
    assert_eq!(w.count("ole", "").await, before["ole"]);
    w.drop().await;
}

/// `?parent=` and `?public=`, alone and together.
#[tokio::test]
async fn the_filters() {
    let w = World::new("filters").await;
    w.furnish().await;
    let public = w.group("Haveklubben Østerbro").await;

    expect_for_the_five(&w, "?parent=none", [(5, 3), (6, 3), (5, 3), (6, 3), (5, 3)]).await;
    expect_for_the_five(&w, "?public=true", [(7, 4), (8, 5), (8, 5), (7, 4), (7, 4)]).await;
    // The public group's sub-groups, by id and by slug: the open one for
    // anyone, the two members-only ones for its members.
    let children = [(1, 0), (3, 2), (3, 2), (1, 0), (1, 0)];
    expect_for_the_five(&w, &format!("?parent={public}"), children).await;
    expect_for_the_five(&w, "?parent=haveklubben-oesterbro", children).await;
    expect_for_the_five(
        &w,
        &format!("?parent={public}&q=ko"),
        [(1, 0), (1, 0), (1, 0), (1, 0), (1, 0)],
    )
    .await;
    expect_for_the_five(
        &w,
        "?q=have&parent=none&public=true",
        [(1, 1), (1, 1), (1, 1), (1, 1), (1, 1)],
    )
    .await;
    expect_for_the_five(
        &w,
        "?parent=haveklubben-oesterbro&q=n&public=true",
        [(1, 0), (2, 1), (2, 1), (1, 0), (1, 0)],
    )
    .await;
    w.drop().await;
}

const NOTHING: &str = r#"{"data":{"total":0,"withoutLocation":0},"meta":{"requestId":"…"}}"#;

/// A PARENT THE VIEWER MAY NOT OPEN is the parent of nothing: a 200 with
/// zeros, byte for byte what a parent that does not exist answers, so the
/// count does not say that it exists. "May open" is the PAGE rule, as the
/// group's own page: a members-only sub-group is closed to whoever is outside
/// its parent, a secret group's slug to whoever is not in it, a deleted group
/// to everyone.
#[tokio::test]
async fn a_parent_the_viewer_may_not_open_is_the_parent_of_nothing() {
    let w = World::new("parent").await;
    w.furnish().await;
    let board = w.group("Bestyrelsen").await.to_string(); // has Referatgruppen
    let secret = w.group("Planlægning af sommerfesten").await.to_string(); // has two
    let gone = w.group("Nedlagt forening").await.to_string();
    let by = |parent: &str| format!("?parent={parent}");

    // What a parent that does not exist answers (15 digits, a slug, and a
    // number a legacy id could be: the query is not the path, nothing
    // rewrites it).
    for missing in ["999999999999999", "ingen-saadan", "42"] {
        for who in ["anon", "ole", "stig"] {
            let (_, body) = w.answer(who, &cookie(who), &by(missing)).await;
            assert_eq!(stable(&body), NOTHING, "{missing} as {who}");
        }
    }
    let closed = [
        // The members-only sub-group, from outside its parent.
        ("anon", board.as_str()),
        ("pernille", &board),
        ("anon", "bestyrelsen"),
        // Platform staff open its page by id; its slug is for the listed.
        ("karin", "bestyrelsen"),
        ("stig", "bestyrelsen"),
        // The secret group by its slug, for whoever is not in it.
        ("anon", "sommerfesten"),
        ("ole", "sommerfesten"),
        ("pernille", "sommerfesten"),
        ("stig", "sommerfesten"),
        // A deleted group, for its former admin and for staff too.
        ("anne", &gone),
        ("anne", "nedlagt-forening"),
        ("karin", &gone),
    ];
    for (who, parent) in closed {
        let (status, body) = w.answer(who, &cookie(who), &by(parent)).await;
        assert_eq!(status, StatusCode::OK, "{parent} as {who}");
        assert_eq!(stable(&body), NOTHING, "{parent} as {who}");
    }

    // The same parents, for those who may open them: their sub-groups, each
    // under the listed rule.
    for (who, parent, expected) in [
        ("mette", board.as_str(), (1, 1)),
        ("mette", "bestyrelsen", (1, 1)),
        ("ole", &board, (1, 1)),
        ("asta", "bestyrelsen", (1, 1)),
        ("karin", &board, (1, 1)),
        ("mette", "sommerfesten", (2, 2)),
        ("karin", "sommerfesten", (2, 2)),
        ("mette", &secret, (2, 2)),
        // A secret group has a page for whoever holds its id (the page
        // rule), so its OPEN sub-group counts for them; the members-only
        // one does not.
        ("anon", &secret, (1, 1)),
        ("ole", &secret, (1, 1)),
        ("stig", &secret, (1, 1)),
    ] {
        assert_eq!(
            w.count(who, &by(parent)).await,
            expected,
            "{parent} as {who}"
        );
    }
    w.drop().await;
}

/// A `parent` that cannot name a group is the one request the handler
/// refuses, in the original's words and the caller's language.
#[tokio::test]
async fn a_parent_that_cannot_be_a_group_is_refused() {
    let w = World::new("refused").await;
    let locale = |tag: &str| {
        let mut headers = HeaderMap::new();
        headers.insert(
            "cookie",
            HeaderValue::from_str(&format!("theta_locale={tag}")).unwrap(),
        );
        headers
    };
    let long = "a".repeat(201);
    for parent in ["0", "000", "99999999999999999999", long.as_str()] {
        for (who, headers, expected) in [
            (
                "anon",
                HeaderMap::new(),
                r#"{"error":{"code":"validationFailed","message":"Ugyldige felter.","fields":[{"path":"parent","code":"validationFailed","message":"Ukendt gruppe."}],"retryAfter":null},"meta":{"requestId":"…"}}"#,
            ),
            (
                "mette",
                cookie("mette"),
                r#"{"error":{"code":"validationFailed","message":"Ugyldige felter.","fields":[{"path":"parent","code":"validationFailed","message":"Ukendt gruppe."}],"retryAfter":null},"meta":{"requestId":"…"}}"#,
            ),
            (
                "anon (en)",
                locale("en"),
                r#"{"error":{"code":"validationFailed","message":"Invalid fields.","fields":[{"path":"parent","code":"validationFailed","message":"Unknown group."}],"retryAfter":null},"meta":{"requestId":"…"}}"#,
            ),
            (
                "anon (kl)",
                locale("kl"),
                r#"{"error":{"code":"validationFailed","message":"Immersugassat atorsinnaanngitsut.","fields":[{"path":"parent","code":"validationFailed","message":"Eqimattatq ilisimaneqanngitsoq."}],"retryAfter":null},"meta":{"requestId":"…"}}"#,
            ),
        ] {
            let (status, body) = w.answer(who, &headers, &format!("?parent={parent}")).await;
            assert_eq!(
                status,
                StatusCode::UNPROCESSABLE_ENTITY,
                "{parent} as {who}"
            );
            assert_eq!(stable(&body), expected, "{parent} as {who}");
        }
    }
    // `none` is the top level, not a slug; `None` is a slug nobody has.
    assert_eq!(w.count("anon", "?parent=none").await.0, 5);
    assert_eq!(w.count("anon", "?parent=None").await, (0, 0));
    w.drop().await;
}

/// The search word through the front door's reading of the query: what a
/// URL carries unescaped. Name, description and place; operators, wildcards
/// and quotes mean what was typed.
#[tokio::test]
async fn a_search_word_in_the_query() {
    let w = World::new("search").await;
    w.furnish().await;
    let all = |count| [count; 5];
    // Three letters or more: the name contains it (Haveklubben), or a word
    // of the description starts with it (Nøgleholdet's "haveklubbens", for
    // those in its parent).
    expect_for_the_five(&w, "?q=have", [(1, 1), (2, 2), (2, 2), (1, 1), (1, 1)]).await;
    // Shorter: a word starts with it.
    expect_for_the_five(&w, "?q=ha", [(2, 2), (3, 3), (3, 3), (2, 2), (2, 2)]).await;
    expect_for_the_five(&w, "?q=h", [(5, 3), (7, 4), (6, 4), (6, 3), (5, 3)]).await;
    expect_for_the_five(&w, "?q=e", [(2, 1), (3, 1), (2, 1), (3, 1), (2, 1)]).await;
    // Case-blind; the secret group for those in it only.
    expect_for_the_five(&w, "?q=PLAN", [(0, 0), (1, 0), (0, 0), (1, 0), (0, 0)]).await;
    expect_for_the_five(&w, "?q=sommer", [(0, 0), (1, 0), (0, 0), (1, 0), (0, 0)]).await;
    expect_for_the_five(&w, "?q=best", [(0, 0), (1, 1), (1, 1), (0, 0), (0, 0)]).await;
    // A place: "9000" is a postnummer, "92" the start of one (the secret
    // group's), "aalborg" a kommune and its postnumre, "nord" a region.
    expect_for_the_five(&w, "?q=9000", all((1, 0))).await;
    expect_for_the_five(&w, "?q=92", [(0, 0), (1, 0), (0, 0), (1, 0), (0, 0)]).await;
    expect_for_the_five(&w, "?q=aalborg", [(2, 0), (3, 0), (2, 0), (3, 0), (2, 0)]).await;
    expect_for_the_five(&w, "?q=AALBORG", [(2, 0), (3, 0), (2, 0), (3, 0), (2, 0)]).await;
    expect_for_the_five(&w, "?q=nord", all((1, 0))).await;
    // Wildcards and operators are text: "a_b" is in one description, "_"
    // alone is not "any character", and none of these is a syntax error.
    expect_for_the_five(&w, "?q=a_b", all((1, 1))).await;
    expect_for_the_five(&w, "?q=-strik", all((1, 1))).await;
    for nothing in [
        "?q=_",
        "?q=.",
        "?q=...",
        "?q=*",
        "?q=$",
        "?q=(",
        "?q=a|b",
        "?q=!x",
        "?q='have'",
        r"?q=100\",
    ] {
        expect_for_the_five(&w, nothing, all((0, 0))).await;
    }
    // Raw UTF-8 in the URL (a client that does not escape): the original
    // reads the bytes as UTF-8, and so does this side.
    expect_for_the_five(&w, "?q=øst", all((1, 1))).await;
    expect_for_the_five(&w, "?q=på", all((3, 1))).await;
    expect_for_the_five(&w, "?q=é", all((0, 0))).await;
    expect_for_the_five(&w, "?parent=østerbro", all((0, 0))).await;
    // "a:*" is not a prefix query: its one word, "a", starts the places that
    // begin with A (Aalborg and its postnumre).
    expect_for_the_five(&w, "?q=a:*", [(2, 0), (3, 0), (2, 0), (3, 0), (2, 0)]).await;
    w.drop().await;
}

/// The words a URL carries escaped (the front door leaves those requests to
/// the original): Danish letters, spaces, quotes, operators, `%`. Counted
/// here with the word as the original decodes it, against its numbers.
#[tokio::test]
async fn a_search_word_as_the_original_reads_it() {
    let w = World::new("words").await;
    w.furnish().await;
    for (word, anon, mette) in [
        ("øster", (1, 1), (1, 1)),
        ("Østerbro", (1, 1), (1, 1)),
        ("ø", (1, 1), (1, 1)),
        ("på", (3, 1), (3, 1)),
        ("haveklubben ø", (1, 1), (1, 1)),
        ("strikkecafé", (1, 0), (1, 0)),
        ("café i", (1, 0), (1, 0)),
        ("é", (0, 0), (0, 0)),
        // The members-only sub-group, and the secret group, for mette only.
        ("Nøgle", (0, 0), (1, 1)),
        ("planlægning", (0, 0), (1, 0)),
        // The labels a place is shown with.
        ("9000 aalborg", (1, 0), (1, 0)),
        ("aalborg kommune", (1, 0), (1, 0)),
        ("Aalborg Kommune", (1, 0), (1, 0)),
        // Quotes and operators are what was typed, never syntax.
        ("\"have\"", (0, 0), (0, 0)),
        ("(have)", (0, 0), (0, 0)),
        ("have & klub", (0, 0), (0, 0)),
        ("!have", (0, 0), (1, 1)),
        ("#strik", (1, 1), (1, 1)),
        ("a b", (0, 0), (0, 0)),
        // `%` is a percent sign: one description says "100%", none "50%".
        ("100%", (1, 1), (1, 1)),
        ("50%", (0, 0), (0, 0)),
        ("har 100", (1, 1), (1, 1)),
        // Trimmed, as the original trims it.
        (" have ", (1, 1), (2, 2)),
    ] {
        assert_eq!(w.search("anon", word).await, anon, "{word:?} as anon");
        assert_eq!(w.search("mette", word).await, mette, "{word:?} as mette");
    }
    // An empty word is no search at all: the whole count.
    for blank in ["", "   "] {
        assert_eq!(w.search("anon", blank).await, (8, 5), "{blank:?}");
        assert_eq!(w.search("mette", blank).await, (12, 8), "{blank:?}");
    }
    w.drop().await;
}

/// What the front door leaves to the original instead of this handler: the
/// query the original's own schema refuses, and every escaped word.
#[tokio::test]
async fn what_stays_the_originals() {
    let table = Table::committed().unwrap();
    let route = table.route(&Method::GET, COUNT).unwrap();
    let headers = HeaderMap::new();
    let declined = |query: &str| {
        route
            .accept(
                &format!("{COUNT}{query}").parse().unwrap(),
                &HashMap::new(),
                &headers,
            )
            .is_err()
    };
    for query in [
        "?q=",
        "?parent=",
        "?public=false",
        "?public=",
        "?limit=5",
        "?q=a&q=b",
        "?q=%C3%B8ster",
        "?q=have+klub",
        "?q=%22have%22",
    ] {
        assert!(declined(query), "{query}");
    }
    let long = format!("?q={}", "a".repeat(101));
    assert!(declined(&long));
    for query in [
        "",
        "?",
        "?q=a",
        "?public=true",
        "?parent=none&q=x&public=true",
    ] {
        assert!(!declined(query), "{query}");
    }
    assert!(!declined(&format!("?q={}", "a".repeat(100))));
    // The published schema admits a `q` of one no-break space; the original
    // trims it first and refuses it, so the handler hands it back.
    let w = World::new("stays").await;
    let call = route
        .accept(
            &format!("{COUNT}?q=\u{a0}").parse().unwrap(),
            &HashMap::new(),
            &headers,
        )
        .unwrap();
    let handed_back = route
        .answer(&w.state, &call, std::net::Ipv4Addr::LOCALHOST.into())
        .await
        .unwrap_err();
    assert!(handed_back.to_string().contains("whitespace alone"));
    w.drop().await;
    assert_eq!(route.operation().name(), "GET /group-count");
    assert_eq!(
        route.operation().visibility,
        theta_server::openapi::Visibility::Public
    );
}

/// The filtered answers and the refusal against the response schemas of the
/// operation (the contract test in `tests/slice0.rs` sends no query string).
#[tokio::test]
async fn filtered_answers_match_the_openapi_contract() {
    let w = World::new("contract").await;
    w.furnish().await;
    let doc = Document::committed().unwrap();
    let operation = doc.operation(&Method::GET, "/group-count").unwrap();
    let validator = |status: u16| {
        let mut schema = doc.root().clone();
        schema["$ref"] = operation.response_schema_ref(&doc, status).unwrap().into();
        jsonschema::draft202012::new(&schema).unwrap()
    };
    let (ok, refused) = (validator(200), validator(422));
    for who in ["anon", "mette", "stig"] {
        for query in [
            "",
            "?parent=none",
            "?parent=haveklubben-oesterbro",
            "?parent=sommerfesten",
            "?q=have",
            "?q=.",
            "?public=true",
            "?parent=none&q=h&public=true",
        ] {
            let (status, body) = w.answer(who, &cookie(who), query).await;
            assert_eq!(status, StatusCode::OK, "{query} as {who}");
            let json: Value = serde_json::from_str(&body).unwrap();
            let errors: Vec<String> = ok.iter_errors(&json).map(|e| e.to_string()).collect();
            assert!(errors.is_empty(), "{query} as {who}: {errors:?}\n{json}");
        }
        let (status, body) = w.answer(who, &cookie(who), "?parent=0").await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(operation.documented.contains(&422));
        let json: Value = serde_json::from_str(&body).unwrap();
        let errors: Vec<String> = refused.iter_errors(&json).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{errors:?}\n{json}");
    }
    // And a body off the contract is refused.
    assert!(!ok.is_valid(&serde_json::json!({"data": {"total": -1, "withoutLocation": 0}, "meta": {"requestId": "req_x"}})));
    assert!(
        !ok.is_valid(&serde_json::json!({"data": {"total": 1}, "meta": {"requestId": "req_x"}}))
    );
    w.drop().await;
}

/// WHAT RLS DOES AND DOES NOT DO HERE. The `groups_select` policy is the page
/// rule: it withholds a deleted group, the system group and a members-only
/// sub-group from outside its parent, and it shows a SECRET group's row to
/// anyone. So the policy is the backstop for the first three, and the listed
/// rule in the count's own WHERE clause is the only thing between a stranger
/// and a secret group. Asked directly, as each viewer:
#[tokio::test]
async fn the_policy_is_wider_than_the_listed_rule() {
    let w = World::new("rls").await;
    let names = |persona: &'static str| {
        let w = &w;
        async move {
            let viewer = match persona {
                "anon" => None,
                persona => Some(w.user(persona).await),
            };
            let mut tx = ViewerTx::begin(&w.state.pool, viewer).await.unwrap();
            let rows: Vec<String> = sqlx::query_scalar("select name from groups order by name")
                .fetch_all(tx.conn())
                .await
                .unwrap();
            tx.commit().await.unwrap();
            rows
        }
    };
    for who in ["anon", "ole", "pernille", "stig", "mette"] {
        let shown = names(who).await;
        let has = |name: &str| shown.iter().any(|n| n == name);
        assert!(!has("Nedlagt forening"), "{who}: a deleted group");
        assert!(!has("Begivenheder uden gruppe"), "{who}: the system group");
        // The policy shows the secret group to a stranger; the count does not
        // count it for them.
        assert!(has("Planlægning af sommerfesten"), "{who}");
        let (total, _) = w.count(who, "").await;
        let secret_counts = matches!(who, "mette");
        assert!(total as usize <= shown.len(), "{who}");
        assert_eq!(
            w.count(who, "?q=sommerfesten").await.0,
            i64::from(secret_counts),
            "{who}"
        );
    }
    // A members-only sub-group, from outside its parent: withheld by the
    // policy as well.
    for who in ["anon", "pernille"] {
        let shown = names(who).await;
        assert!(
            !shown
                .iter()
                .any(|n| n == "Bestyrelsen" || n == "Nøgleholdet"),
            "{who}"
        );
    }
    assert!(names("ole").await.iter().any(|n| n == "Bestyrelsen"));
    w.drop().await;
}
