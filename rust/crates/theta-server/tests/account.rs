//! A person's own account through Rust, against a real database: `GET /me`,
//! `GET /meta` and `GET /sessions` (#6).
//!
//! NEEDS the replay template (`rust/scripts/replay/setup-template.sh`), like
//! `slice0.rs`: each test clones it into a database of its own and drops it
//! afterwards. Nothing skips when Postgres is missing.
//!
//! The front-door replay proves these routes byte for byte for the
//! snapshot's people. What is here is what a recording of fixed requests
//! cannot show:
//!   - who must NOT see what: one person's sessions are never in another's
//!     list, by any cursor; a dead session or a suspended or deleted account
//!     is the anonymous viewer;
//!   - the arms of `Me` no persona has (a verified account, an experiment, a
//!     picture, no name, the welcome screen);
//!   - paging, which needs more sessions than any persona holds;
//!   - `?ifChanged=` across a change.
//!
//! The people are the snapshot's (see `slice0.rs`): mette, ole, anne, and
//! karin, who is a site admin with unread notifications and an unread
//! conversation.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method};
use axum::response::Response;
use base64::Engine;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use std::sync::Arc;
use theta_server::crypto::KeyRing;
use theta_server::db::ViewerTx;
use theta_server::platform::Settings;
use theta_server::request::{self, Caller, Incoming};
use theta_server::session::Freshness;
use theta_server::shared_state::SharedState;
use theta_server::{AppState, Error, me, meta, sessions, state};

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

/// The one place an `AppState` is put together: the dev ring, and the
/// settings of `environment` (empty: every default).
fn app_state(pool: PgPool, environment: &[(&str, &str)]) -> AppState {
    let lookup = |name: &str| {
        environment
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned())
    };
    let settings = Settings::from_lookup(lookup, None);
    AppState {
        pool,
        keys: Arc::new(KeyRing::dev(b"dev-insecure-master-key-00000000")),
        // The limiter and the session cache have tests of their own
        // (tests/shared_state.rs); here every request asks the database.
        shared: SharedState::off(),
        settings: theta_server::config::Settings::from_lookup(lookup)
            .expect("a test's environment is one the original reads"),
        platform: Arc::new(settings),
    }
}

/// A request as the front door hands it to a handler: the session resolved
/// and the caller let in by `request::answer`, as for a wired route.
async fn asked<F, Fut>(
    state: &AppState,
    path: &str,
    headers: &HeaderMap,
    freshness: Freshness,
    handler: F,
) -> Result<Response, Error>
where
    F: FnOnce(Caller) -> Fut,
    Fut: Future<Output = Result<Response, Error>>,
{
    let incoming = Incoming {
        method: &Method::GET,
        path,
        headers,
        peer: std::net::Ipv4Addr::LOCALHOST.into(),
    };
    request::answer(state, &incoming, freshness, handler).await
}

async fn get_me(
    state: &AppState,
    headers: &HeaderMap,
    if_changed: Option<&str>,
) -> Result<Response, Error> {
    asked(state, "/api/v1/me", headers, Freshness::Fresh, |caller| {
        me::get_me(state, caller, if_changed)
    })
    .await
}

async fn get_meta(state: &AppState, headers: &HeaderMap) -> Result<Response, Error> {
    asked(
        state,
        "/api/v1/meta",
        headers,
        Freshness::MayBeCached,
        |caller| meta::get_meta(state, caller),
    )
    .await
}

/// `GET /sessions` is not wired yet; this is how it will be asked.
async fn get_sessions(
    state: &AppState,
    headers: &HeaderMap,
    cursor: Option<&str>,
    limit: Option<&str>,
) -> Result<Response, Error> {
    asked(
        state,
        "/api/v1/sessions",
        headers,
        Freshness::MayBeCached,
        |caller| sessions::get_sessions(state, caller, cursor, limit),
    )
    .await
}

/// A private clone of the snapshot, dropped when the test ends.
struct World {
    name: String,
    state: AppState,
    admin: PgPool,
}

/// A response, read: its status, the headers a test asks about, the body.
struct Answer {
    status: u16,
    www_authenticate: Option<String>,
    text: String,
    json: Value,
}

impl Answer {
    async fn of(response: Response) -> Self {
        let status = response.status().as_u16();
        let www_authenticate = response
            .headers()
            .get("www-authenticate")
            .map(|v| v.to_str().unwrap().to_owned());
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "application/json; charset=utf-8"
        );
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        let json = serde_json::from_str(&text).unwrap();
        Self {
            status,
            www_authenticate,
            text,
            json,
        }
    }

    /// The body with its one random part, the request id, blanked.
    fn stable(&self) -> String {
        let at = self.text.find("\"requestId\":\"").unwrap() + 13;
        format!("{}…{}", &self.text[..at], &self.text[at + 16..])
    }

    /// The `data` member exactly as it was sent.
    fn data_text(&self) -> &str {
        let end = self.text.rfind(",\"meta\":").unwrap();
        &self.text["{\"data\":".len()..end]
    }

    fn state(&self) -> &str {
        self.json["meta"]["state"].as_str().unwrap()
    }

    fn ids(&self) -> Vec<i64> {
        self.json["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_i64().unwrap())
            .collect()
    }
}

impl World {
    async fn new(test: &str) -> Self {
        let name = format!("theta_rust_account_{}_{test}", std::process::id());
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
        theta_server::db::refuse_privileged_role(&pool)
            .await
            .unwrap();
        let admin = PgPoolOptions::new()
            .max_connections(2)
            .connect(&admin_url(&name))
            .await
            .unwrap();
        Self {
            name,
            state: app_state(pool, &[]),
            admin,
        }
    }

    /// The same database under another environment.
    fn with_environment(&self, environment: &[(&str, &str)]) -> AppState {
        app_state(self.state.pool.clone(), environment)
    }

    async fn user(&self, persona: &str) -> i64 {
        sqlx::query_scalar("select id from users where email = $1")
            .bind(format!("{persona}@theta.test"))
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    /// As the superuser: what the test arranges, never what it asserts with.
    async fn arrange(&self, sql: &str, user: i64) {
        sqlx::query(sql)
            .bind(user)
            .execute(&self.admin)
            .await
            .unwrap_or_else(|e| panic!("{sql}: {e}"));
    }

    async fn me(&self, headers: &HeaderMap, if_changed: Option<&str>) -> Answer {
        Answer::of(get_me(&self.state, headers, if_changed).await.unwrap()).await
    }

    async fn sessions(
        &self,
        headers: &HeaderMap,
        cursor: Option<&str>,
        limit: Option<&str>,
    ) -> Answer {
        let response = get_sessions(&self.state, headers, cursor, limit)
            .await
            .unwrap();
        Answer::of(response).await
    }

    /// A live session for `user`, made `age` ago; returns its id.
    async fn add_session(&self, user: i64, label: &str, age: &str) -> i64 {
        sqlx::query_scalar(&format!(
            "insert into sessions (user_id, token_hash, user_agent, expires_at, created_at)
             values ($1, $2, $3, '2099-01-01', now() - interval '{age}') returning id"
        ))
        .bind(user)
        .bind(format!("k1.test-{label}"))
        .bind(label)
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
fn bearer(persona: &str) -> HeaderMap {
    headers(&[("authorization", format!("Bearer {}", token(persona)))])
}

const ANONYMOUS_ME: &str =
    r#"{"data":null,"meta":{"requestId":"…","state":"st_74234e98afe7498f","pollAfterMs":15000}}"#;
const UNAUTHENTICATED: &str = r#"{"error":{"code":"unauthenticated","message":"Du skal være logget ind.","fields":null,"retryAfter":null},"meta":{"requestId":"…"}}"#;

#[tokio::test]
async fn me_is_the_person_behind_either_carrier_and_null_for_the_anonymous_viewer() {
    let w = World::new("me").await;

    for persona in ["mette", "ole", "anne", "karin"] {
        let by_cookie = w.me(&cookie(persona), None).await;
        let by_bearer = w.me(&bearer(persona), None).await;
        assert_eq!(by_cookie.status, 200);
        assert_eq!(by_cookie.stable(), by_bearer.stable(), "{persona}");
        let data = &by_cookie.json["data"];
        assert_eq!(data["id"], w.user(persona).await, "{persona}");
        assert_eq!(data["email"], format!("{persona}@theta.test"));
        // The state is the hash of the document as it was sent.
        assert_eq!(by_cookie.state(), state::of_payload(by_cookie.data_text()));
        assert_eq!(by_cookie.json["meta"]["pollAfterMs"], 15000);
    }

    // ANONYMOUS IS A VIEWER: 200 with null, never 401. So is everybody whose
    // credential does not authenticate, whatever else the request carries.
    let good = token("mette");
    for (who, headers) in [
        ("no credential", HeaderMap::new()),
        ("a revoked session", cookie("jens-revoked")),
        ("an expired session", cookie("soeren-expired")),
        (
            "a key id that is not in the ring",
            headers(&[("cookie", format!("_t=k9.{}", &good[3..]))]),
        ),
        (
            "no key id",
            headers(&[("cookie", format!("_t={}", &good[3..]))]),
        ),
        (
            "a bad bearer beside a good cookie",
            headers(&[
                ("authorization", "Bearer k1.nope".to_owned()),
                ("cookie", format!("_t={good}")),
            ]),
        ),
    ] {
        let answer = w.me(&headers, None).await;
        assert_eq!(answer.status, 200, "{who}");
        assert_eq!(answer.stable(), ANONYMOUS_ME, "{who}");
    }
    w.drop().await;
}

/// The session lookup refuses a suspended or a deleted account, so its
/// session signs nobody in: `/me` is null and the session list is refused.
#[tokio::test]
async fn a_suspended_or_deleted_account_is_the_anonymous_viewer() {
    let w = World::new("account_state").await;
    let ole = w.user("ole").await;
    let signed_in = async || {
        let me = w.me(&cookie("ole"), None).await;
        let list = w.sessions(&bearer("ole"), None, None).await;
        (!me.json["data"].is_null(), list.status)
    };
    assert_eq!(signed_in().await, (true, 200));

    w.arrange(
        "update users set suspended_till = '2099-01-01' where id = $1",
        ole,
    )
    .await;
    assert_eq!(w.me(&cookie("ole"), None).await.stable(), ANONYMOUS_ME);
    assert_eq!(signed_in().await, (false, 401), "suspended");

    // A suspension that has run out is over.
    w.arrange(
        "update users set suspended_till = now() - interval '1 second' where id = $1",
        ole,
    )
    .await;
    assert_eq!(signed_in().await, (true, 200), "suspension over");

    w.arrange("update users set deleted_at = now() where id = $1", ole)
        .await;
    assert_eq!(signed_in().await, (false, 401), "deleted");
    w.drop().await;
}

/// The arms of `Me` that no persona of the snapshot reaches.
#[tokio::test]
async fn me_shows_what_the_account_is() {
    let w = World::new("me_arms").await;
    let ole = w.user("ole").await;
    let me = async || w.me(&cookie("ole"), None).await.json["data"].clone();

    let plain = me().await;
    assert_eq!(plain["name"], "Ole Pedersen");
    assert_eq!(
        plain["verification"],
        serde_json::json!({"isVerified": false, "method": null, "requiredFrom": null, "enforced": false})
    );
    assert_eq!(plain["experiments"], serde_json::json!([]));
    assert_eq!(
        plain["can"],
        serde_json::json!({"createGroup": true, "administerSite": false, "invite": true})
    );
    assert_eq!(plain["welcome"], false);
    assert_eq!(plain["hasPassword"], true);
    assert_eq!(plain["dmSharedGroupsOnly"], false);
    assert!(plain["groupActivity"].is_string());

    // How the account is verified: by MitID, by Theta, or (a bot) by
    // definition and by no method. MitID wins over Theta.
    w.arrange("update users set is_bot = true where id = $1", ole)
        .await;
    let v = me().await["verification"].clone();
    assert_eq!(
        (&v["isVerified"], &v["method"]),
        (&true.into(), &Value::Null)
    );
    w.arrange(
        "insert into theta_verifications (user_id, note) values ($1, 'seen at the door')",
        ole,
    )
    .await;
    assert_eq!(me().await["verification"]["method"], "theta");
    w.arrange(
        "insert into user_profiles (user_id, verified_at, dm_shared_groups_only) values ($1, now(), true)",
        ole,
    )
    .await;
    let verified = me().await;
    assert_eq!(verified["verification"]["method"], "mitid");
    assert_eq!(verified["verification"]["isVerified"], true);
    assert_eq!(verified["dmSharedGroupsOnly"], true);
    w.arrange(
        "update theta_verifications set revoked_at = now() where user_id = $1",
        ole,
    )
    .await;
    w.arrange(
        "update user_profiles set verified_at = null where user_id = $1",
        ole,
    )
    .await;
    w.arrange("update users set is_bot = false where id = $1", ole)
        .await;
    assert_eq!(me().await["verification"]["isVerified"], false, "revoked");

    // Experiments: granted ones the application knows, in name order; the
    // ones switched on among them.
    w.arrange(
        "insert into user_features (user_id, feature, enabled, opted_in) values
           ($1, 'news', true, true), ($1, 'calls', true, false),
           ($1, 'channels', false, true), ($1, 'retired-experiment', true, true)",
        ole,
    )
    .await;
    let granted = me().await;
    assert_eq!(granted["experiments"], serde_json::json!(["calls", "news"]));
    assert_eq!(granted["enabledExperiments"], serde_json::json!(["news"]));

    // A picture, no name, no password, preferences, a moderator.
    let upload: i64 = sqlx::query_scalar("select id from uploads order by id limit 1")
        .fetch_one(&w.admin)
        .await
        .unwrap();
    w.arrange(
        &format!(
            "update users set avatar_upload_id = {upload}, first_name = '  ', last_name = null,
               password_hash = null, password_algorithm = null, can_invite = false, moderator = true,
               locale = 'kl', theme = 'dark', text_size = 'large', bold_text = true, high_contrast = false
             where id = $1"
        ),
        ole,
    )
    .await;
    let changed = me().await;
    assert_eq!(changed["name"], format!("Bruger {ole}"));
    // The stored halves stay raw: the editor binds to them.
    assert_eq!(changed["firstName"], "  ");
    assert_eq!(changed["lastName"], Value::Null);
    assert_eq!(changed["hasPassword"], false);
    assert_eq!(
        changed["avatar"]["medium"],
        format!("/api/v1/media/{upload}/s96")
    );
    // A site MODERATOR is staff and does not administer the site.
    assert_eq!(
        changed["can"],
        serde_json::json!({"createGroup": true, "administerSite": false, "invite": false})
    );
    assert_eq!(
        (
            &changed["locale"],
            &changed["theme"],
            &changed["textSize"],
            &changed["boldText"],
            &changed["highContrast"]
        ),
        (
            &"kl".into(),
            &"dark".into(),
            &"large".into(),
            &true.into(),
            &false.into()
        )
    );
    let karin = w.me(&cookie("karin"), None).await;
    assert_eq!(karin.json["data"]["can"]["administerSite"], true);

    // The welcome screen: never welcomed AND in no group right now.
    assert_eq!(changed["welcome"], false, "in a group");
    w.arrange(
        "update memberships set status = 'pending' where user_id = $1",
        ole,
    )
    .await;
    let newcomer = me().await;
    assert_eq!(newcomer["welcome"], true);
    assert_eq!(newcomer["groupActivity"], Value::Null, "no group to watch");
    w.arrange("update users set welcomed_at = now() where id = $1", ole)
        .await;
    assert_eq!(me().await["welcome"], false, "welcomed");
    w.drop().await;
}

/// The badges are counts the person can clear, each from the rule its own
/// screen lists by.
#[tokio::test]
async fn the_badges_count_what_the_screens_list() {
    let w = World::new("badges").await;
    let karin = w.user("karin").await;
    let badges = async || w.me(&cookie("karin"), None).await.json["data"]["badges"].clone();
    let count = |badges: &Value, name: &str| badges[name].as_i64().unwrap();

    // The snapshot gives her unread notifications and an unread conversation
    // (the replay holds the numbers to the original's); what is held here is
    // how each moves.
    let before = badges().await;
    let unread = count(&before, "unreadNotificationCount");
    assert!(unread > 0, "{before}");
    assert_eq!(count(&before, "unreadConversationCount"), 1);
    assert_eq!(count(&before, "unreadMessageCount"), 1);
    assert_eq!(before["hasUnseenDmActivity"], false);

    // Everyone who joined through your link is ONE row; a direct message
    // and a row kept out of the bell are none.
    w.arrange(
        "insert into notifications (user_id, notification_type, in_bell) values
           ($1, 1024, true), ($1, 1024, true), ($1, 1024, true), ($1, 1016, true), ($1, 1002, false)",
        karin,
    )
    .await;
    assert_eq!(
        count(&badges().await, "unreadNotificationCount"),
        unread + 1
    );
    // Somebody else's unread rows are not hers.
    let ole = w.user("ole").await;
    w.arrange(
        "insert into notifications (user_id, notification_type) values ($1, 1002), ($1, 1003)",
        ole,
    )
    .await;
    assert_eq!(
        count(&badges().await, "unreadNotificationCount"),
        unread + 1
    );
    w.arrange(
        "update notifications set read = true where user_id = $1",
        karin,
    )
    .await;
    assert_eq!(count(&badges().await, "unreadNotificationCount"), 0);

    // A muted conversation is out of the badge; activity that is not a
    // message raises the conversation count and not the message count.
    w.arrange(
        "update conversation_participants set muted = true where user_id = $1",
        karin,
    )
    .await;
    let muted = badges().await;
    assert_eq!(count(&muted, "unreadConversationCount"), 0);
    assert_eq!(count(&muted, "unreadMessageCount"), 0);
    w.arrange(
        "update conversation_participants set muted = false, has_unseen_activity = true,
           last_read_message_id = (select max(m.id) from messages m
                                    where m.conversation_id = conversation_participants.conversation_id)
         where user_id = $1",
        karin,
    )
    .await;
    let seen = badges().await;
    assert_eq!(count(&seen, "unreadMessageCount"), 0, "read to the end");
    assert_eq!(count(&seen, "unreadConversationCount"), 1);
    assert_eq!(seen["hasUnseenDmActivity"], true);
    w.drop().await;
}

#[tokio::test]
async fn if_changed_answers_unchanged_until_something_rendered_changes() {
    let w = World::new("if_changed").await;
    let karin = w.user("karin").await;
    let first = w.me(&cookie("karin"), None).await;
    let held = first.state().to_owned();

    let poll = w.me(&cookie("karin"), Some(&held)).await;
    assert_eq!(
        poll.stable(),
        format!(
            r#"{{"data":null,"meta":{{"requestId":"…","state":"{held}","unchanged":true,"pollAfterMs":15000}}}}"#
        )
    );
    // A token nobody issued, somebody else's, the anonymous one: a miss is
    // the whole document, never an error.
    let oles = w.me(&cookie("ole"), None).await.state().to_owned();
    for miss in [
        "",
        "st_0000000000000000",
        "garbage",
        &oles,
        "st_74234e98afe7498f",
    ] {
        let answer = w.me(&cookie("karin"), Some(miss)).await;
        assert_eq!(answer.stable(), first.stable(), "{miss:?}");
    }
    // And the anonymous viewer polls the same way.
    let anonymous = w.me(&HeaderMap::new(), Some("st_74234e98afe7498f")).await;
    assert_eq!(anonymous.json["meta"]["unchanged"], true);
    assert_eq!(
        w.me(&HeaderMap::new(), Some(&held)).await.stable(),
        ANONYMOUS_ME
    );

    // A deadline in the token is the client's payload's: far off, it still
    // hits and is echoed whole; passed, the document is sent again.
    let far = format!("{held}.4102444800-a1b2c3");
    let echoed = w.me(&cookie("karin"), Some(&far)).await;
    assert_eq!(echoed.json["meta"]["unchanged"], true);
    assert_eq!(echoed.state(), far);
    let passed = format!("{held}.1700000000-a1b2c3");
    let resent = w.me(&cookie("karin"), Some(&passed)).await;
    assert_eq!(resent.stable(), first.stable());

    // Something the document renders moves the token.
    w.arrange(
        "update notifications set read = true where user_id = $1",
        karin,
    )
    .await;
    let after = w.me(&cookie("karin"), Some(&held)).await;
    assert_eq!(after.json["data"]["badges"]["unreadNotificationCount"], 0);
    assert_ne!(after.state(), held);
    assert!(after.json["meta"].get("unchanged").is_none());
    w.drop().await;
}

/// A document that quotes a signed media URL (a name is the person's own
/// text) and a deployment whose cadence only the original can compute are
/// left to the original, not answered approximately.
#[tokio::test]
async fn what_this_port_does_not_decide_goes_to_the_original() {
    let w = World::new("unported").await;
    let ole = w.user("ole").await;
    let refused =
        async |state: &AppState, headers: &HeaderMap| get_me(state, headers, None).await.err();
    assert!(refused(&w.state, &cookie("ole")).await.is_none());

    w.arrange(
        "update users set first_name = 'see /api/v1/media/7/full?exp=4102444800&sig=k1.abc' where id = $1",
        ole,
    )
    .await;
    assert!(matches!(
        refused(&w.state, &cookie("ole")).await,
        Some(Error::Unported(_))
    ));
    // Everybody else is still answered.
    assert!(refused(&w.state, &cookie("mette")).await.is_none());

    let adaptive = w.with_environment(&[("THETA_POLL_FLOOR_ADAPTIVE", "1")]);
    assert!(matches!(
        refused(&adaptive, &HeaderMap::new()).await,
        Some(Error::Unported(_))
    ));
    assert!(get_meta(&adaptive, &HeaderMap::new()).await.is_ok());

    let unread = w.with_environment(&[("UPLOADS_MAX_IMAGE_SIZE_KB", "1e4")]);
    assert!(matches!(
        refused(&unread, &HeaderMap::new()).await,
        Some(Error::Config(_))
    ));
    assert!(get_meta(&unread, &HeaderMap::new()).await.is_err());
    // The session list reads none of these settings.
    assert!(
        get_sessions(&unread, &cookie("mette"), None, None)
            .await
            .is_ok()
    );
    w.drop().await;
}

#[tokio::test]
async fn the_settings_show_in_me_and_meta() {
    let w = World::new("settings").await;
    let state = w.with_environment(&[
        ("THETA_POLL_AFTER_FLOOR_MS", "60000"),
        ("THETA_VERIFICATION_REQUIRED_FROM", "2026-06-01"),
        ("THETA_BUILD", "abc123"),
    ]);
    let me = Answer::of(get_me(&state, &cookie("ole"), None).await.unwrap()).await;
    assert_eq!(me.json["meta"]["pollAfterMs"], 60000);
    assert_eq!(
        me.json["data"]["verification"],
        serde_json::json!({"isVerified": false, "method": null, "requiredFrom": "2026-06-01", "enforced": true})
    );
    let meta = Answer::of(get_meta(&state, &HeaderMap::new()).await.unwrap()).await;
    assert_eq!(meta.status, 200);
    assert_eq!(meta.json["data"]["build"], "abc123");
    assert_eq!(
        meta.json["data"]["verification"],
        serde_json::json!({"requiredFrom": "2026-06-01", "enforced": true})
    );
    // The same for whoever asks.
    let signed_in = Answer::of(get_meta(&state, &cookie("karin")).await.unwrap()).await;
    assert_eq!(signed_in.json["data"], meta.json["data"]);
    w.drop().await;
}

/// WHO MUST NOT SEE WHAT. `sessions` has no RLS policy, so the handler's own
/// predicate is the whole rule, and this is what holds it.
#[tokio::test]
async fn a_session_list_holds_the_viewers_own_live_sessions_and_nobody_elses() {
    let w = World::new("sessions").await;
    let (mette, ole) = (w.user("mette").await, w.user("ole").await);

    let own = w.sessions(&cookie("ole"), None, None).await;
    assert_eq!(own.status, 200);
    let current = own.ids();
    assert_eq!(
        current.len(),
        1,
        "the snapshot gives each persona one session"
    );
    assert_eq!(
        own.json["data"][0],
        serde_json::json!({
            "id": current[0],
            "createdAt": own.json["data"][0]["createdAt"],
            "lastSeenAt": own.json["data"][0]["lastSeenAt"],
            "expiresAt": "2099-01-01T00:00:00.000Z",
            "userAgent": "replay / ole",
            "ipAddress": null,
            "isCurrent": true,
            "can": {"revoke": true}
        })
    );
    assert_eq!(
        own.json["page"],
        serde_json::json!({"nextCursor": null, "prevCursor": null, "hasMore": false, "limit": 20})
    );

    // More sessions for both, some of them dead.
    let oles_phone = w.add_session(ole, "ole-phone", "1 hour").await;
    let mettes: Vec<i64> = [
        w.add_session(mette, "mette-phone", "1 hour").await,
        w.add_session(mette, "mette-laptop", "2 hours").await,
    ]
    .into();
    let revoked = w.add_session(ole, "ole-revoked", "3 hours").await;
    let expired = w.add_session(ole, "ole-expired", "4 hours").await;
    w.arrange(
        "update sessions set revoked_at = now() where id = $1",
        revoked,
    )
    .await;
    w.arrange(
        "update sessions set expires_at = now() - interval '1 second' where id = $1",
        expired,
    )
    .await;

    // By either carrier: his two live ones, newest first, the one he is
    // asking with marked, and none of hers.
    for headers in [cookie("ole"), bearer("ole")] {
        let list = w.sessions(&headers, None, None).await;
        assert_eq!(list.ids(), [oles_phone, current[0]]);
        let rows = list.json["data"].as_array().unwrap();
        assert_eq!(rows[0]["isCurrent"], false);
        assert_eq!(rows[1]["isCurrent"], true);
        assert!(rows.iter().all(|row| row["can"]["revoke"] == true));
        assert!(!list.text.contains("token") && !list.text.contains("k1."));
    }
    let hers = w.sessions(&cookie("mette"), None, None).await.ids();
    assert_eq!(hers.len(), 3);
    assert!(mettes.iter().all(|id| hers.contains(id)));
    assert!(!hers.contains(&oles_phone) && !hers.contains(&current[0]));

    // HER cursor in HIS hands pages HIS rows: the cursor says where a page
    // starts, never whose it is. Hers starts after a session newer than any
    // of his, so what it pages for him is everything he holds.
    let newest = w.add_session(mette, "mette-newest", "0 seconds").await;
    let her_first = w.sessions(&cookie("mette"), None, Some("1")).await;
    assert_eq!(her_first.ids(), [newest]);
    let her_cursor = her_first.json["page"]["nextCursor"].as_str().unwrap();
    let her_second = w.sessions(&cookie("mette"), Some(her_cursor), None).await;
    assert_eq!(her_second.ids().len(), 3, "the cursor pages her own rows");
    let his = w.sessions(&cookie("ole"), Some(her_cursor), None).await;
    assert_eq!(his.status, 200);
    assert_eq!(his.ids(), [oles_phone, current[0]]);

    // The function under the handler cannot be asked for somebody else's
    // either: it lists for the transaction's viewer and takes no user.
    let mut tx = ViewerTx::begin(&w.state.pool, None).await.unwrap();
    let anonymous = sessions::list(&mut tx, 0, 100, None).await.unwrap();
    assert!(anonymous.items.is_empty() && !anonymous.has_more);
    tx.commit().await.unwrap();

    // Nobody is refused, in the language their request asks for.
    let good = token("ole");
    for headers in [
        HeaderMap::new(),
        cookie("jens-revoked"),
        cookie("soeren-expired"),
        headers(&[("cookie", format!("_t=k9.{}", &good[3..]))]),
        headers(&[("cookie", format!("_t={}", &good[3..]))]),
        headers(&[
            ("authorization", "Bearer k1.nope".to_owned()),
            ("cookie", format!("_t={good}")),
        ]),
    ] {
        let refused = w.sessions(&headers, None, None).await;
        assert_eq!(refused.status, 401);
        assert_eq!(refused.www_authenticate.as_deref(), Some("Bearer"));
        assert_eq!(refused.stable(), UNAUTHENTICATED);
    }
    let english = w
        .sessions(
            &headers(&[("cookie", "theta_locale=en".into())]),
            None,
            None,
        )
        .await;
    assert_eq!(english.status, 401);
    assert_eq!(english.json["error"]["message"], "You need to sign in.");
    w.drop().await;
}

#[tokio::test]
async fn the_session_list_pages_by_cursor_without_losing_a_row() {
    let w = World::new("paging").await;
    let anne = w.user("anne").await;
    let current = w.sessions(&cookie("anne"), None, None).await.ids()[0];

    // Five more. Two share a millisecond and differ in microseconds, and two
    // share the very instant: the cases a millisecond key or an id-less
    // comparison would lose a row on.
    let mut made = Vec::new();
    for (label, created) in [
        ("a", "2026-01-05 10:00:00.123456+00"),
        ("b", "2026-01-05 10:00:00.123999+00"),
        ("c", "2026-01-04 09:00:00+00"),
        ("d", "2026-01-04 09:00:00+00"),
        ("e", "2026-01-03 08:00:00+00"),
    ] {
        let id: i64 = sqlx::query_scalar(
            "insert into sessions (user_id, token_hash, user_agent, expires_at, created_at)
             values ($1, $2, $3, '2099-01-01', $4::timestamptz) returning id",
        )
        .bind(anne)
        .bind(format!("k1.test-paging-{label}"))
        .bind(label)
        .bind(created)
        .fetch_one(&w.admin)
        .await
        .unwrap();
        made.push((created, id));
    }
    // `created_at DESC, id DESC`, with the snapshot's session wherever its
    // own time puts it (it was made after all of these).
    let mut expected: Vec<i64> = vec![current];
    made.sort_by(|a, b| b.cmp(a));
    expected.extend(made.iter().map(|(_, id)| *id));

    let whole = w.sessions(&cookie("anne"), None, None).await;
    assert_eq!(whole.ids(), expected);
    assert_eq!(whole.json["page"]["hasMore"], false);

    for limit in ["1", "2", "3", "5", "6", "100"] {
        let mut walked = Vec::new();
        let mut cursor: Option<String> = None;
        let mut pages = 0;
        loop {
            let page = w
                .sessions(&cookie("anne"), cursor.as_deref(), Some(limit))
                .await;
            assert_eq!(page.status, 200, "limit {limit}");
            assert_eq!(page.json["page"]["limit"].to_string(), limit);
            assert_eq!(page.json["page"]["prevCursor"], Value::Null);
            assert!(page.ids().len() <= limit.parse().unwrap());
            walked.extend(page.ids());
            pages += 1;
            let more = page.json["page"]["hasMore"].as_bool().unwrap();
            assert_eq!(more, page.json["page"]["nextCursor"].is_string());
            if !more {
                break;
            }
            cursor = page.json["page"]["nextCursor"].as_str().map(str::to_owned);
            assert!(pages < 20, "the cursor does not advance");
        }
        assert_eq!(walked, expected, "limit {limit}");
    }

    // A cursor that cannot be used here is one answer, whatever is wrong
    // with it; and the anonymous viewer is told to sign in before anything
    // about a cursor.
    let good = w.sessions(&cookie("anne"), None, Some("2")).await.json["page"]["nextCursor"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut tampered = good.clone().into_bytes();
    tampered[5] ^= 1;
    let tampered = String::from_utf8(tampered).unwrap();
    for bad in ["garbage", "x.y", &tampered, &good[..good.len() - 1]] {
        let refused = w.sessions(&cookie("anne"), Some(bad), None).await;
        assert_eq!(refused.status, 400, "{bad}");
        assert_eq!(
            refused.stable(),
            r#"{"error":{"code":"cursorMismatch","message":"Siden kan ikke hentes igen. Prøv at genindlæse.","fields":null,"retryAfter":null},"meta":{"requestId":"…"}}"#
        );
        let anonymous = w.sessions(&HeaderMap::new(), Some(bad), None).await;
        assert_eq!(anonymous.status, 401, "{bad}");
    }
    // An empty `?cursor=` is no cursor.
    assert_eq!(
        w.sessions(&cookie("anne"), Some(""), None).await.ids(),
        expected
    );
    w.drop().await;
}
