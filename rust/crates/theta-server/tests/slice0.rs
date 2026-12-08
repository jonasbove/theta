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
//!
//! and, since the snapshot was widened (#4; `rust/scripts/replay/personas.mts`
//! has every persona, `widen-snapshot.mts` makes the rows):
//!   Kompostholdet                 public, OPEN sub-group of Haveklubben
//!   Nøgleholdet                   public, members-only sub-group of Haveklubben
//!   Nedlagt forening              soft-deleted; anne was its admin
//!   each of these seven groups has a legacy slug (`haveklubben-oesterbro`, …)
//!   in the public, the private and the secret group: pernille is pending
//!   (not in the public one), ida invited, bent banned, erik expelled,
//!   susanne an active member suspended until 2099, mads a moderator
//!   asta is an admin of Haveklubben only, so an inherited admin of its sub-groups
//!   kasper's account is suspended, dorte's deleted, ulla's never activated
//!   (all three are members of the public and the private group)
//!   emma's stored locale is `en`, nuka's `kl`; both are in the public group only
//!   stig is platform staff (site moderator) and is in no group at all
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use base64::Engine;
use sha2::{Digest, Sha256};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use theta_server::AppState;
use theta_server::crypto::KeyRing;
use theta_server::db::{self, ViewerTx};
use theta_server::documents::get_folders;
use theta_server::request::{self, Incoming};
use theta_server::session::{self, Carrier, Freshness};
use theta_server::shared_state::SharedState;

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
            state: AppState {
                pool,
                keys,
                // The limiter and the session cache have tests of their own
                // (tests/shared_state.rs); here every request asks the database.
                shared: SharedState::off(),
                settings: Default::default(),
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

    async fn folders(&self, headers: &HeaderMap, group_ref: &str) -> (StatusCode, String) {
        let incoming = Incoming {
            method: &Method::GET,
            path: "/api/v1/groups/x/documents/folders",
            headers,
            peer: std::net::Ipv4Addr::LOCALHOST.into(),
        };
        let response = request::answer(&self.state, &incoming, Freshness::MayBeCached, |caller| {
            get_folders(&self.state, caller, group_ref)
        })
        .await
        .unwrap();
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
/// The same session by the app's carrier.
fn bearer(persona: &str) -> HeaderMap {
    headers(&[("authorization", format!("Bearer {}", token(persona)))])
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

/// The widened snapshot (#4): every membership status, a suspended member,
/// the accounts that hold no session, both sub-group audiences, and a group
/// addressed by its slug at each privacy level.
#[tokio::test]
async fn a_persona_reads_what_their_standing_allows() {
    let w = World::new("standing").await;
    let public = w.group("Haveklubben Østerbro").await.to_string();
    let private = w.group("Digitale frivillige").await.to_string();
    let secret = w.group("Planlægning af sommerfesten").await.to_string();
    let child = w.group("Bestyrelsen").await.to_string();
    let open = w.group("Kompostholdet").await.to_string();
    let members_only = w.group("Nøgleholdet").await.to_string();
    let deleted = w.group("Nedlagt forening").await.to_string();
    let anon = HeaderMap::new;

    // (who, credentials, group, may read)
    let mut cases: Vec<(String, HeaderMap, &str, bool)> = Vec::new();
    // Only an ACTIVE membership opens a private or a secret group. A suspended
    // member is active (read-only); a moderator is a member like any other.
    for (persona, standing, allowed) in [
        ("pernille", "pending", false),
        ("ida", "invited", false),
        ("bent", "banned", false),
        ("erik", "expelled", false),
        ("susanne", "suspended member", true),
        ("mads", "moderator", true),
    ] {
        for (level, group) in [("private", &private), ("secret", &secret)] {
            for (carrier, credentials) in [("cookie", cookie(persona)), ("bearer", bearer(persona))]
            {
                let who = format!("{standing} / {level} / {carrier}");
                cases.push((who, credentials, group, allowed));
            }
        }
    }
    // A public group's content is anyone's, whatever became of their membership.
    for persona in ["ida", "bent", "erik", "susanne", "pernille"] {
        cases.push((
            format!("{persona} / public"),
            cookie(persona),
            &public,
            true,
        ));
    }
    // An admin of another group, and of the parent of none of these, is a stranger.
    cases.push((
        "admin elsewhere / private".into(),
        cookie("asta"),
        &private,
        false,
    ));
    cases.push((
        "admin elsewhere / secret".into(),
        cookie("asta"),
        &secret,
        false,
    ));

    // Platform staff in no group at all: the content rule has no staff arm.
    for (level, group, allowed) in [
        ("public", public.as_str(), true),
        ("private", private.as_str(), false),
        ("secret", secret.as_str(), false),
        ("members-only sub-group", child.as_str(), false),
        (
            "public members-only sub-group",
            members_only.as_str(),
            false,
        ),
        ("private slug", "digitale-frivillige", false),
        ("secret slug", "sommerfesten", false),
    ] {
        cases.push((
            format!("staff in no group / {level}"),
            cookie("stig"),
            group,
            allowed,
        ));
        cases.push((
            format!("staff in no group, bearer / {level}"),
            bearer("stig"),
            group,
            allowed,
        ));
    }

    // The account: a suspended or deleted one has no session that authenticates, so its
    // membership of the private group opens nothing. An unactivated account's
    // session, once it exists, authenticates (the original's lookup does not
    // read `active`; refusing to MAKE one is sign-in's job, #10).
    for (persona, why, allowed) in [
        ("kasper", "suspended account", false),
        ("dorte", "deleted account", false),
        ("ulla", "unactivated account", true),
    ] {
        for (carrier, credentials) in [("cookie", cookie(persona)), ("bearer", bearer(persona))] {
            cases.push((
                format!("{why}, a member / private / {carrier}"),
                credentials,
                &private,
                allowed,
            ));
        }
        cases.push((format!("{why} / public"), cookie(persona), &public, true));
    }

    // Sub-groups. An inherited admin (the parent's admin, no row in the sub-group)
    // reads the sub-group; the parent's moderator and its plain members do not.
    cases.push((
        "inherited admin / members-only sub-group".into(),
        cookie("asta"),
        &child,
        true,
    ));
    cases.push((
        "inherited admin, bearer / members-only sub-group".into(),
        bearer("asta"),
        &child,
        true,
    ));
    cases.push((
        "parent's moderator / members-only sub-group".into(),
        cookie("mads"),
        &child,
        false,
    ));
    cases.push((
        "parent's suspended member / members-only sub-group".into(),
        cookie("susanne"),
        &child,
        false,
    ));
    // A PUBLIC members-only sub-group is public to the parent's active members only.
    for (who, credentials, allowed) in [
        ("anonymous", anon(), false),
        ("parent member", cookie("ole"), true),
        ("parent's suspended member", cookie("susanne"), true),
        ("parent's inherited admin", cookie("asta"), true),
        ("staff outside the parent", cookie("karin"), false),
        ("invited to the parent", cookie("ida"), false),
        ("banned from the parent", cookie("bent"), false),
        ("expelled from the parent", cookie("erik"), false),
        ("outside the parent", cookie("pernille"), false),
        ("suspended account in the parent", cookie("kasper"), false),
        ("deleted account in the parent", cookie("dorte"), false),
    ] {
        cases.push((
            format!("{who} / public members-only sub-group"),
            credentials,
            &members_only,
            allowed,
        ));
    }
    cases.push(("anonymous / open sub-group".into(), anon(), &open, true));
    cases.push((
        "outside the parent / open sub-group".into(),
        cookie("pernille"),
        &open,
        true,
    ));

    // By slug: the LISTED rule decides whether the slug resolves at all, the
    // content rule what the resolved group shows.
    cases.push((
        "anonymous / public slug".into(),
        anon(),
        "haveklubben-oesterbro",
        true,
    ));
    cases.push((
        "anonymous / public slug, other case".into(),
        anon(),
        "Haveklubben-OESTERBRO",
        true,
    ));
    cases.push((
        "anonymous / open sub-group slug".into(),
        anon(),
        "kompostholdet",
        true,
    ));
    cases.push((
        "member / private slug".into(),
        cookie("mette"),
        "digitale-frivillige",
        true,
    ));
    cases.push((
        "member, bearer / private slug".into(),
        bearer("mette"),
        "digitale-frivillige",
        true,
    ));
    cases.push((
        "stranger / private slug".into(),
        cookie("ole"),
        "digitale-frivillige",
        false,
    ));
    cases.push((
        "anonymous / private slug".into(),
        anon(),
        "digitale-frivillige",
        false,
    ));
    cases.push((
        "member / secret slug".into(),
        cookie("mette"),
        "sommerfesten",
        true,
    ));
    cases.push((
        "suspended member / secret slug".into(),
        cookie("susanne"),
        "sommerfesten",
        true,
    ));
    cases.push((
        "moderator, bearer / secret slug".into(),
        bearer("mads"),
        "sommerfesten",
        true,
    ));
    for persona in ["ole", "pernille", "ida", "bent", "erik", "asta", "kasper"] {
        cases.push((
            format!("{persona} / secret slug"),
            cookie(persona),
            "sommerfesten",
            false,
        ));
    }
    cases.push((
        "anonymous / secret slug".into(),
        anon(),
        "sommerfesten",
        false,
    ));
    cases.push((
        "member / members-only sub-group slug".into(),
        cookie("mette"),
        "bestyrelsen",
        true,
    ));
    cases.push((
        "inherited admin / members-only sub-group slug".into(),
        cookie("asta"),
        "bestyrelsen",
        true,
    ));
    cases.push((
        "parent member / members-only sub-group slug".into(),
        cookie("anne"),
        "bestyrelsen",
        false,
    ));
    cases.push((
        "anonymous / members-only sub-group slug".into(),
        anon(),
        "bestyrelsen",
        false,
    ));
    cases.push((
        "anonymous / public members-only sub-group slug".into(),
        anon(),
        "noegleholdet",
        false,
    ));
    cases.push((
        "parent member / public members-only sub-group slug".into(),
        cookie("ole"),
        "noegleholdet",
        true,
    ));
    // A deleted group is gone for the person who was its admin.
    cases.push((
        "its admin / deleted group".into(),
        cookie("anne"),
        &deleted,
        false,
    ));
    cases.push((
        "its admin / deleted group's slug".into(),
        cookie("anne"),
        "nedlagt-forening",
        false,
    ));

    for (who, credentials, group, allowed) in cases {
        let (status, body) = w.folders(&credentials, group).await;
        if allowed {
            assert_eq!(status, StatusCode::OK, "{who}: {body}");
            assert!(!names(&body).is_empty(), "{who}: every group has a folder");
        } else {
            assert_eq!(status, StatusCode::NOT_FOUND, "{who}: {body}");
        }
    }

    // A denied read is in the language the ACCOUNT stores, whatever the cookie says.
    for (persona, cookie_locale, message) in [
        ("emma", "kl", "Not found."),
        ("nuka", "en", "Nassaarineqanngilaq."),
    ] {
        let both = headers(&[(
            "cookie",
            format!("theta_locale={cookie_locale}; _t={}", token(persona)),
        )]);
        for group in [private.as_str(), "sommerfesten"] {
            let (status, body) = w.folders(&both, group).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{persona}: {body}");
            assert!(body.contains(message), "{persona} / {group}: {body}");
        }
    }
    // And a refusal by slug is the document a missing slug gets: a secret
    // group's slug is no oracle for a pending, invited, banned or expelled person.
    let (_, missing) = w.folders(&cookie("bent"), "ingen-saadan-gruppe").await;
    for persona in ["pernille", "ida", "bent", "erik"] {
        let (_, denied) = w.folders(&cookie(persona), "sommerfesten").await;
        assert_eq!(stable(&denied), stable(&missing), "{persona}");
        assert_eq!(stable(&denied), NOT_FOUND, "{persona}");
    }
    w.drop().await;
}

/// RLS, on its own, agrees with the content rule for every status: in the
/// secret group only the active rows read, and a suspended member's is one.
#[tokio::test]
async fn the_database_itself_refuses_every_status_but_active() {
    let w = World::new("rls_status").await;
    let secret = w.group("Planlægning af sommerfesten").await;
    let bare = "select count(*) from document_folders where group_id = $1";
    for (persona, expected) in [
        ("pernille", 0i64),
        ("ida", 0),
        ("bent", 0),
        ("erik", 0),
        ("asta", 0),
        ("susanne", 1),
        ("mads", 1),
        // The policy's staff arm lets platform staff through; the content
        // rule above it does not (`a_persona_reads_what_their_standing_allows`).
        ("stig", 1),
    ] {
        let viewer: i64 = sqlx::query_scalar("select id from users where email = $1")
            .bind(format!("{persona}@theta.test"))
            .fetch_one(&w.admin)
            .await
            .unwrap();
        let mut tx = ViewerTx::begin(&w.state.pool, Some(viewer)).await.unwrap();
        let n: i64 = sqlx::query_scalar(bare)
            .bind(secret)
            .fetch_one(tx.conn())
            .await
            .unwrap();
        tx.commit().await.unwrap();
        assert_eq!(n, expected, "{persona}");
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
        async move {
            session::resolve(&state, &Method::GET, &h, Freshness::MayBeCached)
                .await
                .unwrap()
        }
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
    session::resolve(
        &w.state,
        &Method::GET,
        &cookie("anne"),
        Freshness::MayBeCached,
    )
    .await
    .unwrap()
    .unwrap();
    let (s1, u1) = (session_seen().await.unwrap(), user_seen().await.unwrap());
    // The original's UPDATE stamps `updated_at` with it (Drizzle `$onUpdate`).
    assert_eq!(updated().await, u1);
    assert!(updated().await > updated_before);

    // Again at once: inside both intervals, nothing is written.
    session::resolve(
        &w.state,
        &Method::GET,
        &cookie("anne"),
        Freshness::MayBeCached,
    )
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
    session::resolve(
        &w.state,
        &Method::GET,
        &cookie("anne"),
        Freshness::MayBeCached,
    )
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
    session::resolve(&w.state, &Method::GET, &sw, Freshness::MayBeCached)
        .await
        .unwrap()
        .unwrap();
    assert!(session_seen().await.unwrap() > s3);
    assert_eq!(user_seen().await.unwrap(), u3);

    // A session that does not authenticate stamps nothing.
    let before = seen("sessions", "user_agent", "replay / jens-revoked".into()).await;
    assert!(
        session::resolve(
            &w.state,
            &Method::GET,
            &cookie("jens-revoked"),
            Freshness::MayBeCached
        )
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
            let response = route
                .answer(&w.state, &call, std::net::Ipv4Addr::LOCALHOST.into())
                .await
                .unwrap();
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
        "GET /groups/{ref}/rules" => {
            // The PAGE rule: a stranger reads a private and a secret group's
            // rules by id. Every 404 is a DENIAL of a group that exists: the
            // members-only sub-group from outside its parent (karin is
            // platform staff, which opens its page by id), and the secret
            // group by its slug for whoever is not in it.
            let everyone = &["anonymous", "mette", "ole", "karin", "pernille"][..];
            let mut cases = Vec::new();
            for (group, by, readers) in [
                ("Haveklubben Østerbro", None, everyone),
                ("Digitale frivillige", None, everyone),
                ("Planlægning af sommerfesten", None, everyone),
                (
                    "Planlægning af sommerfesten",
                    Some("sommerfesten"),
                    &["mette", "karin"],
                ),
                ("Bestyrelsen", None, &["mette", "ole", "karin"]),
                ("Kompostholdet", None, everyone),
            ] {
                let id = w.group(group).await.to_string();
                let group_ref = by.map_or(id, str::to_owned);
                for (who, headers) in [
                    ("anonymous", HeaderMap::new()),
                    ("mette", cookie("mette")),
                    ("ole", cookie("ole")),
                    ("karin", cookie("karin")),
                    ("pernille", cookie("pernille")),
                ] {
                    cases.push(ContractCase {
                        label: format!("{group} ({group_ref}) as {who}"),
                        headers,
                        path: vec![("ref", group_ref.clone())],
                        expect: if readers.contains(&who) { 200 } else { 404 },
                    });
                }
            }
            cases
        }
        "GET /groups/{ref}" => {
            // The page rule: a private or secret group's shell is there for a
            // stranger by its id. The 404s are groups that EXIST: a secret
            // group by its slug from outside, a members-only sub-group seen
            // from outside its parent, a deleted group for its own admin.
            let mut cases = Vec::new();
            for group in [
                "Haveklubben Østerbro",
                "Digitale frivillige",
                "Planlægning af sommerfesten",
            ] {
                let id = w.group(group).await.to_string();
                for (who, headers) in [
                    ("anonymous", HeaderMap::new()),
                    ("mette", cookie("mette")),
                    ("ole", cookie("ole")),
                    ("mads", cookie("mads")),
                    ("stig", cookie("stig")),
                ] {
                    cases.push(ContractCase {
                        label: format!("{group} as {who}"),
                        headers,
                        path: vec![("ref", id.clone())],
                        expect: 200,
                    });
                }
            }
            let board = w.group("Bestyrelsen").await.to_string();
            let deleted = w.group("Nedlagt forening").await.to_string();
            for (label, headers, group_ref, expect) in [
                (
                    "the sub-group as its admin",
                    cookie("mette"),
                    board.clone(),
                    200,
                ),
                (
                    "the sub-group as an inherited admin",
                    cookie("asta"),
                    board.clone(),
                    200,
                ),
                (
                    "the sub-group from outside its parent",
                    cookie("pernille"),
                    board,
                    404,
                ),
                (
                    "the secret group's slug as a member",
                    cookie("mette"),
                    "sommerfesten".to_owned(),
                    200,
                ),
                (
                    "the secret group's slug from outside",
                    cookie("ole"),
                    "sommerfesten".to_owned(),
                    404,
                ),
                ("a deleted group as its admin", cookie("anne"), deleted, 404),
            ] {
                cases.push(ContractCase {
                    label: label.to_owned(),
                    headers,
                    path: vec![("ref", group_ref)],
                    expect,
                });
            }
            cases
        }
        "GET /groups/{ref}/documents" => {
            // The CONTENT rule, as for the folders. One public file is given
            // an uploader first, so a row with a `UserSummary` is validated
            // too (the snapshot's files have none).
            let ole: i64 =
                sqlx::query_scalar("select id from users where email = 'ole@theta.test'")
                    .fetch_one(&w.admin)
                    .await
                    .unwrap();
            sqlx::query(
                "update documents set uploaded_by_id = $1 where id = (
                   select d.id from documents d join groups g on g.id = d.group_id
                    where g.name = 'Haveklubben Østerbro' order by d.id limit 1)",
            )
            .bind(ole)
            .execute(&w.admin)
            .await
            .unwrap();
            let mut cases = Vec::new();
            for (group, readers) in [
                (
                    "Haveklubben Østerbro",
                    &["anonymous", "mette", "ole", "stig"][..],
                ),
                ("Digitale frivillige", &["mette"]),
                ("Planlægning af sommerfesten", &["mette"]),
            ] {
                let id = w.group(group).await.to_string();
                for (who, headers) in [
                    ("anonymous", HeaderMap::new()),
                    ("mette", cookie("mette")),
                    ("ole", cookie("ole")),
                    ("stig", cookie("stig")),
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
        "GET /documents/{id}" => {
            // VIEWER-SCOPED: nothing to deny by rule, but a document of a
            // group the viewer may not read is the 404 a missing one is.
            let mut cases = Vec::new();
            for (group, readers) in [
                (
                    "Haveklubben Østerbro",
                    &["anonymous", "mette", "ole", "stig"][..],
                ),
                ("Digitale frivillige", &["mette"]),
                ("Planlægning af sommerfesten", &["mette"]),
            ] {
                let doc: i64 = sqlx::query_scalar(
                    "select d.id from documents d join groups g on g.id = d.group_id
                      where g.name = $1 order by d.id limit 1",
                )
                .bind(group)
                .fetch_one(&w.admin)
                .await
                .unwrap();
                for (who, headers) in [
                    ("anonymous", HeaderMap::new()),
                    ("mette", cookie("mette")),
                    ("ole", cookie("ole")),
                    ("stig", cookie("stig")),
                ] {
                    cases.push(ContractCase {
                        label: format!("a file of {group} as {who}"),
                        headers,
                        path: vec![("id", doc.to_string())],
                        expect: if readers.contains(&who) { 200 } else { 404 },
                    });
                }
            }
            cases
        }
        _ => Vec::new(),
    }
}
