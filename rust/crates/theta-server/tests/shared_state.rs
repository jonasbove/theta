//! The request limiter and the session cache, shared with the original
//! through Postgres (ADR 0006), against a real database.
//!
//! NEEDS the replay template, like `slice0.rs`. "The original" is played by
//! plain SQL on another connection, which is all it does when
//! `THETA_SHARED_STATE=postgres`: `shared_state.rate_limit_hit(...)` for a
//! request it counts and a NOTIFY on `theta_sessions_forgotten` for an account
//! it forgets. That it does exactly that is the other half of these tests,
//! `backend/test/fork-shared-state.test.ts`; the two processes together are
//! the front-door replay of `rust/writes` (the `w50` cases).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method, Uri};
use axum::response::Response;
use base64::Engine;
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgListener, PgPoolOptions};
use sqlx::{Connection, PgConnection, PgPool};
use std::collections::HashMap;
use std::time::Duration;
use theta_server::config::SharedSettings;
use theta_server::crypto::KeyRing;
use theta_server::db::ViewerTx;
use theta_server::request::{self, Incoming};
use theta_server::session::{self, Freshness};
use theta_server::shared_state::client_ip::TrustProxy;
use theta_server::shared_state::rate_limit::{Limiter, Who};
use theta_server::shared_state::{SESSIONS_FORGOTTEN_CHANNEL, SharedState};
use theta_server::wired::Table;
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

const WINDOW_MS: i32 = 3_600_000;

fn settings(max: Option<u32>, cache_ttl_ms: u32) -> SharedSettings {
    SharedSettings {
        limiter: max.map(|max| Limiter {
            max,
            window_ms: WINDOW_MS,
        }),
        session_cache_ttl_ms: cache_ttl_ms,
        trust_proxy: TrustProxy::parse("loopback").unwrap(),
    }
}

/// A private clone of the snapshot, dropped when the test ends.
struct World {
    name: String,
    state: AppState,
    admin: PgPool,
}

impl World {
    async fn new(test: &str, settings: SharedSettings) -> Self {
        let name = format!("theta_rust_shared_{}_{test}", std::process::id());
        let template = env("REPLAY_TEMPLATE_DB", "theta_replay_template");
        let mut root = PgConnection::connect(&admin_url("postgres"))
            .await
            .expect("Postgres is not reachable: run `docker compose up -d`");
        sqlx::query(&format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))
            .execute(&mut root)
            .await
            .unwrap();
        let mut attempt = 0;
        loop {
            match sqlx::query(&format!("CREATE DATABASE {name} TEMPLATE {template}"))
                .execute(&mut root)
                .await
            {
                Ok(_) => break,
                Err(e) if attempt < 40 && e.to_string().contains("being accessed") => {
                    attempt += 1;
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
                Err(e) => panic!(
                    "cannot clone {template} (run rust/scripts/replay/setup-template.sh): {e}"
                ),
            }
        }
        let admin = PgPoolOptions::new()
            .max_connections(3)
            .connect(&admin_url(&name))
            .await
            .unwrap();
        let state = Self::process(&name, settings).await;
        Self { name, state, admin }
    }

    /// One more process on the same database: its own pool, its own cache.
    async fn process(database: &str, settings: SharedSettings) -> AppState {
        let app = url(
            &env("REPLAY_APP_USER", "theta_app"),
            &env("REPLAY_APP_PASSWORD", "theta_app"),
            database,
        );
        let pool = PgPoolOptions::new()
            .max_connections(4)
            .connect(&app)
            .await
            .unwrap();
        let shared = SharedState::start(&pool, settings);
        AppState {
            pool,
            keys: std::sync::Arc::new(KeyRing::dev(b"dev-insecure-master-key-00000000")),
            shared,
            settings: Default::default(),
            platform: std::sync::Arc::new(theta_server::platform::Settings::from_lookup(
                |_| None,
                None,
            )),
        }
    }

    async fn user(&self, email: &str) -> i64 {
        sqlx::query_scalar("select id from users where email = $1")
            .bind(email)
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    async fn public_group(&self) -> String {
        sqlx::query_scalar::<_, i64>("select id from groups where name = 'Haveklubben Østerbro'")
            .fetch_one(&self.admin)
            .await
            .unwrap()
            .to_string()
    }

    /// The original counts one request: its store's `incr`.
    async fn the_original_counts(&self, key: &str) -> i32 {
        sqlx::query_scalar("select hits from shared_state.rate_limit_hit($1, $2)")
            .bind(key)
            .bind(WINDOW_MS)
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    async fn counted(&self, key: &str) -> Option<i32> {
        sqlx::query_scalar("select hits from shared_state.rate_limit_counters where key = $1")
            .bind(key)
            .fetch_optional(&self.admin)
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
fn token(persona: &str) -> String {
    let digest = Sha256::digest(format!("theta-replay-session:{persona}"));
    format!(
        "k1.{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest)
    )
}
fn headers(pairs: &[(&'static str, String)]) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (k, v) in pairs {
        map.insert(*k, HeaderValue::from_str(v).unwrap());
    }
    map
}
fn cookie(persona: &str) -> HeaderMap {
    headers(&[("cookie", format!("_t={}", token(persona)))])
}

/// What a client sees of one answer: status, the limiter's headers, the body
/// without its request id.
#[derive(Debug, PartialEq, Eq)]
struct Seen {
    status: u16,
    limit: Option<String>,
    remaining: Option<String>,
    reset: Option<String>,
    retry_after: Option<String>,
    body: String,
}

impl Seen {
    /// Without the seconds left of the window, which two runs read at two
    /// different moments: the reset, the retry and the number in the 429.
    fn without_the_clock(&self) -> (u16, Option<&str>, Option<&str>, bool, String) {
        let body: String = match self.status {
            429 => self.body.chars().filter(|c| !c.is_ascii_digit()).collect(),
            _ => self.body.clone(),
        };
        (
            self.status,
            self.limit.as_deref(),
            self.remaining.as_deref(),
            self.retry_after.is_some(),
            body,
        )
    }
}

async fn seen(response: Response) -> Seen {
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .map(|v| v.to_str().unwrap().to_owned())
    };
    let (limit, remaining, reset, retry_after) = (
        header("x-ratelimit-limit"),
        header("x-ratelimit-remaining"),
        header("x-ratelimit-reset"),
        header("retry-after"),
    );
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    let body = String::from_utf8(body.to_vec()).unwrap();
    let at = body.find("\"requestId\":\"").unwrap() + 13;
    Seen {
        status,
        limit,
        remaining,
        reset,
        retry_after,
        body: format!("{}…{}", &body[..at], &body[at + 16..]),
    }
}

const FOLDERS: &str = "/api/v1/groups/x/documents/folders";

/// The wired route, as the front door reaches it: accepted by its
/// declaration, then answered through `request::answer`.
async fn ask(state: &AppState, headers: &HeaderMap, group: &str) -> Result<Response, Error> {
    let table = Table::committed().unwrap();
    let route = table
        .route(&Method::GET, "/api/v1/groups/{ref}/documents/folders")
        .unwrap();
    let uri: Uri = format!("/api/v1/groups/{group}/documents/folders")
        .parse()
        .unwrap();
    let path = HashMap::from([("ref".to_owned(), group.to_owned())]);
    let call = route.accept(&uri, &path, headers).unwrap();
    route
        .answer(state, &call, std::net::Ipv4Addr::LOCALHOST.into())
        .await
}

async fn folders(state: &AppState, headers: &HeaderMap, group: &str) -> Seen {
    seen(ask(state, headers, group).await.unwrap()).await
}

async fn eventually<F, Fut>(what: &str, mut check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = bool>,
{
    for _ in 0..200 {
        if check().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("timed out waiting for: {what}");
}

#[tokio::test]
async fn requests_split_between_the_two_processes_reach_the_limit_where_one_process_would() {
    const MAX: u32 = 5;
    // One process answers all of them.
    let alone = World::new("limit_alone", settings(Some(MAX), 0)).await;
    let group = alone.public_group().await;
    let mut by_one = Vec::new();
    for _ in 0..MAX + 2 {
        by_one.push(folders(&alone.state, &cookie("mette"), &group).await);
    }

    // The same requests, every second one answered by the original.
    let split = World::new("limit_split", settings(Some(MAX), 0)).await;
    let group = split.public_group().await;
    let key = format!("u:{}", split.user("mette@theta.test").await);
    let mut by_two = Vec::new();
    for n in 0..MAX + 2 {
        if n % 2 == 1 {
            let hits = split.the_original_counts(&key).await;
            assert_eq!(
                hits,
                i32::try_from(n).unwrap() + 1,
                "it sees what Rust counted"
            );
            by_two.push(None);
        } else {
            by_two.push(Some(folders(&split.state, &cookie("mette"), &group).await));
        }
    }

    for (n, (one, two)) in by_one.iter().zip(&by_two).enumerate() {
        if let Some(two) = two {
            assert_eq!(
                two.without_the_clock(),
                one.without_the_clock(),
                "request {}",
                n + 1
            );
        }
    }
    let statuses: Vec<u16> = by_one.iter().map(|s| s.status).collect();
    assert_eq!(statuses, [200, 200, 200, 200, 200, 429, 429]);
    assert_eq!(by_one[0].remaining.as_deref(), Some("4"));
    assert_eq!(
        by_one[4].remaining.as_deref(),
        Some("0"),
        "the fifth is served"
    );
    assert_eq!(by_two[6].as_ref().map(|s| s.status), Some(429));
    assert_eq!(
        split.counted(&key).await,
        Some(7),
        "one row, counted by both"
    );

    alone.drop().await;
    split.drop().await;
}

#[tokio::test]
async fn the_refusal_is_the_originals_429_and_the_contracts() {
    let w = World::new("refusal", settings(Some(1), 0)).await;
    let group = w.public_group().await;
    let english = headers(&[("cookie", "theta_locale=en".into())]);
    assert_eq!(folders(&w.state, &english, &group).await.status, 200);
    let refused = folders(&w.state, &english, &group).await;

    // What the original answers with RATE_LIMIT_MAX=1 to the second request,
    // the reset being the full window on a request made at once.
    assert_eq!(refused.status, 429);
    assert_eq!(refused.limit.as_deref(), Some("1"));
    assert_eq!(refused.remaining.as_deref(), Some("0"));
    let seconds: u32 = refused.reset.as_deref().unwrap().parse().unwrap();
    assert!((3_590..=3_600).contains(&seconds), "{seconds}");
    assert_eq!(refused.retry_after, refused.reset);
    assert_eq!(
        refused.body,
        format!(
            r#"{{"error":{{"code":"rateLimited","message":"Too many requests. Try again in {seconds} seconds.","fields":null,"retryAfter":{seconds}}},"meta":{{"requestId":"…"}}}}"#
        )
    );

    // And it is a 429 the OpenAPI document allows this operation to answer.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../backend/openapi.json");
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    doc["$ref"] = "#/paths/~1groups~1%7Bref%7D~1documents~1folders/get/responses/429/content/application~1json/schema".into();
    let schema = jsonschema::draft202012::new(&doc).unwrap();
    let json: serde_json::Value =
        serde_json::from_str(&refused.body.replace('…', "req_x")).unwrap();
    let errors: Vec<String> = schema.iter_errors(&json).map(|e| e.to_string()).collect();
    assert!(errors.is_empty(), "{errors:?}\n{}", refused.body);
    assert!(!schema.is_valid(&serde_json::json!({"error": {"code": "rateLimited"}})));
    w.drop().await;
}

#[tokio::test]
async fn each_caller_has_an_allowance_and_an_anonymous_one_is_their_address() {
    let w = World::new("keys", settings(Some(2), 0)).await;
    let group = w.public_group().await;
    let from = |address: &str| headers(&[("x-forwarded-for", address.into())]);

    // Two addresses behind the trusted hop (the peer is loopback): two keys.
    assert_eq!(
        folders(&w.state, &from("203.0.113.9"), &group)
            .await
            .remaining
            .as_deref(),
        Some("1")
    );
    assert_eq!(
        folders(&w.state, &from("203.0.113.9"), &group)
            .await
            .remaining
            .as_deref(),
        Some("0")
    );
    assert_eq!(
        folders(&w.state, &from("203.0.113.9"), &group).await.status,
        429
    );
    assert_eq!(
        folders(&w.state, &from("198.51.100.7"), &group)
            .await
            .remaining
            .as_deref(),
        Some("1")
    );
    // No header: the peer itself.
    assert_eq!(
        folders(&w.state, &HeaderMap::new(), &group)
            .await
            .remaining
            .as_deref(),
        Some("1")
    );
    // A member is their id, whatever address they come from; and one
    // member's refusal is not another's.
    let mut mette = cookie("mette");
    mette.insert("x-forwarded-for", HeaderValue::from_static("203.0.113.9"));
    assert_eq!(
        folders(&w.state, &mette, &group).await.remaining.as_deref(),
        Some("1")
    );
    assert_eq!(folders(&w.state, &mette, &group).await.status, 200);
    assert_eq!(folders(&w.state, &mette, &group).await.status, 429);
    assert_eq!(folders(&w.state, &cookie("ole"), &group).await.status, 200);

    assert_eq!(w.counted("ip:203.0.113.9").await, Some(3));
    assert_eq!(w.counted("ip:198.51.100.7").await, Some(1));
    assert_eq!(w.counted("ip:127.0.0.1").await, Some(1));
    assert_eq!(
        w.counted(&format!("u:{}", w.user("mette@theta.test").await))
            .await,
        Some(3)
    );

    // The app role spends requests; it cannot read or reset the counters.
    let denied = sqlx::query("delete from shared_state.rate_limit_counters")
        .execute(&w.state.pool)
        .await
        .unwrap_err();
    assert!(denied.to_string().contains("permission denied"), "{denied}");
    w.drop().await;
}

#[tokio::test]
async fn a_request_left_to_the_original_is_not_counted_twice() {
    let w = World::new("refund", settings(Some(5), 0)).await;
    let headers = cookie("mette");
    let incoming = Incoming {
        method: &Method::GET,
        path: FOLDERS,
        headers: &headers,
        peer: std::net::Ipv4Addr::LOCALHOST.into(),
    };
    let key = format!("u:{}", w.user("mette@theta.test").await);

    // The handler cannot answer: the front door sends the request to the
    // original, which counts it. What this side counted is given back.
    let left = request::answer(&w.state, &incoming, Freshness::MayBeCached, |_| async {
        Err(Error::Unported("a test"))
    })
    .await;
    assert!(left.is_err());
    assert_eq!(w.counted(&key).await, Some(0));
    assert_eq!(w.the_original_counts(&key).await, 1);

    // A client address this side cannot be sure of: not counted at all.
    let odd = HeaderMap::from_iter([(
        axum::http::header::HeaderName::from_static("x-forwarded-for"),
        HeaderValue::from_static("203.0.113.9, 127.1"),
    )]);
    let group = w.public_group().await;
    assert!(ask(&w.state, &odd, &group).await.is_err());
    assert_eq!(w.counted("ip:203.0.113.9").await, None);
    assert_eq!(w.counted("ip:127.1").await, None);

    // The paths the original never counts.
    let limiter = w.state.shared.limiter.unwrap();
    for path in ["/health", "/health/live", "/hooks/livekit"] {
        assert_eq!(
            limiter
                .count(&w.state.pool, &Who::Address("127.0.0.1".into()), path)
                .await
                .unwrap(),
            None
        );
    }
    assert_eq!(w.counted("ip:127.0.0.1").await, None);
    w.drop().await;
}

#[tokio::test]
async fn media_bytes_are_counted_in_a_bucket_of_their_own_twenty_times_the_size() {
    let w = World::new("media", settings(Some(2), 0)).await;
    let limiter = w.state.shared.limiter.unwrap();
    let mut headers = HeaderMap::new();
    let verdict = limiter
        .count(&w.state.pool, &Who::Viewer(7), "/api/v1/media/1")
        .await
        .unwrap()
        .unwrap();
    verdict.stamp(&mut headers);
    assert_eq!(headers["x-ratelimit-limit"], "40");
    assert_eq!(headers["x-ratelimit-remaining"], "39");
    assert_eq!(w.counted("u:7|media").await, Some(1));
    assert_eq!(w.counted("u:7").await, None);
    w.drop().await;
}

fn hash(state: &AppState, persona: &str) -> String {
    state.keys.hash_token(&token(persona)).unwrap()
}

async fn resolves(state: &AppState, method: Method, persona: &str, freshness: Freshness) -> bool {
    session::resolve(state, &method, &cookie(persona), freshness)
        .await
        .unwrap()
        .is_some()
}

/// Ask until the answer came from the cache's store: the cache holds nothing
/// until its listener is connected.
async fn cached(state: &AppState, persona: &str) {
    eventually("the session to be cached", || async {
        resolves(state, Method::GET, persona, Freshness::MayBeCached).await;
        let now = chrono::Utc::now().timestamp_millis();
        state
            .shared
            .sessions
            .get(&hash(state, persona), now)
            .is_some()
    })
    .await;
}

async fn revoke_without_a_word(w: &World, state: &AppState, persona: &str) {
    sqlx::query("update sessions set revoked_at = now() where token_hash = $1")
        .bind(hash(state, persona))
        .execute(&w.admin)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_session_the_original_forgets_is_dropped_from_this_cache() {
    let w = World::new("cache_hear", settings(None, 60_000)).await;
    let mette = w.user("mette@theta.test").await;
    cached(&w.state, "mette").await;
    cached(&w.state, "ole").await;

    // Revoked in the database and nobody said so: a GET is still answered
    // from the cache, which is the window the original accepts between pods.
    revoke_without_a_word(&w, &w.state, "mette").await;
    assert!(resolves(&w.state, Method::GET, "mette", Freshness::MayBeCached).await);
    // A write is always judged by the database, and so is a route that asks.
    assert!(!resolves(&w.state, Method::POST, "mette", Freshness::MayBeCached).await);
    assert!(!resolves(&w.state, Method::GET, "mette", Freshness::Fresh).await);

    // The original's `forgetSessionsOf`, announced after its commit.
    sqlx::query("select pg_notify($1, $2)")
        .bind(SESSIONS_FORGOTTEN_CHANNEL)
        .bind(mette.to_string())
        .execute(&w.admin)
        .await
        .unwrap();
    eventually("the announcement to arrive", || async {
        !resolves(&w.state, Method::GET, "mette", Freshness::MayBeCached).await
    })
    .await;
    // Only that account.
    let now = chrono::Utc::now().timestamp_millis();
    assert!(
        w.state
            .shared
            .sessions
            .get(&hash(&w.state, "ole"), now)
            .is_some()
    );

    // A payload that is not an account: everything goes, to be safe.
    sqlx::query("select pg_notify($1, 'x')")
        .bind(SESSIONS_FORGOTTEN_CHANNEL)
        .execute(&w.admin)
        .await
        .unwrap();
    eventually("everything to be forgotten", || async {
        let now = chrono::Utc::now().timestamp_millis();
        w.state
            .shared
            .sessions
            .get(&hash(&w.state, "ole"), now)
            .is_none()
    })
    .await;
    w.drop().await;
}

#[tokio::test]
async fn a_forget_made_here_is_announced_on_commit_and_reaches_another_process() {
    let w = World::new("cache_say", settings(None, 60_000)).await;
    let other = World::process(&w.name, settings(None, 60_000)).await;
    let mette = w.user("mette@theta.test").await;
    let mut heard = PgListener::connect_with(&w.admin).await.unwrap();
    heard.listen(SESSIONS_FORGOTTEN_CHANNEL).await.unwrap();
    cached(&w.state, "mette").await;
    cached(&other, "mette").await;

    // A write that rolls back announces nothing, but has already forgotten
    // here: a lookup during the write must not store the old row.
    let mut tx = ViewerTx::begin(&w.state.pool, Some(mette)).await.unwrap();
    w.state
        .shared
        .forget_sessions_of(&mut tx, mette)
        .await
        .unwrap();
    let now = chrono::Utc::now().timestamp_millis();
    assert!(
        w.state
            .shared
            .sessions
            .get(&hash(&w.state, "mette"), now)
            .is_none()
    );
    drop(tx);
    let silence = tokio::time::timeout(Duration::from_millis(300), heard.recv()).await;
    assert!(
        silence.is_err(),
        "a rolled-back write announced: {silence:?}"
    );
    assert!(
        other
            .shared
            .sessions
            .get(&hash(&other, "mette"), now)
            .is_some()
    );

    // One that commits is heard: by a plain listener (the original's), and
    // by the other Rust process's cache.
    cached(&w.state, "mette").await;
    let mut tx = ViewerTx::begin(&w.state.pool, Some(mette)).await.unwrap();
    sqlx::query("update sessions set revoked_at = now() where token_hash = $1")
        .bind(hash(&w.state, "mette"))
        .execute(tx.conn())
        .await
        .unwrap();
    w.state
        .shared
        .forget_sessions_of(&mut tx, mette)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let said = tokio::time::timeout(Duration::from_secs(5), heard.recv())
        .await
        .expect("an announcement")
        .unwrap();
    assert_eq!(said.payload(), mette.to_string());
    eventually("the other process to forget", || async {
        !resolves(&other, Method::GET, "mette", Freshness::MayBeCached).await
    })
    .await;
    assert!(!resolves(&w.state, Method::GET, "mette", Freshness::MayBeCached).await);

    other.pool.close().await;
    w.drop().await;
}

#[tokio::test]
async fn a_cached_session_still_stamps_a_last_seen_that_is_due() {
    let w = World::new("cache_stamp", settings(None, 60_000)).await;
    let ole = w.user("ole@theta.test").await;
    cached(&w.state, "ole").await;
    let seen = || async {
        sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(
            "select last_seen_at from users where id = $1",
        )
        .bind(ole)
        .fetch_one(&w.admin)
        .await
        .unwrap()
    };
    let first = seen().await;
    assert!(resolves(&w.state, Method::GET, "ole", Freshness::MayBeCached).await);
    assert_eq!(
        seen().await,
        first,
        "a hit inside the minute writes nothing"
    );

    // The cache remembers when it stamped. Make that two minutes ago, as if
    // the entry had been stored then (the TTL here is a minute).
    w.state.shared.sessions.forget_user(ole);
    sqlx::query("update users set last_seen_at = now() - interval '2 minutes' where id = $1")
        .bind(ole)
        .execute(&w.admin)
        .await
        .unwrap();
    let stale = seen().await;
    assert!(resolves(&w.state, Method::GET, "ole", Freshness::MayBeCached).await);
    assert!(seen().await > stale, "due: stamped, cached or not");
    w.drop().await;
}

#[tokio::test]
async fn nothing_is_cached_with_the_cache_off() {
    let w = World::new("cache_off", settings(None, 0)).await;
    assert!(resolves(&w.state, Method::GET, "mette", Freshness::MayBeCached).await);
    revoke_without_a_word(&w, &w.state, "mette").await;
    assert!(!resolves(&w.state, Method::GET, "mette", Freshness::MayBeCached).await);
    w.drop().await;
}
