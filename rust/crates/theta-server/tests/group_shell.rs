//! `GET /api/v1/groups/{ref}`: a group's shell, the access row and the
//! capabilities, and the signed media URL (#7).
//!
//! THREE KINDS OF PROOF, beside the replay (which answers the route for every
//! persona over every group, by id and by slug, byte for byte):
//!
//!   · against the ORIGINAL, with no database: the media URLs, the documents
//!     and every capability are compared with what the original's own
//!     functions answer (`rust/scripts/parity/group-shell-vectors.mts`). The
//!     committed vectors are recomputed here, so a rule the original changes
//!     fails this file;
//!   · against the snapshot: who must NOT see a shell, and what a stranger is
//!     and is not told;
//!   · against rows the snapshot does not have (an unread post, a follow, a
//!     moved cover, sidebar cards, a mention): each test changes its own
//!     clone of the database.
//!
//! NEEDS the replay template (`rust/scripts/replay/setup-template.sh`) and
//! `node` with `backend/node_modules`, like `slice0.rs` and
//! `problem_catalogue.rs`. The people and groups are in `slice0.rs`'s header
//! and `rust/scripts/replay/personas.mts`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::Command;

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::Response;
use base64::Engine;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use theta_server::body::ResolvedMention;
use theta_server::config::Settings;
use theta_server::crypto::KeyRing;
use theta_server::db::{self, ViewerTx};
use theta_server::documents::get_folders;
use theta_server::groups::shell::{self, CardGroup, GroupRow, Render, get_group};
use theta_server::groups::{self, GroupAccess, Rule};
use theta_server::media_url::{Signer, signature_expiry};
use theta_server::problem::ok_body;
use theta_server::request::{self, Incoming};
use theta_server::session::Freshness;
use theta_server::shared_state::SharedState;
use theta_server::{AppState, Error};

const DEV_KEY: &[u8; 32] = b"dev-insecure-master-key-00000000";

// ------------------------------------------------------- the original's word

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Run `group-shell-vectors.mts` with the original's own code.
fn original(args: &[&str]) -> Vec<u8> {
    let output = Command::new("node")
        .arg("--experimental-strip-types")
        .arg(repo().join("rust/scripts/parity/group-shell-vectors.mts"))
        .args(args)
        .current_dir(repo().join("backend"))
        .env("NODE_NO_WARNINGS", "1")
        .output()
        .expect("`node` is needed to run the original");
    assert!(
        output.status.success(),
        "group-shell-vectors.mts failed (is backend/node_modules installed?):\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn vectors() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/group-shell.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn section<'a>(vectors: &'a Value, name: &str) -> &'a Vec<Value> {
    let list = vectors[name].as_array().unwrap();
    assert!(!list.is_empty(), "the vectors have no `{name}`");
    list
}

#[test]
fn the_committed_vectors_are_what_the_original_computes_now() {
    let computed: Value = serde_json::from_slice(&original(&[])).unwrap();
    assert!(
        computed == vectors(),
        "tests/vectors/group-shell.json is not what the original computes now. Regenerate it \
         (cd backend && node --experimental-strip-types \
         ../rust/scripts/parity/group-shell-vectors.mts --write) and port what changed."
    );
}

fn ring(vector: &Value) -> KeyRing {
    let active = vector["activeKeyId"].as_str().unwrap_or("k1");
    match vector["masterKeys"].as_str() {
        Some(raw) => KeyRing::parse(raw, active).unwrap(),
        None => KeyRing::dev(DEV_KEY),
    }
}

/// The replay normalizes `exp=…&sig=…`; this is what proves them: the key
/// derivation for the `media-url` purpose, the active key of a two-key ring,
/// the payload, base64url without padding, and the expiry at the first and
/// the last instant of a window, under three window lengths.
#[test]
fn a_media_url_is_signed_as_the_original_signs_it() {
    let vectors = vectors();
    let mut signed = 0;
    for v in section(&vectors, "mediaUrls") {
        let keys = ring(v);
        let window = v["window"].as_u64().unwrap_or(3600);
        let now_ms = v["nowMs"].as_i64().unwrap();
        let signer = Signer::at(&keys, window, now_ms);
        let url = signer.variant_url_or_null(
            v["uploadId"].as_i64(),
            v["variant"].as_str().unwrap(),
            v["isPublic"].as_bool().unwrap(),
        );
        assert_eq!(url.as_deref(), v["url"].as_str(), "{v}");
        // Only the vector for "no upload" has no expiry.
        match v["expiry"].as_i64() {
            Some(expiry) => assert_eq!(signature_expiry(now_ms, window), expiry, "{v}"),
            None => assert!(v["uploadId"].is_null(), "{v}"),
        }
        signed += usize::from(url.is_some_and(|u| u.contains("&sig=")));
    }
    assert!(signed >= 80, "only {signed} signed URLs were compared");
}

fn access_of(value: &Value, viewer: Option<i64>) -> GroupAccess {
    let mut access: GroupAccess = serde_json::from_value(value.clone()).unwrap();
    access.viewer = viewer;
    access
}

/// `serializeGroup`, answered through the original's `Group` response schema,
/// for rows the recording has none of.
#[test]
fn the_document_is_the_one_the_original_writes() {
    let vectors = vectors();
    let keys = KeyRing::dev(DEV_KEY);
    for v in section(&vectors, "documents") {
        let name = v["name"].as_str().unwrap();
        let row: GroupRow = serde_json::from_value(v["row"].clone()).unwrap();
        let access = access_of(&v["access"], v["viewerId"].as_i64());
        let render = Render {
            mentions: v["render"]["mentions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| ResolvedMention {
                    id: m["id"].as_i64().unwrap(),
                    name: m["name"].as_str().map(str::to_owned),
                })
                .collect(),
            card_groups: serde_json::from_value::<Vec<CardGroup>>(
                v["render"]["cardGroups"].clone(),
            )
            .unwrap(),
        };
        let signer = Signer::at(&keys, 3600, v["nowMs"].as_i64().unwrap());
        let group = shell::serialize(
            &row,
            &access,
            v["coverIsPublic"].as_bool().unwrap(),
            &render,
            &signer,
        )
        .unwrap();
        assert_eq!(
            ok_body(group, "req_vector"),
            v["body"].as_str().unwrap(),
            "{name}"
        );
    }
}

/// EVERY access row a viewer can have (each membership status and role, a
/// suspension, an inherited admin, platform staff, the anonymous viewer, over
/// every privacy level, audience, depth and setting): the `can` block, the
/// membership on the wire and each rule they are made of are the original's.
#[test]
fn every_capability_is_the_originals() {
    let lines = original(&["--capabilities"]);
    let mut compared = 0;
    for line in String::from_utf8(lines).unwrap().lines() {
        let v: Value = serde_json::from_str(line).unwrap();
        let access = access_of(&v["access"], v["viewerId"].as_i64());
        assert_eq!(
            serde_json::to_value(access.capabilities()).unwrap(),
            v["can"],
            "{line}"
        );
        let membership = access.current_membership().map(|m| {
            let mut wire = json!({ "status": m.status, "role": m.role });
            if m.is_inherited {
                wire["isInherited"] = json!(true);
            }
            wire
        });
        assert_eq!(membership.unwrap_or(Value::Null), v["membership"], "{line}");
        let rules = json!({
            "effectiveRole": access.effective_role(),
            "canAdminister": access.can_administer(),
            "canModerate": access.can_moderate(),
            "canParticipate": access.can_participate(),
            "canUploadDocument": access.can_upload_document(),
            "canInvite": access.can_invite(),
            "isSuspended": access.is_suspended(),
            "contentRuleAllows": access.content_rule_allows(),
            "audienceAdmits": access.audience_admits(),
        });
        assert_eq!(rules, v["rules"], "{line}");
        compared += 1;
    }
    assert!(
        compared > 10_000,
        "only {compared} access rows were compared"
    );
}

// ------------------------------------------------------------- the database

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

/// A private clone of the snapshot, dropped when the test ends (as in
/// `slice0.rs`).
struct World {
    name: String,
    state: AppState,
    admin: PgPool,
}

impl World {
    async fn new(test: &str) -> Self {
        let name = format!("theta_rust_shell_{}_{test}", std::process::id());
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
        let keys = std::sync::Arc::new(KeyRing::dev(DEV_KEY));
        Self {
            name,
            state: AppState {
                pool,
                keys,
                settings: Settings::default(),
                platform: std::sync::Arc::new(theta_server::platform::Settings::from_lookup(
                    |_| None,
                    None,
                )),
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

    async fn user(&self, persona: &str) -> i64 {
        sqlx::query_scalar("select id from users where email = $1")
            .bind(format!("{persona}@theta.test"))
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    async fn admin_sql(&self, sql: &str) {
        sqlx::raw_sql(sql).execute(&self.admin).await.unwrap();
    }

    /// The shell as `who` ("anonymous" or a persona), by `group_ref`.
    async fn shell(&self, who: &str, group_ref: &str) -> (StatusCode, String) {
        let response = self.answer(&headers_of(who), group_ref).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    /// The handler as the front door reaches it: through `request::answer`.
    async fn answer(&self, headers: &HeaderMap, group_ref: &str) -> Result<Response, Error> {
        let incoming = Incoming {
            method: &Method::GET,
            path: "/api/v1/groups/x",
            headers,
            peer: std::net::Ipv4Addr::LOCALHOST.into(),
        };
        request::answer(&self.state, &incoming, Freshness::MayBeCached, |caller| {
            get_group(&self.state, caller, group_ref)
        })
        .await
    }

    /// The shell's `data`, which must be there.
    async fn data(&self, who: &str, group_ref: &str) -> Value {
        let (status, body) = self.shell(who, group_ref).await;
        assert_eq!(status, StatusCode::OK, "{who} on {group_ref}: {body}");
        serde_json::from_str::<Value>(&body).unwrap()["data"].take()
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
fn headers_of(who: &str) -> HeaderMap {
    let mut map = HeaderMap::new();
    if who != "anonymous" {
        map.insert(
            "cookie",
            HeaderValue::from_str(&format!("_t={}", token(who))).unwrap(),
        );
    }
    map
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
/// Public, members-only sub-group of the public group.
const KEYS: &str = "Nøgleholdet";

/// WHO MUST NOT SEE A SHELL, and each of them gets the document a group that
/// does not exist gets.
#[tokio::test]
async fn a_shell_that_is_not_there_for_this_viewer() {
    let w = World::new("negative").await;
    let missing = async |who: &str, group_ref: &str| {
        let (status, body) = w.shell(who, group_ref).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{who} on {group_ref}");
        assert_eq!(stable(&body), NOT_FOUND, "{who} on {group_ref}");
    };

    // A members-only sub-group, outside it: its page is for the members of
    // the group and of its parent (and platform staff), whatever its privacy.
    for sub in [BOARD, KEYS] {
        let id = w.group(sub).await.to_string();
        // pernille, ida, bent and erik hold no ACTIVE row in the parent.
        for outsider in ["anonymous", "pernille", "ida", "bent", "erik"] {
            missing(outsider, &id).await;
        }
        // Inside: a member of the parent, an inherited admin, platform staff.
        for insider in ["mette", "ole", "asta", "stig"] {
            assert_eq!(
                w.shell(insider, &id).await.0,
                StatusCode::OK,
                "{insider} on {sub}"
            );
        }
    }
    for slug in ["bestyrelsen", "noegleholdet"] {
        missing("anonymous", slug).await;
        missing("pernille", slug).await;
    }

    // A secret group's slug does not resolve from outside: not for a
    // stranger, not for platform staff, not for somebody who applied, was
    // invited, banned or expelled.
    for outsider in [
        "anonymous",
        "ole",
        "stig",
        "pernille",
        "ida",
        "bent",
        "erik",
    ] {
        missing(outsider, "sommerfesten").await;
        missing(outsider, "SOMMERFESTEN").await;
    }
    // Its id opens the page for anybody holding it; its slug for its members.
    let secret = w.group(SECRET).await.to_string();
    for who in ["anonymous", "ole", "stig"] {
        assert_eq!(w.shell(who, &secret).await.0, StatusCode::OK, "{who}");
    }
    for member in ["mette", "karin", "mads", "susanne"] {
        assert_eq!(
            w.shell(member, "sommerfesten").await.0,
            StatusCode::OK,
            "{member}"
        );
    }

    // A deleted group is gone, for its own admin too, by id and by slug.
    let deleted = w.group("Nedlagt forening").await.to_string();
    for who in ["anonymous", "anne", "karin", "stig"] {
        missing(who, &deleted).await;
        missing(who, "nedlagt-forening").await;
    }

    // A ref that is no address at all.
    for bad in ["0", "", "   ", "9007199254740992", "ingen-saadan-gruppe"] {
        missing("mette", bad).await;
    }
    missing("mette", &"a".repeat(201)).await;
    w.drop().await;
}

/// What a stranger to a private group is told: the real member count (the
/// membership rows themselves are hidden from them), the description, and
/// none of what is inside.
#[tokio::test]
async fn a_stranger_sees_the_shell_and_not_what_is_inside() {
    let w = World::new("stranger").await;
    let id = w.group(PRIVATE).await;
    let members: i64 = sqlx::query_scalar(
        "select count(*) from memberships where group_id = $1 and status = 'active'",
    )
    .bind(id)
    .fetch_one(&w.admin)
    .await
    .unwrap();
    let documents: i64 = sqlx::query_scalar("select count(*) from documents where group_id = $1")
        .bind(id)
        .fetch_one(&w.admin)
        .await
        .unwrap();
    assert!(members > 1 && documents > 0, "the snapshot has both");

    // The rows are hidden from a stranger by the database itself.
    let mut tx = ViewerTx::begin(&w.state.pool, Some(w.user("ole").await))
        .await
        .unwrap();
    let visible: i64 = sqlx::query_scalar("select count(*) from memberships where group_id = $1")
        .bind(id)
        .fetch_one(tx.conn())
        .await
        .unwrap();
    assert_eq!(visible, 0);
    tx.commit().await.unwrap();

    for stranger in ["anonymous", "ole", "stig"] {
        let data = w.data(stranger, &id.to_string()).await;
        assert_eq!(data["memberCount"], json!(members), "{stranger}");
        // The document and emoji rows are counted as the viewer. The
        // documents policy has a platform-staff arm (WHO is in a group and
        // what it holds is not the secret its posts are); the emoji policy
        // has none.
        let counted = if stranger == "stig" { documents } else { 0 };
        assert_eq!(data["documentCount"], json!(counted), "{stranger}");
        assert_eq!(data["customEmojiCount"], json!(0), "{stranger}");
        assert_eq!(data["welcomeGreeting"], Value::Null, "{stranger}");
        assert!(data["description"].is_string(), "{stranger}");
        assert_eq!(data["pendingCounts"], Value::Null, "{stranger}");
        assert_eq!(data["viewerMembership"], Value::Null, "{stranger}");
        assert_eq!(data["can"]["readContent"], json!(false), "{stranger}");
        assert_eq!(data["can"]["moderate"], json!(false), "{stranger}");
        assert_eq!(
            data["can"]["join"],
            json!(stranger != "anonymous"),
            "{stranger}"
        );
        // Platform staff may move a group they can open, and nothing else.
        assert_eq!(data["can"]["move"], json!(stranger == "stig"), "{stranger}");
    }
    let inside = w.data("mette", &id.to_string()).await;
    assert_eq!(inside["memberCount"], json!(members));
    assert_eq!(inside["documentCount"], json!(documents));
    assert!(inside["welcomeGreeting"].is_string());

    // A secret group the viewer cannot know exists gives no count away
    // either: its page opens by id, and the count there is the real one.
    let secret = w.group(SECRET).await;
    let data = w.data("ole", &secret.to_string()).await;
    assert!(data["memberCount"].as_i64().unwrap() > 0);
    w.drop().await;
}

/// The standing of each persona in the private group, as the document says
/// it. The exhaustive proof of the rules is `every_capability_is_the_originals`;
/// this is that the ROW each of them is loaded with is theirs.
#[tokio::test]
async fn each_standing_is_loaded_for_its_own_viewer() {
    let w = World::new("standing").await;
    let id = w.group(PRIVATE).await.to_string();
    // (persona, viewerMembership.status, role, then the capabilities that are true)
    type Standing = (
        &'static str,
        Option<(&'static str, &'static str)>,
        &'static [&'static str],
    );
    let expected: [Standing; 12] = [
        ("anonymous", None, &[]),
        ("ole", None, &["join"]),
        ("stig", None, &["join", "move"]),
        ("pernille", Some(("pending", "member")), &["withdraw"]),
        ("ida", Some(("invited", "member")), &["join"]),
        ("erik", Some(("expelled", "member")), &["join"]),
        ("bent", Some(("banned", "member")), &[]),
        (
            "susanne",
            Some(("active", "member")),
            &["readContent", "leave"],
        ),
        (
            "mette",
            Some(("active", "member")),
            &["readContent", "createPost", "comment", "react", "leave"],
        ),
        (
            "mads",
            Some(("active", "moderator")),
            &[
                "readContent",
                "createPost",
                "comment",
                "react",
                "leave",
                "uploadDocument",
                "moderate",
            ],
        ),
        (
            "karin",
            Some(("active", "admin")),
            &[
                "readContent",
                "createPost",
                "comment",
                "react",
                "leave",
                "uploadDocument",
                "invite",
                "moderate",
                "administer",
                "createSubGroup",
                "move",
            ],
        ),
        // The account is suspended: no session, so the anonymous viewer.
        ("kasper", None, &[]),
    ];
    for (who, membership, can) in expected {
        let data = w.data(who, &id).await;
        match membership {
            None => assert_eq!(data["viewerMembership"], Value::Null, "{who}"),
            Some((status, role)) => {
                assert_eq!(data["viewerMembership"]["status"], json!(status), "{who}");
                assert_eq!(data["viewerMembership"]["role"], json!(role), "{who}");
            }
        }
        for (capability, allowed) in data["can"].as_object().unwrap() {
            assert_eq!(
                allowed.as_bool().unwrap(),
                can.contains(&capability.as_str()),
                "{who}: can.{capability}"
            );
        }
        assert_eq!(data["can"].as_object().unwrap().len(), 13);
    }
    let data = w.data("dorte", &id).await;
    assert_eq!(data["viewerMembership"], Value::Null, "a deleted account");
    assert_eq!(data["can"]["join"], json!(false));
    // An account that was never activated still has its session, and its row.
    let data = w.data("ulla", &id).await;
    assert_eq!(data["viewerMembership"]["status"], json!("active"));
    let suspended = w.data("susanne", &id).await;
    assert_eq!(
        suspended["viewerMembership"]["suspendedUntil"],
        json!("2099-01-01T00:00:00.000Z")
    );

    // An inherited admin over a sub-group they hold no row in: administers,
    // moderates and reads it; does not post in it; may still join it.
    let board = w.group(BOARD).await.to_string();
    let data = w.data("asta", &board).await;
    assert_eq!(
        data["viewerMembership"],
        json!({"status": "active", "role": "admin", "isInherited": true, "isFavourite": false,
               "showWelcome": false, "suspendedUntil": null, "suspensionReason": null})
    );
    for (capability, allowed) in [
        ("readContent", true),
        ("administer", true),
        ("moderate", true),
        ("createPost", false),
        ("leave", false),
        ("join", true),
    ] {
        assert_eq!(
            data["can"][capability],
            json!(allowed),
            "asta: can.{capability}"
        );
    }
    w.drop().await;
}

/// The access row is the one way from a `{ref}` to a group, for every
/// group-scoped route: the rule it is opened under decides who gets it.
#[tokio::test]
async fn the_access_row_under_each_rule() {
    let w = World::new("open").await;
    let pool = &w.state.pool;
    let private = w.group(PRIVATE).await;
    let ole = Some(w.user("ole").await);
    let mette = Some(w.user("mette").await);

    let row = groups::open(pool, ole, &private.to_string(), Rule::Exists)
        .await
        .unwrap()
        .expect("the page rule admits a stranger");
    assert_eq!((row.group_id, row.viewer, row.status), (private, ole, None));
    assert!(!row.content_rule_allows() && !row.capabilities().read_content);
    assert!(
        groups::open(pool, ole, &private.to_string(), Rule::Content)
            .await
            .unwrap()
            .is_none(),
        "the content rule does not"
    );
    let row = groups::open(pool, mette, "digitale-frivillige", Rule::Content)
        .await
        .unwrap()
        .expect("a member, by slug");
    assert_eq!(row.group_id, private);
    assert_eq!(row.name, PRIVATE);
    assert!(row.capabilities().create_post);
    assert_eq!(row.depth, 1);
    let board = groups::open(pool, mette, "bestyrelsen", Rule::Exists)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(board.depth, 2);
    assert!(board.viewer_in_parent && board.parent_id.is_some());
    w.drop().await;
}

/// AN OLD NUMBER IN THE PATH (the legacy-id shim, for a group): 4201, 4202
/// and 4203 are the public, the private and the secret group's ids from
/// before the keys became random. An old number is a guessable address, so
/// it opens a secret group for its members only.
#[tokio::test]
async fn an_old_group_number_is_translated() {
    let w = World::new("legacy").await;
    for (old, name) in [("4201", PUBLIC), ("4202", PRIVATE)] {
        let id = w.group(name).await.to_string();
        for who in ["anonymous", "ole", "mette"] {
            let by_old = w.shell(who, old).await;
            assert_eq!(by_old.0, StatusCode::OK, "{who} on {old}");
            assert_eq!(
                stable(&by_old.1),
                stable(&w.shell(who, &id).await.1),
                "{who} on {old}"
            );
        }
    }
    // The secret group: translated for the people in it, a plain 404 outside.
    let secret = w.group(SECRET).await.to_string();
    for member in ["mette", "karin", "mads"] {
        let by_old = w.shell(member, "4203").await;
        assert_eq!(
            stable(&by_old.1),
            stable(&w.shell(member, &secret).await.1),
            "{member}"
        );
    }
    for outsider in ["anonymous", "ole", "stig", "pernille", "bent"] {
        let (status, body) = w.shell(outsider, "4203").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{outsider}");
        assert_eq!(stable(&body), NOT_FOUND, "{outsider}");
    }
    // A number nothing ever had, and an old id of another kind of thing
    // (4301 is a user's).
    for unknown in ["4999", "4301", "1", "99999999999999"] {
        assert_eq!(
            w.shell("mette", unknown).await.0,
            StatusCode::NOT_FOUND,
            "{unknown}"
        );
    }
    // Every group-scoped route goes through the same door.
    let folders = async |who: &str, group_ref: &str| {
        let headers = headers_of(who);
        let incoming = Incoming {
            method: &Method::GET,
            path: "/api/v1/groups/x/documents/folders",
            headers: &headers,
            peer: std::net::Ipv4Addr::LOCALHOST.into(),
        };
        let response = request::answer(&w.state, &incoming, Freshness::MayBeCached, |caller| {
            get_folders(&w.state, caller, group_ref)
        })
        .await
        .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, stable(std::str::from_utf8(&body).unwrap()))
    };
    let public = w.group(PUBLIC).await.to_string();
    assert_eq!(folders("ole", "4201").await, folders("ole", &public).await);
    assert_eq!(folders("ole", "4201").await.0, StatusCode::OK);
    assert_eq!(folders("ole", "4202").await.0, StatusCode::NOT_FOUND);
    assert_eq!(folders("mette", "4203").await.0, StatusCode::OK);
    assert_eq!(folders("anonymous", "4203").await.0, StatusCode::NOT_FOUND);
    w.drop().await;
}

/// The `groups_select` policy: the database itself hides a deleted group and
/// a members-only sub-group from somebody outside it, predicate or not.
#[tokio::test]
async fn the_database_itself_hides_the_row() {
    let w = World::new("rls").await;
    let board = w.group(BOARD).await;
    let deleted = w.group("Nedlagt forening").await;
    let secret = w.group(SECRET).await;
    let rows = async |viewer: Option<i64>, group: i64| -> i64 {
        let mut tx = ViewerTx::begin(&w.state.pool, viewer).await.unwrap();
        let n = sqlx::query_scalar("select count(*) from groups where id = $1")
            .bind(group)
            .fetch_one(tx.conn())
            .await
            .unwrap();
        tx.commit().await.unwrap();
        n
    };
    let pernille = Some(w.user("pernille").await);
    let mette = Some(w.user("mette").await);
    let anne = Some(w.user("anne").await);
    assert_eq!(rows(None, board).await, 0);
    assert_eq!(rows(pernille, board).await, 0);
    assert_eq!(rows(mette, board).await, 1);
    assert_eq!(rows(anne, deleted).await, 0, "deleted, for its own admin");
    // A secret top-level group's row is readable: its page opens by id.
    assert_eq!(rows(None, secret).await, 1);
    w.drop().await;
}

/// UNREAD AND FOLLOWING, which the snapshot has at zero everywhere: counted
/// for a member from their last visit, for a follower from their follow, and
/// never the viewer's own posts or one they have seen.
#[tokio::test]
async fn unread_posts_and_follows() {
    let w = World::new("unread").await;
    let public = w.group(PUBLIC).await;
    let ole = w.user("ole").await;
    let stig = w.user("stig").await;
    // Everything in the group is new to a member who last looked in 2000.
    w.admin_sql(&format!(
        "update memberships set last_visited_at = '2000-01-01' where group_id = {public} and user_id = {ole}"
    ))
    .await;
    let expected = async |user: i64| -> i64 {
        sqlx::query_scalar(
            "select count(*) from posts p
              where p.group_id = $1 and p.parent_id is null and p.deleted_at is null
                and p.hidden_at is null and p.container_type = 'group'
                and p.published_at is not null
                and (p.author_id is null or p.author_id <> $2)
                and not exists (select 1 from post_reads r where r.user_id = $2 and r.post_id = p.id)",
        )
        .bind(public)
        .bind(user)
        .fetch_one(&w.admin)
        .await
        .unwrap()
    };
    let others = expected(ole).await;
    assert!(
        others > 0,
        "the snapshot has posts by others in the public group"
    );
    let data = w.data("ole", &public.to_string()).await;
    assert_eq!(data["unreadCount"], json!(others));
    assert_eq!(data["isFollowing"], json!(false));

    // A post he has seen no longer counts.
    w.admin_sql(&format!(
        "insert into post_reads (user_id, post_id, last_seen_at)
         select {ole}, p.id, now() from posts p
          where p.group_id = {public} and p.parent_id is null and p.deleted_at is null
            and p.author_id <> {ole}
          order by p.id limit 1"
    ))
    .await;
    assert_eq!(expected(ole).await, others - 1);
    let data = w.data("ole", &public.to_string()).await;
    assert_eq!(data["unreadCount"], json!(others - 1));

    // A stranger counts nothing; once they follow, they count from the follow.
    let data = w.data("stig", &public.to_string()).await;
    assert_eq!(
        (&data["unreadCount"], &data["isFollowing"]),
        (&json!(0), &json!(false))
    );
    w.admin_sql(&format!(
        "insert into group_follows (user_id, group_id, created_at) values ({stig}, {public}, '2000-01-01')"
    ))
    .await;
    let data = w.data("stig", &public.to_string()).await;
    assert_eq!(data["isFollowing"], json!(true));
    assert_eq!(data["unreadCount"], json!(expected(stig).await));
    assert_eq!(data["viewerMembership"], Value::Null);
    // The anonymous viewer follows nothing.
    let data = w.data("anonymous", &public.to_string()).await;
    assert_eq!(
        (&data["unreadCount"], &data["isFollowing"]),
        (&json!(0), &json!(false))
    );
    w.drop().await;
}

/// THE COVER'S TIER is asked of the upload, not guessed from the group: an
/// upload only a members-only sub-group shows is signed; the same upload
/// shown by a public group too is not.
#[tokio::test]
async fn a_cover_is_signed_when_nothing_public_shows_it() {
    let w = World::new("cover").await;
    let public = w.group(PUBLIC).await;
    let board = w.group(BOARD).await;
    let cover: i64 = sqlx::query_scalar("select cover_image_id from groups where id = $1")
        .bind(public)
        .fetch_one(&w.admin)
        .await
        .unwrap();
    let plain = format!("/api/v1/media/{cover}/cover");

    // Both groups show it: public tier, also on the private sub-group's page.
    w.admin_sql(&format!(
        "update groups set cover_image_id = {cover} where id = {board}"
    ))
    .await;
    let data = w.data("mette", &board.to_string()).await;
    assert_eq!(data["coverImageUrl"], json!(plain));

    // Only the members-only sub-group shows it: protected, on all five URLs.
    w.admin_sql(&format!(
        "update groups set cover_image_id = null where id = {public}"
    ))
    .await;
    let before = chrono::Utc::now().timestamp_millis();
    let data = w.data("mette", &board.to_string()).await;
    let after = chrono::Utc::now().timestamp_millis();
    let signer = |now| Signer::at(&w.state.keys, 3600, now);
    for (field, variant) in [
        ("coverImageUrl", "cover"),
        ("coverThumbUrl", "s96"),
        ("coverThumbUrl2x", "s240"),
        ("coverSquareUrl", "sq96"),
        ("coverSquareUrl2x", "sq192"),
    ] {
        let url = data[field].as_str().unwrap().to_owned();
        assert!(
            url.starts_with(&format!("/api/v1/media/{cover}/{variant}?exp=")),
            "{url}"
        );
        // Signed at an instant between the two clock readings.
        let candidates = [
            signer(before).variant_url(cover, variant, false),
            signer(after).variant_url(cover, variant, false),
        ];
        assert!(candidates.contains(&url), "{field}: {url}");
    }
    assert_eq!(
        w.data("mette", &public.to_string()).await["coverImageUrl"],
        Value::Null
    );
    w.drop().await;
}

/// SIDEBAR CARDS AND MENTIONS, read as the viewer: a list card names only
/// the groups this viewer may find, and a mention resolves to a live account.
#[tokio::test]
async fn cards_and_mentions_are_read_as_the_viewer() {
    let w = World::new("cards").await;
    let public = w.group(PUBLIC).await;
    let secret = w.group(SECRET).await;
    let private = w.group(PRIVATE).await;
    let anne = w.user("anne").await;
    let dorte = w.user("dorte").await; // a deleted account
    let cards = json!([
        { "title": "Kontakt", "body": format!("Skriv til @[{anne}] eller @[{dorte}].") },
        { "kind": "subgroups", "title": "Hold" },
        { "kind": "groups", "title": "Venner", "groupIds": [secret, private] },
    ]);
    sqlx::query("update groups set sidebar_cards = $1, description = $2 where id = $3")
        .bind(sqlx::types::Json(&cards))
        .bind(format!("Formand: @[{anne}]"))
        .bind(public)
        .execute(&w.admin)
        .await
        .unwrap();
    let names = |card: &Value| -> Vec<String> {
        card["groups"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["name"].as_str().unwrap().to_owned())
            .collect()
    };

    // Anonymously: the open sub-group only, and the private group (listed).
    let data = w.data("anonymous", &public.to_string()).await;
    let shown = data["sidebarCards"].as_array().unwrap();
    assert_eq!(shown.len(), 3);
    assert!(
        data["descriptionHtml"]
            .as_str()
            .unwrap()
            .contains("@Anne Larsen"),
        "{}",
        data["descriptionHtml"]
    );
    let contact = shown[0]["bodyHtml"].as_str().unwrap();
    assert!(
        contact.contains(&format!("data-user-id=\"{anne}\"")),
        "{contact}"
    );
    assert!(
        contact.contains(&format!("@[{dorte}]")),
        "a deleted account stays literal: {contact}"
    );
    assert_eq!(names(&shown[1]), ["Kompostholdet"]);
    assert_eq!(names(&shown[2]), [PRIVATE]);
    assert_eq!(shown[2].get("groupIds"), None);

    // A member of everything: every sub-group, and the secret group too, in
    // the order the card picked them.
    let data = w.data("mette", &public.to_string()).await;
    let shown = data["sidebarCards"].as_array().unwrap();
    assert_eq!(names(&shown[1]), [BOARD, "Kompostholdet", KEYS]);
    assert_eq!(names(&shown[2]), [SECRET, PRIVATE]);
    assert_eq!(
        shown[2]["groupIds"],
        json!([secret, private]),
        "an admin edits the picks"
    );
    assert!(
        shown[2]["bodyHtml"]
            .as_str()
            .unwrap()
            .contains(&format!("<a href=\"/grupper/{secret}\">")),
    );
    w.drop().await;
}

/// What the port does not answer goes to the original: the handler says so
/// with an error, and the front door passes the request on.
#[tokio::test]
async fn what_is_left_to_the_original() {
    let mut w = World::new("unported").await;
    let public = w.group(PUBLIC).await.to_string();
    w.state.settings.interop = true;
    let answer = w.answer(&HeaderMap::new(), &public).await;
    assert!(
        matches!(answer, Err(Error::Unported(_))),
        "THETA_INTEROP on"
    );
    w.state.settings.interop = false;
    assert!(w.answer(&HeaderMap::new(), &public).await.is_ok());

    // A `jsonb` value written already serialized (a JSON string holding the
    // array) is read as the array, as the original's Drizzle reads it.
    w.admin_sql(&format!(
        r#"update groups set application_questions = to_jsonb('["Hvorfor?"]'::text),
                             hidden_tabs = to_jsonb('["medier"]'::text) where id = {public}"#
    ))
    .await;
    let data = w.data("anonymous", &public).await;
    assert_eq!(data["applicationQuestions"], json!(["Hvorfor?"]));
    assert_eq!(data["hiddenTabs"], json!(["medier"]));
    let row = groups::open(&w.state.pool, None, &public, Rule::Exists)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.application_questions.0, ["Hvorfor?"]);

    // A card of a kind the original's schema cannot serialize.
    w.admin_sql(&format!(
        r#"update groups set sidebar_cards = '[{{"kind":"poll","title":"x"}}]' where id = {public}"#
    ))
    .await;
    let answer = w.answer(&HeaderMap::new(), &public).await;
    assert!(matches!(answer, Err(Error::Unported(_))));
    w.drop().await;
}
