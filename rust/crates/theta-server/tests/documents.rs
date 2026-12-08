//! A group's documents through Rust (#8): `GET /groups/{ref}/documents` (the
//! paged list and its folder filter) and `GET /documents/{id}` (one document
//! at its permanent address), with the signed media URL on each row.
//!
//! Beside the replay (which answers both routes for every persona, byte for
//! byte, with the signature normalised), this file proves:
//!
//!   · WHO MUST NOT SEE a document, by list and by id: a stranger, the
//!     anonymous viewer and platform staff outside the group get the same 404
//!     a group or a document that does not exist gets;
//!   · that nothing resolves under the wrong group: another group's folder is
//!     an empty page, and a cursor minted for one group is refused by another;
//!   · `can.delete` for the uploader, a moderator and a plain member, which
//!     the snapshot cannot show (its documents have no uploader);
//!   · that a URL Rust signs is one the ORIGINAL's media route serves, in the
//!     same expiry bucket, and that a tampered one is refused
//!     (`rust/scripts/media/original-media-route.mts` runs the original).
//!
//! NEEDS the replay template (`rust/scripts/replay/setup-template.sh`) and
//! `node` with `backend/node_modules`, like `group_shell.rs`. The people are in
//! `rust/scripts/replay/personas.mts`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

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
use theta_server::documents::{ListQuery, get_document, get_documents};
use theta_server::request::{self, Incoming};
use theta_server::session::Freshness;
use theta_server::shared_state::SharedState;
use theta_server::{AppState, Error};

const DEV_KEY: &[u8; 32] = b"dev-insecure-master-key-00000000";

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
fn app_url(database: &str) -> String {
    url(
        &env("REPLAY_APP_USER", "theta_app"),
        &env("REPLAY_APP_PASSWORD", "theta_app"),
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
        let name = format!("theta_rust_docs_{}_{test}", std::process::id());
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
                Err(e) if attempt < 80 && e.to_string().contains("being accessed") => {
                    attempt += 1;
                    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                }
                Err(e) => panic!(
                    "cannot clone {template} (run rust/scripts/replay/setup-template.sh): {e}"
                ),
            }
        }
        let pool = PgPoolOptions::new()
            .max_connections(4)
            .connect(&app_url(&name))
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
                keys: std::sync::Arc::new(KeyRing::dev(DEV_KEY)),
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

    async fn user(&self, persona: &str) -> i64 {
        sqlx::query_scalar("select id from users where email = $1")
            .bind(format!("{persona}@theta.test"))
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    /// The first document of a group (by id), as the recording picks it.
    async fn document_in(&self, group: &str) -> i64 {
        sqlx::query_scalar(
            "select d.id from documents d join groups g on g.id = d.group_id
              where g.name = $1 order by d.id limit 1",
        )
        .bind(group)
        .fetch_one(&self.admin)
        .await
        .unwrap()
    }

    async fn admin_sql(&self, sql: &str) {
        sqlx::raw_sql(sql).execute(&self.admin).await.unwrap();
    }

    async fn ask<F, Fut>(&self, who: &str, handler: F) -> Result<Response, Error>
    where
        F: FnOnce(request::Caller) -> Fut,
        Fut: Future<Output = Result<Response, Error>>,
    {
        let headers = headers_of(who);
        let incoming = Incoming {
            method: &Method::GET,
            path: "/api/v1/documents",
            headers: &headers,
            peer: std::net::Ipv4Addr::LOCALHOST.into(),
        };
        request::answer(&self.state, &incoming, Freshness::MayBeCached, handler).await
    }

    /// The list as `who`, by `group_ref`, with a query.
    async fn list(&self, who: &str, group_ref: &str, query: Q<'_>) -> (StatusCode, String) {
        let response = self
            .ask(who, |caller| {
                get_documents(&self.state, caller, group_ref, query.as_list())
            })
            .await
            .unwrap();
        seen(response).await
    }

    /// One document as `who`, by its id.
    async fn one(&self, who: &str, id: &str) -> (StatusCode, String) {
        let response = self
            .ask(who, |caller| get_document(&self.state, caller, id))
            .await
            .unwrap();
        seen(response).await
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

/// The query parameters of the list, as the request wrote them.
#[derive(Clone, Copy, Default)]
struct Q<'a> {
    q: Option<&'a str>,
    folder_id: Option<&'a str>,
    limit: Option<&'a str>,
    cursor: Option<&'a str>,
}

impl<'a> Q<'a> {
    fn as_list(self) -> ListQuery<'a> {
        ListQuery {
            q: self.q,
            folder_id: self.folder_id,
            limit: self.limit,
            cursor: self.cursor,
        }
    }
}

async fn seen(response: Response) -> (StatusCode, String) {
    let status = response.status();
    let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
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
fn json_of(body: &str) -> Value {
    serde_json::from_str(body).unwrap()
}

const NOT_FOUND: &str = r#"{"error":{"code":"notFound","message":"Blev ikke fundet.","fields":null,"retryAfter":null},"meta":{"requestId":"…"}}"#;

const PUBLIC: &str = "Haveklubben Østerbro";
const PRIVATE: &str = "Digitale frivillige";
const SECRET: &str = "Planlægning af sommerfesten";

// ------------------------------------------------------ who must not see it

/// A document in a private or a secret group is a 404 for a stranger, for
/// the anonymous viewer and for platform staff outside the group, by list and
/// by id, and the 404 is the one a missing group or document gets.
#[tokio::test]
async fn a_private_or_secret_document_is_not_there_for_anyone_outside() {
    let w = World::new("outside").await;
    for group in [PRIVATE, SECRET] {
        let id = w.group(group).await.to_string();
        let doc = w.document_in(group).await.to_string();
        // ole is in the public group only; stig is platform staff in none;
        // pernille is pending, ida invited, bent banned, erik expelled.
        for who in [
            "anonymous",
            "ole",
            "stig",
            "pernille",
            "ida",
            "bent",
            "erik",
        ] {
            let (status, body) = w.list(who, &id, Q::default()).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{who} lists {group}");
            assert_eq!(stable(&body), NOT_FOUND, "{who} lists {group}");
            let (status, body) = w.one(who, &doc).await;
            assert_eq!(
                status,
                StatusCode::NOT_FOUND,
                "{who} reads a file of {group}"
            );
            assert_eq!(stable(&body), NOT_FOUND, "{who} reads a file of {group}");
        }
        // A member reads both.
        let (status, _) = w.list("mette", &id, Q::default()).await;
        assert_eq!(status, StatusCode::OK);
        let (status, _) = w.one("mette", &doc).await;
        assert_eq!(status, StatusCode::OK);
    }
    // Missing: the same document.
    let (status, body) = w.one("mette", "999999999999999").await;
    assert_eq!(
        (status, stable(&body)),
        (StatusCode::NOT_FOUND, NOT_FOUND.to_owned())
    );
    let (status, body) = w.list("mette", "999999999999999", Q::default()).await;
    assert_eq!(
        (status, stable(&body)),
        (StatusCode::NOT_FOUND, NOT_FOUND.to_owned())
    );
    w.drop().await;
}

/// The handler's predicate is what makes staff a 404: the RLS policy on
/// `documents` lets platform staff read every row (`app_is_staff()`), so
/// without it Stig would be handed a secret group's file.
#[tokio::test]
async fn staff_pass_the_policy_and_still_get_the_404() {
    let w = World::new("staff").await;
    let doc = w.document_in(SECRET).await;
    let stig = w.user("stig").await;
    let mut tx = db::ViewerTx::begin(&w.state.pool, Some(stig))
        .await
        .unwrap();
    let rows: i64 = sqlx::query_scalar("select count(*) from documents where id = $1")
        .bind(doc)
        .fetch_one(tx.conn())
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(rows, 1, "the policy shows staff the row");
    let (status, _) = w.one("stig", &doc.to_string()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    w.drop().await;
}

/// Nothing resolves under the wrong group: another group's folder id is an
/// empty page (not that group's files), and a cursor from one group's list is
/// a 400 under another's.
#[tokio::test]
async fn nothing_resolves_under_the_wrong_group() {
    let w = World::new("wrong_group").await;
    let public = w.group(PUBLIC).await.to_string();
    let private = w.group(PRIVATE).await.to_string();
    let private_folder: i64 = sqlx::query_scalar(
        "select f.id from document_folders f join documents d on d.folder_id = f.id
          join groups g on g.id = f.group_id where g.name = $1 limit 1",
    )
    .bind(PRIVATE)
    .fetch_one(&w.admin)
    .await
    .unwrap();
    let folder = private_folder.to_string();
    // Mette is a member of both: the private folder has a file, and asking for
    // it under the public group shows none.
    let (status, body) = w
        .list(
            "mette",
            &private,
            Q {
                folder_id: Some(&folder),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_of(&body)["data"].as_array().unwrap().len(), 1);
    let (status, body) = w
        .list(
            "mette",
            &public,
            Q {
                folder_id: Some(&folder),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(json_of(&body)["data"], json!([]));

    // A cursor minted under the public group, presented to the private one.
    let (_, body) = w
        .list(
            "mette",
            &public,
            Q {
                limit: Some("1"),
                ..Q::default()
            },
        )
        .await;
    let cursor = json_of(&body)["page"]["nextCursor"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, body) = w
        .list(
            "mette",
            &private,
            Q {
                cursor: Some(&cursor),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(json_of(&body)["error"]["code"], "cursorMismatch");
    // And under the same group with another filter.
    let (status, _) = w
        .list(
            "mette",
            &public,
            Q {
                cursor: Some(&cursor),
                q: Some("referat"),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // A bad cursor on a group the viewer may not read is still the 404.
    let (status, _) = w
        .list(
            "ole",
            &private,
            Q {
                cursor: Some(&cursor),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    w.drop().await;
}

// ------------------------------------------------------------- what is shown

/// Newest first, the id breaking the tie (every snapshot file shares one
/// `created_at`), one page at a time, and the cursor carries the filter.
#[tokio::test]
async fn the_list_pages_newest_first_and_filters() {
    let w = World::new("pages").await;
    let public = w.group(PUBLIC).await.to_string();
    let ids = |body: &str| -> Vec<i64> {
        json_of(body)["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["id"].as_i64().unwrap())
            .collect()
    };
    let (_, all) = w.list("ole", &public, Q::default()).await;
    let every = ids(&all);
    assert_eq!(every.len(), 2);
    assert!(every[0] > every[1], "same created_at: id DESC");
    assert_eq!(json_of(&all)["page"]["hasMore"], false);

    let (_, first) = w
        .list(
            "ole",
            &public,
            Q {
                limit: Some("1"),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(ids(&first), [every[0]]);
    assert_eq!(json_of(&first)["page"]["hasMore"], true);
    let cursor = json_of(&first)["page"]["nextCursor"]
        .as_str()
        .unwrap()
        .to_owned();
    let (_, second) = w
        .list(
            "ole",
            &public,
            Q {
                limit: Some("1"),
                cursor: Some(&cursor),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(ids(&second), [every[1]]);
    assert_eq!(json_of(&second)["page"]["hasMore"], false);
    // An empty `?cursor=` is no cursor.
    let (_, again) = w
        .list(
            "ole",
            &public,
            Q {
                cursor: Some(""),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(ids(&again), every);

    // `q` is a case-insensitive substring of the title.
    let (_, found) = w
        .list(
            "ole",
            &public,
            Q {
                q: Some("REFERATER-2"),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(json_of(&found)["data"].as_array().unwrap().len(), 1);
    assert_eq!(
        json_of(&found)["data"][0]["title"],
        "replay-referater-2.pdf"
    );
    let (_, none) = w
        .list(
            "ole",
            &public,
            Q {
                q: Some("budget"),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(json_of(&none)["data"], json!([]));

    // The folder filter's three states: every file, the loose ones, one folder.
    w.admin_sql(&format!(
        "update documents set folder_id = null where id = {}",
        every[1]
    ))
    .await;
    let folder: i64 = sqlx::query_scalar("select folder_id from documents where id = $1")
        .bind(every[0])
        .fetch_one(&w.admin)
        .await
        .unwrap();
    let (_, loose) = w
        .list(
            "ole",
            &public,
            Q {
                folder_id: Some(""),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(ids(&loose), [every[1]]);
    assert_eq!(json_of(&loose)["data"][0]["folder"], Value::Null);
    let named = folder.to_string();
    let (_, filed) = w
        .list(
            "ole",
            &public,
            Q {
                folder_id: Some(&named),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(ids(&filed), [every[0]]);
    assert_eq!(json_of(&filed)["data"][0]["folder"]["id"], folder);
    assert_eq!(json_of(&filed)["data"][0]["folder"]["name"], "Referater");
    // A leading zero is the same folder (`Number("0…")`).
    let zeroed = format!("0{named}");
    let (_, same) = w
        .list(
            "ole",
            &public,
            Q {
                folder_id: Some(&zeroed),
                ..Q::default()
            },
        )
        .await;
    assert_eq!(ids(&same), [every[0]]);
    w.drop().await;
}

/// What the original answers before its handler (its query schema's
/// `.trim()` and `.refine()`, which the document does not publish) is left to
/// it: the handler declines, and the front door sends the request on.
#[tokio::test]
async fn what_is_left_to_the_original() {
    let w = World::new("left").await;
    let public = w.group(PUBLIC).await.to_string();
    for query in [
        Q {
            folder_id: Some("0"),
            ..Q::default()
        },
        Q {
            folder_id: Some("99999999999999999999"),
            ..Q::default()
        },
        Q {
            folder_id: Some("9007199254740992"),
            ..Q::default()
        },
        Q {
            q: Some("   "),
            ..Q::default()
        },
    ] {
        let answer = w
            .ask("ole", |caller| {
                get_documents(&w.state, caller, &public, query.as_list())
            })
            .await;
        assert!(answer.is_err(), "{:?} {:?}", query.folder_id, query.q);
    }
    // A document id that is not one goes to the original too.
    let answer = w
        .ask("ole", |caller| get_document(&w.state, caller, "abc"))
        .await;
    assert!(answer.is_err());
    w.drop().await;
}

/// `can.delete`: the uploader, a moderator or an admin; never a plain member,
/// never the anonymous viewer, and not platform staff for being staff. The
/// snapshot's files have no uploader, so these give one.
#[tokio::test]
async fn who_may_delete_a_document() {
    let w = World::new("delete").await;
    let public = w.group(PUBLIC).await.to_string();
    let doc = w.document_in(PUBLIC).await;
    let ole = w.user("ole").await;
    w.admin_sql(&format!(
        "update documents set uploaded_by_id = {ole} where id = {doc}"
    ))
    .await;
    let row = |body: &str| -> Value {
        let v = json_of(body);
        if v["data"].is_array() {
            v["data"]
                .as_array()
                .unwrap()
                .iter()
                .find(|d| d["id"] == doc)
                .unwrap()
                .clone()
        } else {
            v["data"].clone()
        }
    };
    // ole uploaded it; gorm is a plain member; mads moderates; mette is the
    // admin; asta administers the parent only (it is top-level here, so she
    // is a plain member of nothing: she is not in it).
    for (who, may) in [
        ("ole", true),
        ("gorm", false),
        ("mads", true),
        ("mette", true),
        ("anonymous", false),
        ("susanne", false),
    ] {
        let (status, list) = w.list(who, &public, Q::default()).await;
        assert_eq!(status, StatusCode::OK, "{who}");
        assert_eq!(row(&list)["can"]["delete"], may, "{who} in the list");
        let (status, one) = w.one(who, &doc.to_string()).await;
        assert_eq!(status, StatusCode::OK, "{who}");
        assert_eq!(row(&one)["can"]["delete"], may, "{who} by id");
    }

    // The uploader as the wire shows them, with a letter avatar.
    let (_, one) = w.one("gorm", &doc.to_string()).await;
    let data = row(&one);
    assert_eq!(
        data["uploadedBy"],
        json!({
            "id": ole,
            "name": "Ole Pedersen",
            "avatar": {
                "small": "/api/v1/media/letter-avatars/O/0/48.png",
                "medium": "/api/v1/media/letter-avatars/O/0/96.png",
                "large": "/api/v1/media/letter-avatars/O/0/256.png"
            },
            "isBot": false
        })
    );
    // The permanent address carries the group, after everything else.
    let group_id = w.group(PUBLIC).await;
    assert_eq!(
        data["group"],
        json!({"id": group_id, "slug": group_id.to_string(), "name": PUBLIC})
    );
    assert!(one.contains(r#""can":{"delete":false},"group":{"#), "{one}");

    // A deleted uploader is nobody on the wire. By id the permission still
    // reads the raw column, so had the uploader asked... they cannot: their
    // account is gone. A moderator still may.
    w.admin_sql(&format!(
        "update users set deleted_at = now() where id = {ole}"
    ))
    .await;
    let (_, list) = w.list("gorm", &public, Q::default()).await;
    assert_eq!(row(&list)["uploadedBy"], Value::Null);
    let (_, one) = w.one("mads", &doc.to_string()).await;
    assert_eq!(row(&one)["uploadedBy"], Value::Null);
    assert_eq!(row(&one)["can"]["delete"], true);
    w.drop().await;
}

/// The row as the original writes it: every field, in the serializer's
/// order, for a public group's file (a plain URL).
#[tokio::test]
async fn a_public_document_row() {
    let w = World::new("row").await;
    let public = w.group(PUBLIC).await.to_string();
    let (status, body) = w.list("anonymous", &public, Q::default()).await;
    assert_eq!(status, StatusCode::OK);
    let first = &json_of(&body)["data"][0];
    // In the serializer's order (the JSON text, not the parsed map).
    let order = [
        "id",
        "title",
        "uploadId",
        "filename",
        "extension",
        "filesize",
        "url",
        "uploadedBy",
        "folder",
        "createdAt",
        "can",
    ];
    let row = &body[body.find("\"data\":[{").unwrap()..];
    let at: Vec<usize> = order
        .iter()
        .map(|key| row.find(&format!("\"{key}\":")).unwrap())
        .collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{body}");
    assert_eq!(first.as_object().unwrap().len(), order.len());
    let upload = first["uploadId"].as_i64().unwrap();
    assert_eq!(first["url"], format!("/api/v1/media/{upload}/full"));
    assert_eq!(first["extension"], Value::Null);
    assert_eq!(first["uploadedBy"], Value::Null);
    assert_eq!(first["can"], json!({"delete": false}));
    assert!(
        first["createdAt"].as_str().unwrap().ends_with('Z')
            && first["createdAt"].as_str().unwrap().len() == 24
    );
    w.drop().await;
}

// ------------------------------------------------- the original's media route

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Ask the ORIGINAL's media route for `urls` (`original-media-route.mts`).
fn original_media_route(request: &Value) -> Value {
    let mut child = Command::new("node")
        .arg("--experimental-strip-types")
        .arg(repo().join("rust/scripts/media/original-media-route.mts"))
        .current_dir(repo().join("backend"))
        .env("NODE_NO_WARNINGS", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("`node` is needed to run the original's media route");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(request.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "original-media-route.mts failed (is backend/node_modules installed?):\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// A private group's file URL, signed by Rust, is served by the original's
/// media route, and its expiry is the bucket the original would have minted
/// at that moment. The same URL with its signature or expiry touched, and
/// the bare path, are the original's 404. A public group's URL is plain.
#[tokio::test]
async fn a_url_signed_by_rust_is_served_by_the_originals_media_route() {
    let w = World::new("media").await;
    let private = w.group(PRIVATE).await.to_string();
    let public = w.group(PUBLIC).await.to_string();
    let before = now_ms();
    let (_, list) = w.list("mette", &private, Q::default()).await;
    let doc = w.document_in(PRIVATE).await;
    let (_, one) = w.one("mette", &doc.to_string()).await;
    let after = now_ms();
    let listed = json_of(&list)["data"][0]["url"]
        .as_str()
        .unwrap()
        .to_owned();
    let by_id = json_of(&one)["data"]["url"].as_str().unwrap().to_owned();
    assert!(
        listed.contains("?exp=") && listed.contains("&sig=k1."),
        "{listed}"
    );
    let (path, query) = listed.split_once('?').unwrap();
    let exp: i64 = query
        .strip_prefix("exp=")
        .unwrap()
        .split('&')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let sig = query.split_once("&sig=").unwrap().1;
    let mut forged = sig.to_owned();
    forged.replace_range(
        sig.len() - 2..,
        if sig.ends_with("AA") { "BB" } else { "AA" },
    );
    let other_variant = listed.replace("/full?", "/thumb?");

    let (_, public_list) = w.list("anonymous", &public, Q::default()).await;
    let plain = json_of(&public_list)["data"][0]["url"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(!plain.contains('?'), "{plain}");

    let files: Vec<String> =
        sqlx::query_scalar("select url from uploads where id in (select upload_id from documents)")
            .fetch_all(&w.admin)
            .await
            .unwrap();
    let uploads = tempdir();
    let answer = original_media_route(&json!({
        "databaseUrl": app_url(&w.name),
        "uploadsRoot": uploads,
        "files": files,
        "nowMs": [before, after],
        "urls": [
            listed,
            by_id,
            plain,
            path,
            format!("{path}?exp={exp}&sig={forged}"),
            format!("{path}?exp={}&sig={sig}", exp + 3600),
            other_variant,
        ],
    }));
    let _ = std::fs::remove_dir_all(&uploads);
    let statuses: Vec<i64> = answer["answers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["status"].as_i64().unwrap())
        .collect();
    assert_eq!(statuses, [200, 200, 200, 404, 404, 404, 404], "{answer}");
    assert!(answer["answers"][0]["bytes"].as_i64().unwrap() > 0);
    // The same bucket: what the original's `signatureExpiry` gives for the
    // moment Rust signed (either end of it, should a window have turned).
    let buckets: Vec<i64> = answer["expiry"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.as_i64().unwrap())
        .collect();
    assert!(
        buckets.contains(&exp),
        "exp {exp}, the original's {buckets:?}"
    );
    assert_eq!(answer["window"], 3600);
    w.drop().await;
}

fn tempdir() -> String {
    let dir = std::env::temp_dir().join(format!(
        "theta-docs-media-{}-{}",
        std::process::id(),
        now_ms()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir.to_string_lossy().into_owned()
}
