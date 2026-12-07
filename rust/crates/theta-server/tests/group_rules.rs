//! `GET /groups/{ref}/rules` against a real database: who reads a group's
//! rules under the PAGE rule and who gets the 404, what `can` says for each
//! standing, and cursor paging end to end.
//!
//! Every request goes through the wired table (`Route::accept`, then
//! `Route::answer`), so the query string is read the way the front door reads
//! it.
//!
//! NEEDS the replay template (`rust/scripts/replay/setup-template.sh`), like
//! `tests/slice0.rs`, whose module comment lists the snapshot's groups and
//! personas (`rust/scripts/replay/personas.mts`). The rules in it
//! (`widen-snapshot.mts`): Haveklubben Østerbro has five, Digitale frivillige
//! two, and Planlægning af sommerfesten, Bestyrelsen and Nøgleholdet one
//! each; Kompostholdet has none.
//!
//! The harness below is a cut-down copy of the one in `tests/slice0.rs`;
//! sharing it is left until the tickets that are editing that file in
//! parallel have landed.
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
use theta_server::locale::Locale;
use theta_server::openapi::Document;
use theta_server::paging::{Cursors, Position};
use theta_server::problem::Problem;
use theta_server::wired::Table;

const RULES: &str = "/api/v1/groups/{ref}/rules";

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
        let name = format!("theta_rust_rules_{}_{test}", std::process::id());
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

    /// The route's answer to `GET /groups/{group_ref}/rules?{query}`.
    async fn rules(
        &self,
        headers: &HeaderMap,
        group_ref: &str,
        query: &str,
    ) -> (StatusCode, String) {
        let route = self.table.route(&Method::GET, RULES).unwrap();
        let mut target = RULES.replace("{ref}", group_ref);
        if !query.is_empty() {
            target = format!("{target}?{query}");
        }
        let path = HashMap::from([("ref".to_owned(), group_ref.to_owned())]);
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

    /// A 200, as JSON.
    async fn page(&self, headers: &HeaderMap, group_ref: &str, query: &str) -> Value {
        let (status, body) = self.rules(headers, group_ref, query).await;
        assert_eq!(status, StatusCode::OK, "{group_ref}?{query}: {body}");
        serde_json::from_str(&body).unwrap()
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
fn titles(page: &Value) -> Vec<String> {
    page["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["title"].as_str().unwrap().to_owned())
        .collect()
}

const NOT_FOUND: &str = r#"{"error":{"code":"notFound","message":"Blev ikke fundet.","fields":null,"retryAfter":null},"meta":{"requestId":"…"}}"#;
/// An id and a slug no group has. (15 digits: a shorter number may be a
/// legacy id, which the route leaves to the original.)
const MISSING: [&str; 2] = ["999999999999999", "findes-ikke"];

/// The page rule: who reads the rules of which group, by id and by slug.
/// `None` is the 404; `Some(n)` the number of rules read.
#[tokio::test]
async fn who_reads_a_groups_rules_and_who_gets_the_404() {
    let w = World::new("matrix").await;
    let id = |name: &'static str| {
        let w = &w;
        async move { w.group(name).await.to_string() }
    };
    let public = id("Haveklubben Østerbro").await;
    let private = id("Digitale frivillige").await;
    let secret = id("Planlægning af sommerfesten").await;
    let board = id("Bestyrelsen").await; // private, members-only sub-group
    let keys = id("Nøgleholdet").await; // public, members-only sub-group
    let compost = id("Kompostholdet").await; // public, open sub-group
    let gone = id("Nedlagt forening").await; // soft-deleted

    // What a missing group answers, by id and by slug: the document every
    // denial below must be, byte for byte.
    for missing in MISSING {
        for who in ["anon", "ole", "stig"] {
            let (status, body) = w.rules(&cookie(who), missing, "").await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{missing} as {who}");
            assert_eq!(stable(&body), NOT_FOUND, "{missing} as {who}");
        }
    }

    let cases: Vec<(&str, &str, &str, Option<usize>)> = vec![
        // A public group: anyone.
        ("anon", "public", &public, Some(5)),
        ("ole", "public", &public, Some(5)),
        ("bent", "public", &public, Some(5)),
        ("anon", "public by slug", "haveklubben-oesterbro", Some(5)),
        // A PRIVATE group's rules are read by a stranger: that is the page
        // rule, and what the content rule would refuse.
        ("anon", "private", &private, Some(2)),
        ("ole", "private", &private, Some(2)),
        ("pernille", "private", &private, Some(2)),
        ("bent", "private", &private, Some(2)),
        ("anon", "private by slug", "digitale-frivillige", Some(2)),
        ("ole", "private by slug", "digitale-frivillige", Some(2)),
        // A SECRET group has a page for whoever holds its id.
        ("anon", "secret", &secret, Some(1)),
        ("ole", "secret", &secret, Some(1)),
        ("mette", "secret", &secret, Some(1)),
        // Its SLUG does not resolve for a stranger: a slug is a guessable
        // word, and only the group's own members may use it.
        ("anon", "secret by slug", "sommerfesten", None),
        ("ole", "secret by slug", "sommerfesten", None),
        ("stig", "secret by slug", "sommerfesten", None),
        ("pernille", "secret by slug", "sommerfesten", None),
        ("ida", "secret by slug", "sommerfesten", None),
        ("bent", "secret by slug", "sommerfesten", None),
        ("erik", "secret by slug", "sommerfesten", None),
        ("mette", "secret by slug", "sommerfesten", Some(1)),
        ("karin", "secret by slug", "sommerfesten", Some(1)),
        ("susanne", "secret by slug", "sommerfesten", Some(1)),
        // A MEMBERS-ONLY SUB-GROUP, from outside its parent: nobody.
        ("anon", "private members-only sub-group", &board, None),
        ("pernille", "private members-only sub-group", &board, None),
        ("ida", "private members-only sub-group", &board, None),
        ("bent", "private members-only sub-group", &board, None),
        (
            "anon",
            "private members-only sub-group by slug",
            "bestyrelsen",
            None,
        ),
        (
            "pernille",
            "private members-only sub-group by slug",
            "bestyrelsen",
            None,
        ),
        ("anon", "public members-only sub-group", &keys, None),
        ("pernille", "public members-only sub-group", &keys, None),
        ("ida", "public members-only sub-group", &keys, None),
        ("bent", "public members-only sub-group", &keys, None),
        (
            "anon",
            "public members-only sub-group by slug",
            "noegleholdet",
            None,
        ),
        (
            "pernille",
            "public members-only sub-group by slug",
            "noegleholdet",
            None,
        ),
        // From inside the parent, or the sub-group itself: its page.
        ("ole", "private members-only sub-group", &board, Some(1)),
        ("anne", "private members-only sub-group", &board, Some(1)),
        ("mette", "private members-only sub-group", &board, Some(1)),
        ("asta", "private members-only sub-group", &board, Some(1)),
        (
            "ole",
            "private members-only sub-group by slug",
            "bestyrelsen",
            Some(1),
        ),
        ("ole", "public members-only sub-group", &keys, Some(1)),
        ("susanne", "public members-only sub-group", &keys, Some(1)),
        // Platform staff see the page of any live group by id (the page
        // rule's staff arm); a slug is the LISTED rule, which has none.
        ("stig", "private members-only sub-group", &board, Some(1)),
        ("karin", "private members-only sub-group", &board, Some(1)),
        (
            "karin",
            "private members-only sub-group by slug",
            "bestyrelsen",
            None,
        ),
        ("stig", "public members-only sub-group", &keys, Some(1)),
        // An open sub-group: anyone, and it has no rules.
        ("anon", "open sub-group", &compost, Some(0)),
        ("pernille", "open sub-group", &compost, Some(0)),
        // A deleted group is gone for everyone, its former admin included.
        ("anon", "deleted", &gone, None),
        ("anne", "deleted", &gone, None),
        ("stig", "deleted", &gone, None),
        ("anne", "deleted by slug", "nedlagt-forening", None),
        // A session that no longer authenticates is the anonymous viewer.
        (
            "jens-revoked",
            "private members-only sub-group",
            &board,
            None,
        ),
        (
            "soeren-expired",
            "public members-only sub-group",
            &keys,
            None,
        ),
    ];
    for (who, what, group, reads) in cases {
        let (status, body) = w.rules(&cookie(who), group, "").await;
        match reads {
            Some(count) => {
                assert_eq!(status, StatusCode::OK, "{who} / {what}: {body}");
                let page: Value = serde_json::from_str(&body).unwrap();
                assert_eq!(
                    page["data"].as_array().unwrap().len(),
                    count,
                    "{who} / {what}"
                );
            }
            None => {
                assert_eq!(status, StatusCode::NOT_FOUND, "{who} / {what}: {body}");
                assert_eq!(stable(&body), NOT_FOUND, "{who} / {what}");
            }
        }
    }
    w.drop().await;
}

/// `can` follows the admin line: the viewer's own active admin row, or the
/// admin role inherited from the group above. Nobody else, and not staff.
#[tokio::test]
async fn can_is_the_admin_line() {
    let w = World::new("can").await;
    let public = w.group("Haveklubben Østerbro").await.to_string();
    let private = w.group("Digitale frivillige").await.to_string();
    let secret = w.group("Planlægning af sommerfesten").await.to_string();
    let board = w.group("Bestyrelsen").await.to_string();
    let keys = w.group("Nøgleholdet").await.to_string();

    let cases: Vec<(&str, &str, &str, bool)> = vec![
        // A member.
        ("ole", "member / public", &public, false),
        ("mette", "member / private", &private, false),
        ("mette", "member / secret", &secret, false),
        ("susanne", "suspended member / public", &public, false),
        // A moderator may cite a rule, not rewrite the list.
        ("mads", "moderator / public", &public, false),
        ("mads", "moderator / private", &private, false),
        ("mads", "moderator / secret", &secret, false),
        // An admin.
        ("mette", "admin / public", &public, true),
        (
            "mette",
            "admin / public by slug",
            "haveklubben-oesterbro",
            true,
        ),
        ("karin", "admin / private", &private, true),
        ("karin", "admin / secret", &secret, true),
        ("mette", "admin / members-only sub-group", &board, true),
        // An INHERITED admin: asta administers the parent and has no row in
        // its sub-groups.
        ("asta", "admin of the parent / public", &public, true),
        (
            "asta",
            "inherited admin / private members-only sub-group",
            &board,
            true,
        ),
        (
            "asta",
            "inherited admin / public members-only sub-group",
            &keys,
            true,
        ),
        (
            "asta",
            "inherited admin / sub-group by slug",
            "bestyrelsen",
            true,
        ),
        ("asta", "no role / private", &private, false),
        // PLATFORM STAFF are not an arm of it: stig is a site moderator in no
        // group, karin a site admin outside the public group and its sub-groups.
        ("stig", "staff / public", &public, false),
        ("stig", "staff / private", &private, false),
        ("stig", "staff / secret", &secret, false),
        ("stig", "staff / members-only sub-group", &board, false),
        ("karin", "staff, not a member / public", &public, false),
        (
            "karin",
            "staff, not a member / members-only sub-group",
            &board,
            false,
        ),
        // Everyone without an active row.
        ("anon", "anonymous / public", &public, false),
        ("pernille", "pending / private", &private, false),
        ("ida", "invited / public", &public, false),
        ("bent", "banned / public", &public, false),
        ("erik", "expelled / private", &private, false),
    ];
    let check = |who: &'static str, what: &'static str, group: String, admin: bool| {
        let w = &w;
        async move {
            let page = w.page(&cookie(who), &group, "").await;
            let rules = page["data"].as_array().unwrap();
            assert!(!rules.is_empty(), "{who} / {what}: the group has rules");
            for rule in rules {
                assert_eq!(
                    rule["can"],
                    serde_json::json!({"edit": admin, "delete": admin}),
                    "{who} / {what}"
                );
            }
        }
    };
    for (who, what, group, admin) in cases {
        check(who, what, group.to_owned(), admin).await;
    }

    // An admin row that is not ACTIVE administers nothing…
    let set_status = |persona: &'static str, group: String, status: &'static str| {
        let w = &w;
        async move {
            let changed = sqlx::query(
                "update memberships set status = $1::membership_status
                  where user_id = $2 and group_id = $3::bigint",
            )
            .bind(status)
            .bind(w.user(persona).await)
            .bind(group.parse::<i64>().unwrap())
            .execute(&w.admin)
            .await
            .unwrap();
            assert_eq!(changed.rows_affected(), 1, "{persona}");
        }
    };
    set_status("karin", private.clone(), "pending").await;
    check(
        "karin",
        "an admin row that is pending / private",
        private.clone(),
        false,
    )
    .await;
    // …while the inherited role counts whatever the viewer's own row says:
    // mette administers the parent, so a pending row of her own in the
    // sub-group takes nothing away.
    set_status("mette", board.clone(), "pending").await;
    check(
        "mette",
        "inherited admin with a pending row / sub-group",
        board.clone(),
        true,
    )
    .await;
    w.drop().await;
}

/// The recording's cursor (`s52-rules-first-page-of-two`): minted by the
/// ORIGINAL for the public group's first page of two.
const RECORDED: &str = "eyJmIjoiMVZTMzI1b0xSZVJCIiwidSI6dHJ1ZSwiayI6IjIiLCJpIjo2NTgwNzIzNzI4MzEyODd9.wOoT2r3cBwcCEv96VG86r3";

#[tokio::test]
async fn pages_chain_to_the_end_of_the_list() {
    let w = World::new("chain").await;
    let public = w.group("Haveklubben Østerbro").await.to_string();
    let anon = HeaderMap::new();

    let whole = w.page(&anon, &public, "").await;
    assert_eq!(
        titles(&whole),
        [
            "Tal pænt til hinanden",
            "Ingen reklamer",
            "Ryd op efter dig i haven",
            "Spørg før du høster",
            "Hunde i snor"
        ]
    );
    assert_eq!(
        whole["page"],
        serde_json::json!({"nextCursor": null, "prevCursor": null, "hasMore": false, "limit": 20})
    );
    let positions: Vec<i64> = whole["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["position"].as_i64().unwrap())
        .collect();
    assert_eq!(positions, [1, 2, 3, 4, 5]);

    // Two at a time, each page from the cursor the one before handed out.
    let mut seen = Vec::new();
    let mut sizes = Vec::new();
    let mut query = "limit=2".to_owned();
    loop {
        let page = w.page(&anon, &public, &query).await;
        let rules = page["data"].as_array().unwrap().clone();
        sizes.push(rules.len());
        seen.extend(rules);
        assert_eq!(page["page"]["limit"], 2);
        assert!(page["page"]["prevCursor"].is_null());
        match page["page"]["nextCursor"].as_str() {
            Some(next) => {
                assert_eq!(page["page"]["hasMore"], true);
                if sizes.len() == 1 {
                    // The same cursor the original minted for this page.
                    assert_eq!(next, RECORDED);
                }
                query = format!("limit=2&cursor={next}");
            }
            None => {
                assert_eq!(page["page"]["hasMore"], false);
                break;
            }
        }
    }
    assert_eq!(sizes, [2, 2, 1]);
    assert_eq!(&seen, whole["data"].as_array().unwrap());

    // The original's cursor, presented to Rust: the page after rule two. The
    // limit is not part of the fingerprint, so the page size may change.
    let after_two = w.page(&anon, &public, &format!("cursor={RECORDED}")).await;
    assert_eq!(
        titles(&after_two),
        [
            "Ryd op efter dig i haven",
            "Spørg før du høster",
            "Hunde i snor"
        ]
    );
    assert_eq!(after_two["page"]["limit"], 20);
    // By slug it is the same collection: the fingerprint is the group's id.
    let by_slug = w
        .page(
            &cookie("mette"),
            "haveklubben-oesterbro",
            &format!("limit=1&cursor={RECORDED}"),
        )
        .await;
    assert_eq!(titles(&by_slug), ["Ryd op efter dig i haven"]);
    assert_eq!(by_slug["page"]["hasMore"], true);

    // A page that ends exactly at the end has no next cursor, and a limit as
    // long as the list does not promise more.
    let exact = w.page(&anon, &public, "limit=5").await;
    assert_eq!(exact["page"]["hasMore"], false);
    assert!(exact["page"]["nextCursor"].is_null());
    // An empty `?cursor=` is no cursor.
    assert_eq!(
        w.page(&anon, &public, "cursor=").await["data"],
        whole["data"]
    );

    // An empty list is a page too.
    let compost = w.group("Kompostholdet").await.to_string();
    let empty = w.page(&anon, &compost, "limit=1").await;
    assert_eq!(empty["data"], serde_json::json!([]));
    assert_eq!(
        empty["page"],
        serde_json::json!({"nextCursor": null, "prevCursor": null, "hasMore": false, "limit": 1})
    );
    w.drop().await;
}

/// Positions are dense in a list the original wrote, but the keyset must not
/// depend on it: rows that share a position are told apart by id, and no row
/// is skipped or repeated across pages.
#[tokio::test]
async fn rows_that_share_a_position_are_paged_by_id() {
    let w = World::new("ties").await;
    let private = w.group("Digitale frivillige").await;
    sqlx::query("update group_rules set position = 1 where group_id = $1")
        .bind(private)
        .execute(&w.admin)
        .await
        .unwrap();
    let expected: Vec<i64> =
        sqlx::query_scalar("select id from group_rules where group_id = $1 order by position, id")
            .bind(private)
            .fetch_all(&w.admin)
            .await
            .unwrap();
    assert_eq!(expected.len(), 2);

    let mut seen = Vec::new();
    let mut query = "limit=1".to_owned();
    loop {
        let page = w
            .page(&HeaderMap::new(), &private.to_string(), &query)
            .await;
        seen.extend(
            page["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|rule| rule["id"].as_i64().unwrap()),
        );
        let Some(next) = page["page"]["nextCursor"].as_str() else {
            break;
        };
        query = format!("limit=1&cursor={next}");
    }
    assert_eq!(seen, expected);
    w.drop().await;
}

/// A cursor for another group or another collection, and a cursor nobody
/// signed, are the one `400 cursorMismatch`; but only once the group is known
/// to exist for this viewer.
#[tokio::test]
async fn a_cursor_from_elsewhere_is_refused_as_the_original_refuses_it() {
    let w = World::new("mismatch").await;
    let public = w.group("Haveklubben Østerbro").await;
    let private = w.group("Digitale frivillige").await;
    let board = w.group("Bestyrelsen").await;
    let anon = HeaderMap::new();
    // The original's own bytes for it, as it sent them through the front door
    // (and as the catalogue's vectors hold `Problem::CursorMismatch` to).
    let mismatch = r#"{"error":{"code":"cursorMismatch","message":"Siden kan ikke hentes igen. Prøv at genindlæse.","fields":null,"retryAfter":null},"meta":{"requestId":"…"}}"#;
    assert_eq!(
        stable(&Problem::CursorMismatch.body(Locale::Da, "req_AAAAAAAAAAAA")),
        mismatch
    );

    let keys = &w.state.keys;
    let of_private = Cursors::of(keys, &["groupRules".into(), private.into()]);
    let first_private = w.page(&anon, &private.to_string(), "limit=1").await;
    let private_cursor = first_private["page"]["nextCursor"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(of_private.decode(&private_cursor).is_ok());
    let sessions = Cursors::of(keys, &["sessions".into()])
        .encode(&Position::unpinned("2026-12-07 16:24:20.893456+00", 1));
    let body = RECORDED.split_once('.').unwrap().0;

    let refused = [
        ("another group's cursor", private_cursor.clone()),
        ("another collection's cursor", sessions),
        (
            "a signature cut short",
            RECORDED[..RECORDED.len() - 1].to_owned(),
        ),
        ("no signature", body.to_owned()),
        (
            "a body nobody signed",
            format!("e30.{}", &RECORDED[body.len() + 1..]),
        ),
        ("not a cursor at all", "x".to_owned()),
    ];
    for (why, cursor) in &refused {
        for query in [
            format!("cursor={cursor}"),
            format!("limit=2&cursor={cursor}"),
        ] {
            let (status, body) = w.rules(&anon, &public.to_string(), &query).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{why}: {body}");
            assert_eq!(stable(&body), mismatch, "{why}");
        }
    }
    // The other group's cursor is good where it belongs.
    let next = w
        .page(
            &anon,
            &private.to_string(),
            &format!("cursor={private_cursor}"),
        )
        .await;
    assert_eq!(next["data"].as_array().unwrap().len(), 1);

    // A language other than Danish gets the catalogue's sentence in it.
    let mut english = HeaderMap::new();
    english.insert("cookie", HeaderValue::from_static("theta_locale=en"));
    let (status, body) = w.rules(&english, &public.to_string(), "cursor=x").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        stable(&body),
        stable(&Problem::CursorMismatch.body(Locale::En, "req_AAAAAAAAAAAA"))
    );

    // THE GUARD COMES FIRST. A bad cursor on a group this viewer may not see,
    // or on no group at all, is the 404: a 400 there would say the group is
    // there.
    for (who, group) in [
        ("anon", board.to_string()),
        ("pernille", board.to_string()),
        ("anon", "sommerfesten".to_owned()),
        ("ole", "sommerfesten".to_owned()),
        ("anon", MISSING[0].to_owned()),
        ("anon", MISSING[1].to_owned()),
    ] {
        for cursor in ["x", RECORDED, &private_cursor] {
            let (status, body) = w
                .rules(&cookie(who), &group, &format!("cursor={cursor}"))
                .await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{who} / {group}: {body}");
            assert_eq!(stable(&body), NOT_FOUND, "{who} / {group}");
        }
    }
    w.drop().await;
}

/// The list has no predicate of its own beyond the group: the rows are the
/// `group_rules_select` policy's to decide. Asked directly, as each viewer,
/// the database gives a members-only sub-group's rules to nobody outside it,
/// and a deleted group's to nobody.
#[tokio::test]
async fn the_policy_withholds_the_rules_the_page_rule_withholds() {
    let w = World::new("rls").await;
    let board = w.group("Bestyrelsen").await;
    let keys = w.group("Nøgleholdet").await;
    let gone = w.group("Nedlagt forening").await;
    let private = w.group("Digitale frivillige").await;
    // A rule in the deleted group, which the snapshot does not have.
    sqlx::query("insert into group_rules (group_id, position, title) values ($1, 1, 'Glemt')")
        .bind(gone)
        .execute(&w.admin)
        .await
        .unwrap();

    let count = |persona: &'static str, group: i64| {
        let w = &w;
        async move {
            let viewer = match persona {
                "anon" => None,
                persona => Some(w.user(persona).await),
            };
            let mut tx = ViewerTx::begin(&w.state.pool, viewer).await.unwrap();
            let rows: i64 =
                sqlx::query_scalar("select count(*) from group_rules where group_id = $1")
                    .bind(group)
                    .fetch_one(tx.conn())
                    .await
                    .unwrap();
            tx.commit().await.unwrap();
            rows
        }
    };
    for (who, group, rows) in [
        ("anon", board, 0),
        ("pernille", board, 0),
        ("ida", board, 0),
        ("bent", board, 0),
        ("anon", keys, 0),
        ("pernille", keys, 0),
        ("ole", board, 1),
        ("mette", board, 1),
        ("asta", keys, 1),
        // The page rule is the policy's too: a stranger reads a private
        // group's rules straight from the table.
        ("anon", private, 2),
        ("ole", private, 2),
        // Nobody reads a deleted group's.
        ("anon", gone, 0),
        ("anne", gone, 0),
        ("stig", gone, 0),
    ] {
        assert_eq!(count(who, group).await, rows, "{who} / {group}");
    }
    w.drop().await;
}

/// What the route does not answer: the original's own validation and the
/// writes on the same path.
#[tokio::test]
async fn what_stays_the_originals() {
    let table = Table::committed().unwrap();
    let route = table.route(&Method::GET, RULES).unwrap();
    let path = HashMap::from([("ref".to_owned(), "haveklubben-oesterbro".to_owned())]);
    let declined = |query: &str| {
        let target = format!("/api/v1/groups/haveklubben-oesterbro/rules?{query}");
        route
            .accept(&target.parse().unwrap(), &path, &HeaderMap::new())
            .err()
    };
    for query in [
        "limit=2",
        "cursor=abc.def",
        "limit=100&cursor=a_b-c.d",
        "cursor=",
    ] {
        assert_eq!(declined(query), None, "{query}");
    }
    for query in [
        "limit=0",
        "limit=101",
        "limit=x",
        "limit=",
        "limitt=5",
        "page=2",
        "limit=1&limit=2",
    ] {
        assert!(declined(query).is_some(), "{query}");
    }
    for method in [Method::POST, Method::PATCH, Method::DELETE, Method::HEAD] {
        assert!(table.route(&method, RULES).is_none(), "{method}");
    }
}

/// The contract test (`tests/slice0.rs`) sends no query, so it proves the
/// first page and the 404. The answers only a query reaches are held to the
/// operation's response schemas here: a page that hands out a cursor, a page
/// reached by one, and the `400 cursorMismatch`.
#[tokio::test]
async fn paged_and_refused_answers_match_the_openapi_contract() {
    let w = World::new("contract").await;
    let public = w.group("Haveklubben Østerbro").await.to_string();
    let doc = Document::committed().unwrap();
    let operation = doc.operation(&Method::GET, "/groups/{ref}/rules").unwrap();
    let validator = |status: u16| {
        let mut schema = doc.root().clone();
        schema["$ref"] = operation.response_schema_ref(&doc, status).unwrap().into();
        jsonschema::draft202012::new(&schema).unwrap()
    };

    let mut proved = Vec::new();
    for (query, expect) in [
        ("limit=2".to_owned(), StatusCode::OK),
        (format!("limit=2&cursor={RECORDED}"), StatusCode::OK),
        (format!("limit=100&cursor={RECORDED}"), StatusCode::OK),
        ("cursor=x".to_owned(), StatusCode::BAD_REQUEST),
    ] {
        let (status, body) = w.rules(&cookie("mette"), &public, &query).await;
        assert_eq!(status, expect, "{query}: {body}");
        assert!(operation.documented.contains(&status.as_u16()), "{query}");
        let json: Value = serde_json::from_str(&body).unwrap();
        let errors: Vec<String> = validator(status.as_u16())
            .iter_errors(&json)
            .map(|e| format!("{e} at {}", e.instance_path))
            .collect();
        assert!(errors.is_empty(), "{query} {status}: {errors:?}\n{json}");
        proved.push((status, json["page"]["nextCursor"].is_string()));
    }
    // Both shapes of `page`, and the refusal, were among them.
    assert_eq!(
        proved,
        [
            (StatusCode::OK, true),
            (StatusCode::OK, true),
            (StatusCode::OK, false),
            (StatusCode::BAD_REQUEST, false)
        ]
    );
    // And the schema can refuse: a page without `hasMore` is off the contract.
    let wrong = serde_json::json!({
        "data": [], "page": {"nextCursor": null, "prevCursor": null, "limit": 20},
        "meta": {"requestId": "req_x"}
    });
    assert!(!validator(200).is_valid(&wrong));
    w.drop().await;
}
