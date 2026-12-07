//! Slice 0 against a real database: the session, the RLS viewer, and who may
//! read a group's document folders.
//!
//! NEEDS the replay template (`rust/scripts/replay/setup-template.sh`): each
//! run clones it into a database of its own and drops it afterwards. There is
//! no "skip when Postgres is missing": a privacy test that silently does not
//! run is worse than one that fails.
//!
//! The people and groups are the snapshot's (backend/tools/seed-local plus
//! rust/scripts/replay/make-fixtures.mts):
//!   Haveklubben Østerbro          public    mette (admin), anne, ole
//!   Digitale frivillige           private   mette, karin (admin)
//!   Planlægning af sommerfesten   secret    mette, karin (admin)
//!   Bestyrelsen                   private, members-only sub-group of Haveklubben; mette (admin)
//!   karin is platform staff (site admin) and is in neither Haveklubben nor Bestyrelsen.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use base64::Engine;
use sha2::{Digest, Sha256};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use theta_server::AppState;
use theta_server::crypto::KeyRing;
use theta_server::db::{self, ViewerTx};
use theta_server::documents::get_folders;
use theta_server::session::{self, Carrier};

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
}

impl World {
    async fn new(test: &str) -> Self {
        let name = format!("theta_rust_test_{}_{test}", std::process::id());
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
            state: AppState { pool, keys },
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

    async fn folders(&self, headers: &HeaderMap, group_ref: &str) -> (StatusCode, String) {
        let response = get_folders(&self.state, headers, group_ref).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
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
fn cookie(persona: &str) -> HeaderMap {
    headers(&[("cookie", format!("_t={}", token(persona)))])
}
fn headers(pairs: &[(&'static str, String)]) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (k, v) in pairs {
        map.insert(*k, HeaderValue::from_str(v).unwrap());
    }
    map
}
/// The body with its one random part, the request id, blanked.
fn stable(body: &str) -> String {
    let at = body.find("\"requestId\":\"").unwrap() + 13;
    format!("{}…{}", &body[..at], &body[at + 16..])
}
fn names(body: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(body).unwrap();
    v["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap().to_owned())
        .collect()
}

const NOT_FOUND: &str = r#"{"error":{"code":"notFound","message":"Blev ikke fundet.","fields":null,"retryAfter":null},"meta":{"requestId":"…"}}"#;

#[tokio::test]
async fn who_may_read_which_groups_folders() {
    let w = World::new("matrix").await;
    let public = w.group("Haveklubben Østerbro").await.to_string();
    let private = w.group("Digitale frivillige").await.to_string();
    let secret = w.group("Planlægning af sommerfesten").await.to_string();
    let child = w.group("Bestyrelsen").await.to_string();

    // (who, group, may read)
    let anon = HeaderMap::new();
    let cases: Vec<(&str, HeaderMap, &str, bool)> = vec![
        ("anonymous / public", anon.clone(), &public, true),
        ("anonymous / private", anon.clone(), &private, false),
        ("anonymous / secret", anon.clone(), &secret, false),
        (
            "anonymous / members-only child",
            anon.clone(),
            &child,
            false,
        ),
        ("member / public", cookie("mette"), &public, true),
        ("member / private", cookie("mette"), &private, true),
        ("member / secret", cookie("mette"), &secret, true),
        ("member / members-only child", cookie("mette"), &child, true),
        ("stranger / public", cookie("ole"), &public, true),
        ("stranger / private", cookie("ole"), &private, false),
        ("stranger / secret", cookie("ole"), &secret, false),
        // ole and anne are in the PARENT, which opens the child's page, not its content.
        (
            "parent member / members-only child",
            cookie("ole"),
            &child,
            false,
        ),
        (
            "parent member / members-only child",
            cookie("anne"),
            &child,
            false,
        ),
        // Platform staff is not membership.
        ("staff, member / private", cookie("karin"), &private, true),
        (
            "staff, not a member / members-only child",
            cookie("karin"),
            &child,
            false,
        ),
        // A session that no longer authenticates is anonymous.
        (
            "revoked session / private",
            cookie("jens-revoked"),
            &private,
            false,
        ),
        (
            "expired session / private",
            cookie("soeren-expired"),
            &private,
            false,
        ),
    ];
    for (who, headers, group, allowed) in cases {
        let (status, body) = w.folders(&headers, group).await;
        if allowed {
            assert_eq!(status, StatusCode::OK, "{who}: {body}");
            assert!(
                !names(&body).is_empty(),
                "{who}: the snapshot has folders in every group"
            );
        } else {
            assert_eq!(status, StatusCode::NOT_FOUND, "{who}: {body}");
            assert_eq!(stable(&body), NOT_FOUND, "{who}");
        }
    }
    w.drop().await;
}

#[tokio::test]
async fn a_denied_read_is_the_same_document_as_a_missing_group() {
    let w = World::new("d7").await;
    let private = w.group("Digitale frivillige").await.to_string();
    let (denied_status, denied) = w.folders(&cookie("ole"), &private).await;
    for missing in [
        "999999999999",
        "ingen-saadan-gruppe",
        "0",
        "99999999999999999999999999",
        "",
    ] {
        let (status, body) = w.folders(&cookie("ole"), missing).await;
        assert_eq!(status, denied_status, "{missing:?}");
        assert_eq!(stable(&body), stable(&denied), "{missing:?}");
    }
    // Platform staff who are NOT in the group get the same 404: the content
    // rule has no staff arm, although the RLS policy would let them through.
    sqlx::query("update users set admin = true where email = 'ole@theta.test'")
        .execute(&w.admin)
        .await
        .unwrap();
    let (status, body) = w.folders(&cookie("ole"), &private).await;
    assert_eq!(
        (status, stable(&body)),
        (denied_status, stable(&denied)),
        "staff outside the group"
    );
    // A member's token under a key that is not in the ring is nobody's.
    let wrong_key = headers(&[("cookie", format!("_t=k9.{}", &token("mette")[3..]))]);
    let (status, body) = w.folders(&wrong_key, &private).await;
    assert_eq!(
        (status, stable(&body)),
        (denied_status, stable(&denied)),
        "wrong key id"
    );
    // A deleted ACCOUNT's session is anonymous, also for a group it was in.
    sqlx::query("update users set deleted_at = now() where email = 'karin@theta.test'")
        .execute(&w.admin)
        .await
        .unwrap();
    let (status, body) = w.folders(&cookie("karin"), &private).await;
    assert_eq!(
        (status, stable(&body)),
        (denied_status, stable(&denied)),
        "deleted account"
    );
    // A deleted group is gone for its own members too.
    sqlx::query("update groups set deleted_at = now() where id = $1::bigint")
        .bind(&private)
        .execute(&w.admin)
        .await
        .unwrap();
    let (status, body) = w.folders(&cookie("mette"), &private).await;
    assert_eq!((status, stable(&body)), (denied_status, stable(&denied)));
    w.drop().await;
}

#[tokio::test]
async fn the_list_is_ordered_counted_and_in_the_viewers_language() {
    let w = World::new("list").await;
    let public = w.group("Haveklubben Østerbro").await.to_string();
    let (_, body) = w.folders(&HeaderMap::new(), &public).await;
    // lower(btrim(name)) order under the DATABASE's collation (the compose
    // image's en_US.utf8 files Å with A, not last as Danish would). The
    // replay holds this to whatever the original answers.
    assert_eq!(names(&body), ["Åbent hus", "billeder", "Referater"]);
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    let counts: Vec<i64> = v["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["documentCount"].as_i64().unwrap())
        .collect();
    assert_eq!(counts, [0, 0, 2]);

    let private = w.group("Digitale frivillige").await.to_string();
    let (_, body) = w
        .folders(&headers(&[("cookie", "theta_locale=en".into())]), &private)
        .await;
    assert!(body.contains("\"message\":\"Not found.\""), "{body}");
    // The account's language beats the cookie.
    sqlx::query("update users set locale = 'kl' where email = 'ole@theta.test'")
        .execute(&w.admin)
        .await
        .unwrap();
    let both = headers(&[("cookie", format!("theta_locale=en; _t={}", token("ole")))]);
    let (_, body) = w.folders(&both, &private).await;
    assert!(body.contains("Nassaarineqanngilaq."), "{body}");
    w.drop().await;
}

/// RLS is the backstop: with the handler's predicate REMOVED, the database
/// still returns nothing to a viewer the content rule refuses.
#[tokio::test]
async fn the_database_itself_refuses_without_the_predicate() {
    let w = World::new("rls").await;
    let private = w.group("Digitale frivillige").await;
    let ole: i64 = sqlx::query_scalar("select id from users where email = 'ole@theta.test'")
        .fetch_one(&w.admin)
        .await
        .unwrap();
    let mette: i64 = sqlx::query_scalar("select id from users where email = 'mette@theta.test'")
        .fetch_one(&w.admin)
        .await
        .unwrap();
    let bare = "select count(*) from document_folders where group_id = $1";
    for (viewer, expected) in [(None, 0i64), (Some(ole), 0), (Some(mette), 2)] {
        let mut tx = ViewerTx::begin(&w.state.pool, viewer).await.unwrap();
        let n: i64 = sqlx::query_scalar(bare)
            .bind(private)
            .fetch_one(tx.conn())
            .await
            .unwrap();
        tx.commit().await.unwrap();
        assert_eq!(n, expected, "viewer {viewer:?}");
    }
    // And a write as a stranger is refused by the policy, not by luck.
    let mut tx = ViewerTx::begin(&w.state.pool, Some(ole)).await.unwrap();
    let insert = sqlx::query("insert into document_folders (group_id, name) values ($1, 'x')")
        .bind(private)
        .execute(tx.conn())
        .await;
    assert!(insert.is_err(), "RLS must refuse a stranger's insert");
    drop(tx);
    w.drop().await;
}

/// `SET LOCAL` semantics: the viewer ends with the transaction, so the next
/// user of the same connection is anonymous again.
#[tokio::test]
async fn the_viewer_does_not_outlive_its_transaction() {
    let w = World::new("guc").await;
    let app = url(
        &env("REPLAY_APP_USER", "theta_app"),
        &env("REPLAY_APP_PASSWORD", "theta_app"),
        &w.name,
    );
    // ONE connection, so "the next transaction" is on the same session.
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&app)
        .await
        .unwrap();
    let read = "select coalesce(current_setting('app.user_id', true), '')";

    let mut tx = ViewerTx::begin(&pool, Some(4711)).await.unwrap();
    let inside: String = sqlx::query_scalar(read).fetch_one(tx.conn()).await.unwrap();
    assert_eq!(inside, "4711");
    tx.commit().await.unwrap();
    let after: String = sqlx::query_scalar(read).fetch_one(&pool).await.unwrap();
    assert_eq!(after, "", "leaked past COMMIT");

    let tx = ViewerTx::begin(&pool, Some(4712)).await.unwrap();
    drop(tx); // rolled back
    let after: String = sqlx::query_scalar(read).fetch_one(&pool).await.unwrap();
    assert_eq!(after, "", "leaked past ROLLBACK");

    let mut tx = ViewerTx::begin(&pool, None).await.unwrap();
    let anonymous: String = sqlx::query_scalar(read).fetch_one(tx.conn()).await.unwrap();
    assert_eq!(anonymous, "");
    drop(tx);
    pool.close().await;
    w.drop().await;
}

#[tokio::test]
async fn a_privileged_role_is_refused() {
    let w = World::new("role").await;
    let err = db::refuse_privileged_role(&w.admin)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("bypasses row-level security"), "{err}");
    w.drop().await;
}

#[tokio::test]
async fn which_credential_is_the_session() {
    let w = World::new("carrier").await;
    let id = |email: &'static str| {
        let admin = w.admin.clone();
        async move {
            sqlx::query_scalar::<_, i64>("select id from users where email = $1")
                .bind(email)
                .fetch_one(&admin)
                .await
                .unwrap()
        }
    };
    let (mette, ole) = (id("mette@theta.test").await, id("ole@theta.test").await);
    let resolve = |h: HeaderMap| {
        let state = w.state.clone();
        async move { session::resolve(&state, &h).await.unwrap() }
    };

    let s = resolve(cookie("mette")).await.unwrap();
    assert_eq!(
        (s.user_id, s.carrier, s.is_staff),
        (mette, Carrier::Cookie, false)
    );
    let s = resolve(headers(&[(
        "authorization",
        format!("Bearer {}", token("ole")),
    )]))
    .await
    .unwrap();
    assert_eq!((s.user_id, s.carrier), (ole, Carrier::Bearer));
    assert!(resolve(cookie("karin")).await.unwrap().is_staff);

    // Bearer beats the cookie, and a bad bearer does not fall back to it.
    let both = |bearer: String| {
        headers(&[
            ("authorization", bearer),
            ("cookie", format!("_t={}", token("mette"))),
        ])
    };
    assert_eq!(
        resolve(both(format!("Bearer {}", token("ole"))))
            .await
            .unwrap()
            .user_id,
        ole
    );
    assert!(resolve(both("Bearer k1.nope".into())).await.is_none());
    // Not a bearer header at all: the cookie stands.
    assert_eq!(
        resolve(both("Basic abc".into())).await.unwrap().user_id,
        mette
    );

    for (why, h) in [
        ("no credential", HeaderMap::new()),
        ("revoked", cookie("jens-revoked")),
        ("expired", cookie("soeren-expired")),
        (
            "unknown key id",
            headers(&[("cookie", format!("_t=k9.{}", &token("mette")[3..]))]),
        ),
        (
            "no key id",
            headers(&[("cookie", format!("_t={}", &token("mette")[3..]))]),
        ),
        (
            "one character off",
            headers(&[("cookie", format!("_t={}x", token("mette")))]),
        ),
    ] {
        assert!(resolve(h).await.is_none(), "{why}");
    }

    // Suspended and deleted accounts hold no session.
    sqlx::query("update users set suspended_till = now() + interval '1 day' where id = $1")
        .bind(ole)
        .execute(&w.admin)
        .await
        .unwrap();
    assert!(resolve(cookie("ole")).await.is_none(), "suspended");
    sqlx::query("update users set suspended_till = now() - interval '1 day' where id = $1")
        .bind(ole)
        .execute(&w.admin)
        .await
        .unwrap();
    assert!(resolve(cookie("ole")).await.is_some(), "suspension over");
    sqlx::query("update users set deleted_at = now() where id = $1")
        .bind(mette)
        .execute(&w.admin)
        .await
        .unwrap();
    assert!(resolve(cookie("mette")).await.is_none(), "deleted");
    w.drop().await;
}

#[tokio::test]
async fn resolving_a_session_stamps_last_seen_on_the_originals_schedule() {
    let w = World::new("touch").await;
    let seen = |table: &'static str, key: &'static str, value: String| {
        let admin = w.admin.clone();
        async move {
            let q = format!("select last_seen_at from {table} where {key} = $1");
            sqlx::query_scalar::<_, Option<chrono::DateTime<chrono::Utc>>>(&q)
                .bind(value)
                .fetch_one(&admin)
                .await
                .unwrap()
        }
    };
    let session_seen = || seen("sessions", "user_agent", "replay / anne".into());
    let user_seen = || seen("users", "email", "anne@theta.test".into());
    let back = |table: &'static str,
                key: &'static str,
                value: &'static str,
                interval: &'static str| {
        let admin = w.admin.clone();
        async move {
            let q = format!(
                "update {table} set last_seen_at = now() - interval '{interval}' where {key} = $1"
            );
            sqlx::query(&q).bind(value).execute(&admin).await.unwrap();
        }
    };

    assert_eq!(
        session_seen().await,
        None,
        "the snapshot's sessions have never been seen"
    );
    let updated = || {
        let admin = w.admin.clone();
        async move {
            let q = "select updated_at from users where email = 'anne@theta.test'";
            sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(q)
                .fetch_one(&admin)
                .await
                .unwrap()
        }
    };
    let updated_before = updated().await;
    session::resolve(&w.state, &cookie("anne"))
        .await
        .unwrap()
        .unwrap();
    let (s1, u1) = (session_seen().await.unwrap(), user_seen().await.unwrap());
    // The original's UPDATE stamps `updated_at` with it (Drizzle `$onUpdate`).
    assert_eq!(updated().await, u1);
    assert!(updated().await > updated_before);

    // Again at once: inside both intervals, nothing is written.
    session::resolve(&w.state, &cookie("anne"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (session_seen().await.unwrap(), user_seen().await.unwrap()),
        (s1, u1)
    );

    // Two minutes on: the account is stamped (1 min), the session is not (15 min).
    back("sessions", "user_agent", "replay / anne", "2 minutes").await;
    back("users", "email", "anne@theta.test", "2 minutes").await;
    let (s2, u2) = (session_seen().await.unwrap(), user_seen().await.unwrap());
    session::resolve(&w.state, &cookie("anne"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(session_seen().await.unwrap(), s2);
    assert!(user_seen().await.unwrap() > u2);

    // Sixteen minutes on, as the service worker: the session, not the account.
    back("sessions", "user_agent", "replay / anne", "16 minutes").await;
    back("users", "email", "anne@theta.test", "16 minutes").await;
    let (s3, u3) = (session_seen().await.unwrap(), user_seen().await.unwrap());
    let mut sw = cookie("anne");
    sw.insert(
        "x-theta-client",
        HeaderValue::from_static("theta-web-sw/1.0"),
    );
    session::resolve(&w.state, &sw).await.unwrap().unwrap();
    assert!(session_seen().await.unwrap() > s3);
    assert_eq!(user_seen().await.unwrap(), u3);

    // A session that does not authenticate stamps nothing.
    let before = seen("sessions", "user_agent", "replay / jens-revoked".into()).await;
    assert!(
        session::resolve(&w.state, &cookie("jens-revoked"))
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        seen("sessions", "user_agent", "replay / jens-revoked".into()).await,
        before
    );
    w.drop().await;
}

/// THE CONTRACT GATE FOR EVERY WIRED ROUTE. The repository's own OpenAPI gates
/// (scripts/ci/openapi-check.sh and friends) compare documents generated from
/// the Zod schemas, so they cannot see what a Rust handler answers. This
/// walks the wired routes (`theta_server::wired::WIRED`) and validates each
/// handler's real responses against the response schemas of its operation in
/// backend/openapi.json, the same document those gates guard.
///
/// A wired operation FAILS here until `contract_cases` has cases for it that
/// answer every status it has to prove: each success it documents, and each
/// status its rule of visibility denies with (`Operation::statuses_to_prove`).
#[tokio::test]
async fn responses_match_the_openapi_contract() {
    use std::collections::{BTreeSet, HashMap};
    use theta_server::openapi::Document;
    use theta_server::wired::Table;

    let doc = Document::committed().unwrap();
    let table = Table::committed().unwrap();
    let mut validators = HashMap::new();
    let mut validator = |schema_ref: String| {
        validators
            .entry(schema_ref.clone())
            .or_insert_with(|| {
                // The whole document is the schema resource, so
                // `#/components/...` references resolve; the root `$ref`
                // selects the response schema.
                let mut schema = doc.root().clone();
                schema["$ref"] = schema_ref.into();
                std::sync::Arc::new(jsonschema::draft202012::new(&schema).unwrap())
            })
            .clone()
    };

    let w = World::new("contract").await;
    for route in table.routes() {
        let operation = route.operation();
        let name = operation.name();
        let mut answered = BTreeSet::new();
        for case in contract_cases(&w, &name).await {
            let label = format!("{name}, {}", case.label);
            let mut target = route.template().to_owned();
            for (param, value) in &case.path {
                target = target.replace(&format!("{{{param}}}"), value);
            }
            let path: HashMap<String, String> = case
                .path
                .iter()
                .map(|(param, value)| ((*param).to_owned(), value.clone()))
                .collect();
            // Through the same door as a real request: a case the route
            // leaves to the original proves nothing about the handler.
            let call = route
                .accept(&target.parse().unwrap(), &path, &case.headers)
                .unwrap_or_else(|why| panic!("{label}: goes to the original: {why}"));
            let response = route.answer(&w.state, &call).await.unwrap();
            let status = response.status().as_u16();
            let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
            // A case says what it is there to prove: a 404 that was meant
            // to be a 200 (or a missing group standing in for a denied one)
            // must not count.
            assert_eq!(status, case.expect, "{label}");
            assert!(
                operation.documented.contains(&status),
                "{label}: status {status} is not in the contract"
            );
            match operation.response_schema_ref(&doc, status) {
                None => assert!(body.is_empty(), "{label}: {status} documents no body"),
                Some(schema_ref) => {
                    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
                    let errors: Vec<String> = validator(schema_ref)
                        .iter_errors(&json)
                        .map(|e| format!("{e} at {}", e.instance_path))
                        .collect();
                    assert!(errors.is_empty(), "{label} {status}: {errors:?}\n{json}");
                }
            }
            answered.insert(status);
        }
        let unproven = operation.unproven(&answered);
        assert!(
            unproven.is_empty(),
            "{name}: no contract case answered {unproven:?}; add them to `contract_cases`"
        );
        // The gate must be able to FAIL: without cases there is always
        // something left to prove.
        assert!(!operation.unproven(&BTreeSet::new()).is_empty(), "{name}");
    }

    // And a body off the contract is refused.
    let folders = doc
        .operation(&axum::http::Method::GET, "/groups/{ref}/documents/folders")
        .unwrap();
    let ok = validator(folders.response_schema_ref(&doc, 200).unwrap());
    let wrong =
        serde_json::json!({"data": [{"id": "1", "name": "x"}], "meta": {"requestId": "req_x"}});
    assert!(!ok.is_valid(&wrong));
    let not_found = validator(folders.response_schema_ref(&doc, 404).unwrap());
    let wrong = serde_json::json!({"error": {"code": "notFound"}, "meta": {"requestId": "req_x"}});
    assert!(!not_found.is_valid(&wrong));
    w.drop().await;
}

/// One request of the contract test: who asks, and for what.
struct ContractCase {
    label: String,
    headers: HeaderMap,
    path: Vec<(&'static str, String)>,
    /// The status this case exists to prove.
    expect: u16,
}

/// The cases of each wired operation, by the name of its parity row. An
/// operation without an arm has no cases, and the contract test fails for it.
async fn contract_cases(w: &World, operation: &str) -> Vec<ContractCase> {
    match operation {
        "GET /groups/{ref}/documents/folders" => {
            // Each group with who may read its content (the module comment
            // has the memberships). Every 404 here is a DENIAL of a group
            // that exists: karin is platform staff and still gets 404 where
            // she is not a member.
            let mut cases = Vec::new();
            for (group, readers) in [
                (
                    "Haveklubben Østerbro",
                    &["anonymous", "mette", "ole", "karin"][..],
                ),
                ("Digitale frivillige", &["mette", "karin"]),
                ("Planlægning af sommerfesten", &["mette", "karin"]),
                ("Bestyrelsen", &["mette"]),
            ] {
                let id = w.group(group).await.to_string();
                for (who, headers) in [
                    ("anonymous", HeaderMap::new()),
                    ("mette", cookie("mette")),
                    ("ole", cookie("ole")),
                    ("karin", cookie("karin")),
                ] {
                    cases.push(ContractCase {
                        label: format!("{group} as {who}"),
                        headers,
                        path: vec![("ref", id.clone())],
                        expect: if readers.contains(&who) { 200 } else { 404 },
                    });
                }
            }
            cases
        }
        _ => Vec::new(),
    }
}
