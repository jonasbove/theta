//! DM crypto against the things it must agree with: the replay snapshot
//! (sealed by the original), the original's own cipher, the database's
//! row-level security, and OpenBao's transit API.
//!
//! NEEDS, and does not skip without:
//!   - the replay template (`rust/scripts/replay/setup-template.sh`): each
//!     test clones it into a database of its own and drops it afterwards;
//!   - `node` (22 or newer) and `backend/node_modules`: the original's cipher
//!     is run as it is, by `rust/scripts/dm/original-cipher.mts`.
//!
//! Nothing here names a row id: the sealed fields are found by column, and a
//! scan of every table checks that none was missed. A widened snapshot needs
//! no change here unless it seals a column this file does not know.
//!
//! The people are the snapshot's (backend/tools/seed-local): mette and jens
//! share a conversation; mette, karin and soeren a group chat; anne and ole
//! are in neither. karin is platform staff.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::Response;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgConnection, PgPool};
use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use theta_server::db::{self, ViewerTx};
use theta_server::dm_crypto::{
    DEV_DM_LOCAL_KEK, DataKey, DmConfig, DmCrypto, DmError, FieldRef, MessageField, OpenBaoAuth,
    OpenBaoOptions, OpenError, ProviderError, is_sealed, open_field, seal_field,
};
use zeroize::Zeroizing;

// ---------------------------------------------------------------- database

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

/// A private clone of the snapshot, dropped when the test ends. The same
/// harness as `tests/slice0.rs` has; kept apart from it on purpose, so this
/// file and that one can change in parallel (each `tests/*.rs` is its own
/// crate, and a shared module would be a third file both depend on). `pool` is
/// the unprivileged app role; `admin` sees every row and is only ever used to
/// arrange a test or to check what was stored.
struct World {
    name: String,
    pool: PgPool,
    admin: PgPool,
}

impl World {
    async fn new(test: &str) -> Self {
        let name = format!("theta_rust_dm_{}_{test}", std::process::id());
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
                    tokio::time::sleep(Duration::from_millis(250)).await;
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
        Self { name, pool, admin }
    }

    async fn user(&self, persona: &str) -> i64 {
        sqlx::query_scalar("select id from users where email = $1")
            .bind(format!("{persona}@theta.test"))
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    /// The conversation exactly these people are in.
    async fn conversation(&self, personas: &[&str]) -> i64 {
        let mut ids = Vec::new();
        for persona in personas {
            ids.push(self.user(persona).await);
        }
        ids.sort_unstable();
        sqlx::query_scalar(
            "select conversation_id from conversation_participants
              group by conversation_id having array_agg(user_id order by user_id) = $1",
        )
        .bind(&ids)
        .fetch_one(&self.admin)
        .await
        .unwrap()
    }

    async fn stored_key(&self, conversation: i64) -> Option<String> {
        sqlx::query_scalar("select dek_wrapped from conversations where id = $1")
            .bind(conversation)
            .fetch_one(&self.admin)
            .await
            .unwrap()
    }

    async fn store_key(&self, conversation: i64, wrapped: Option<&str>) {
        sqlx::query("update conversations set dek_wrapped = $1 where id = $2")
            .bind(wrapped)
            .bind(conversation)
            .execute(&self.admin)
            .await
            .unwrap();
    }

    async fn viewer(&self, user: Option<i64>) -> ViewerTx {
        ViewerTx::begin(&self.pool, user).await.unwrap()
    }

    /// The app pool is not closed first: closing waits for every connection,
    /// and a test may still hold a viewer's transaction. FORCE ends them.
    async fn drop(self) {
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

/// The provider the snapshot was sealed under: local, the published dev KEK.
fn snapshot_crypto() -> DmCrypto {
    DmCrypto::new(DmConfig::Local {
        kek: Zeroizing::new(*DEV_DM_LOCAL_KEK),
    })
    .unwrap()
}

// ---------------------------------------------------------------- the original

/// Run the original's cipher (`rust/scripts/dm/original-cipher.mts`) over
/// `ops` under the dev KEK, and return its answer per op.
fn original(ops: &[Value]) -> Vec<Value> {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let request = json!({ "kek": STANDARD.encode(DEV_DM_LOCAL_KEK), "ops": ops });
    let mut node = Command::new("node")
        .arg("--experimental-strip-types")
        .arg(repo.join("rust/scripts/dm/original-cipher.mts"))
        .current_dir(repo.join("backend"))
        .env("NODE_NO_WARNINGS", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("`node` is needed to run the original's cipher");
    node.stdin
        .take()
        .unwrap()
        .write_all(request.to_string().as_bytes())
        .unwrap();
    let output = node.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "original-cipher.mts failed (is backend/node_modules installed?)"
    );
    let answers: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answers.len(), ops.len());
    answers
}

// ---------------------------------------------------------------- the snapshot

/// One sealed value found in the database, and the row it says it is.
struct Sealed {
    conversation: i64,
    field: FieldRef,
    value: String,
}

/// Every column the original seals, read by column and never by row id.
async fn sealed_fields(admin: &PgPool) -> Vec<Sealed> {
    let mut found = Vec::new();
    let mut add = |conversation: i64, field: FieldRef, value: Option<String>| {
        if let Some(value) = value.filter(|v| is_sealed(v)) {
            found.push(Sealed {
                conversation,
                field,
                value,
            });
        }
    };

    type Message = (
        i64,
        i64,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    let messages: Vec<Message> = sqlx::query_as(
        "select id, conversation_id, body_raw, body_html, action_text, body_blocks->>'enc' from messages",
    )
    .fetch_all(admin)
    .await
    .unwrap();
    for (id, c, raw, html, action, blocks) in messages {
        add(c, FieldRef::message(id, c, MessageField::BodyRaw), raw);
        add(c, FieldRef::message(id, c, MessageField::BodyHtml), html);
        add(
            c,
            FieldRef::message(id, c, MessageField::ActionText),
            action,
        );
        add(
            c,
            FieldRef::message(id, c, MessageField::BodyBlocks),
            blocks,
        );
    }

    let names: Vec<(i64, Option<String>)> = sqlx::query_as("select id, name from conversations")
        .fetch_all(admin)
        .await
        .unwrap();
    for (c, name) in names {
        add(c, FieldRef::name(c), name);
    }

    let excerpts: Vec<(i64, i64, Option<String>)> = sqlx::query_as(
        "select id, (data->>'conversation_id')::bigint, data->>'excerpt' from notifications
          where data->>'excerpt' like 'dm1.%' and data->>'conversation_id' is not null",
    )
    .fetch_all(admin)
    .await
    .unwrap();
    for (id, c, excerpt) in excerpts {
        add(c, FieldRef::excerpt(id, c), excerpt);
    }

    let responses: Vec<(i64, String, i64, Option<String>)> = sqlx::query_as(
        "select user_id, key, (body->>'c')::bigint, body->>'enc' from idempotency_keys
          where jsonb_typeof(body) = 'object' and body->>'enc' is not null and body->>'c' is not null",
    )
    .fetch_all(admin)
    .await
    .unwrap();
    for (user, key, c, enc) in responses {
        add(c, FieldRef::stored_response(user, &key, c), enc);
    }

    let alts: Vec<(i64, i64, i64, Option<String>)> = sqlx::query_as(
        "select a.message_id, a.upload_id, m.conversation_id, a.alt_text
           from message_attachments a join messages m on m.id = a.message_id",
    )
    .fetch_all(admin)
    .await
    .unwrap();
    for (message, upload, c, alt) in alts {
        add(c, FieldRef::attachment_alt(message, upload, c), alt);
    }

    type Line = (i64, i64, i64, Option<String>, Option<Value>);
    let lines: Vec<Line> = sqlx::query_as(
        "select r.id, r.conversation_id, l.n - 1, l.line->>'text', l.line->'pictures'
           from dm_reports r, jsonb_array_elements(r.messages_snapshot) with ordinality l(line, n)",
    )
    .fetch_all(admin)
    .await
    .unwrap();
    for (report, c, n, text, pictures) in lines {
        let n = usize::try_from(n).unwrap();
        add(c, FieldRef::snapshot(report, n, c), text);
        let pictures = pictures.and_then(|p| p.as_array().cloned());
        for (k, picture) in pictures.unwrap_or_default().into_iter().enumerate() {
            let words = picture.as_str().map(str::to_owned);
            add(c, FieldRef::snapshot_picture(report, n, k, c), words);
        }
    }

    let transcripts: Vec<(i64, i64, Option<String>)> = sqlx::query_as(
        "select t.id, m.conversation_id, t.transcript->>'enc'
           from group_bot_traces t join messages m on m.id = t.message_id
          where jsonb_typeof(t.transcript) = 'object'",
    )
    .fetch_all(admin)
    .await
    .unwrap();
    for (trace, c, enc) in transcripts {
        add(c, FieldRef::transcript(trace, c), enc);
    }

    let items: Vec<(i64, i32, i64, Option<String>)> = sqlx::query_as(
        "select i.import_id, i.idx, imp.conversation_id, i.body
           from messenger_import_items i join messenger_imports imp on imp.id = i.import_id
          where imp.conversation_id is not null",
    )
    .fetch_all(admin)
    .await
    .unwrap();
    for (import, idx, c, body) in items {
        add(c, FieldRef::import_item(import, idx, c), body);
    }
    found
}

/// How many sealed values there are in the whole database, wherever they
/// are: every row of every table as text, searched for the sealed shape.
async fn sealed_values_anywhere(admin: &PgPool) -> i64 {
    let tables: Vec<String> =
        sqlx::query_scalar("select tablename::text from pg_tables where schemaname = 'public'")
            .fetch_all(admin)
            .await
            .unwrap();
    let mut total = 0;
    for table in tables {
        let count: i64 = sqlx::query_scalar(&format!(
            r#"select coalesce(sum((select count(*) from regexp_matches(t::text, 'dm1\.[A-Za-z0-9_-]{{38,}}', 'g'))), 0)::bigint from public."{table}" t"#
        ))
        .fetch_one(admin)
        .await
        .unwrap();
        total += count;
    }
    total
}

/// A participant of each conversation, to read its key as.
async fn a_participant_of_each(admin: &PgPool) -> HashMap<i64, i64> {
    let rows: Vec<(i64, i64)> = sqlx::query_as(
        "select distinct on (conversation_id) conversation_id, user_id
           from conversation_participants
          order by conversation_id, (state::text = 'accepted') desc, user_id",
    )
    .fetch_all(admin)
    .await
    .unwrap();
    rows.into_iter().collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn every_sealed_field_in_the_snapshot_opens_to_what_the_original_opens_it_to() {
    let w = World::new("snapshot").await;
    let dm = snapshot_crypto();
    let fields = sealed_fields(&w.admin).await;
    assert!(
        fields.len() >= 10,
        "the snapshot has sealed messages; found {} sealed fields",
        fields.len()
    );
    assert_eq!(
        i64::try_from(fields.len()).unwrap(),
        sealed_values_anywhere(&w.admin).await,
        "a table holds sealed values this test does not read: add its column to `sealed_fields`"
    );

    // The kinds the seed makes: a message's text three ways, the excerpt of
    // its notification, and the response kept for a retry.
    for kind in [
        ":body_raw:",
        ":body_html:",
        ":body_blocks:",
        "notifications:",
        "idempotency_keys:",
    ] {
        assert!(
            fields.iter().any(|f| f.field.aad().contains(kind)),
            "the snapshot holds no sealed `{kind}` field any more"
        );
    }

    // Rust: the key as a participant of the conversation, then the field.
    let participants = a_participant_of_each(&w.admin).await;
    let mut keys: HashMap<i64, DataKey> = HashMap::new();
    for (&conversation, &user) in &participants {
        let mut tx = w.viewer(Some(user)).await;
        keys.extend(
            dm.conversation_keys(&mut tx, &[conversation])
                .await
                .unwrap(),
        );
    }
    let mut ops = Vec::new();
    let mut opened = Vec::new();
    for sealed in &fields {
        let key = keys
            .get(&sealed.conversation)
            .unwrap_or_else(|| panic!("no key for the conversation of {}", sealed.field.aad()));
        let text = open_field(key, &sealed.field, &sealed.value)
            .unwrap_or_else(|e| panic!("{} does not open: {e}", sealed.field.aad()));
        assert!(!text.starts_with("dm1."), "{}", sealed.field.aad());
        opened.push(text);
        ops.push(json!({
            "op": "open",
            "wrapped": w.stored_key(sealed.conversation).await.unwrap(),
            "aad": sealed.field.aad(),
            "value": sealed.value,
        }));
    }

    // The original: the same stored values, its own unwrap and its own open.
    for ((answer, text), sealed) in original(&ops).iter().zip(&opened).zip(&fields) {
        assert!(
            answer["text"].as_str() == Some(text),
            "{}: Rust and the original open it differently ({})",
            sealed.field.aad(),
            answer["error"].as_str().unwrap_or("different text")
        );
    }
    // Words, not noise: every message body in the snapshot says something.
    assert!(opened.iter().any(|t| t.chars().any(char::is_alphabetic)));
    w.drop().await;
}

/// Every kind of sealed field, as Rust names the row and as the original's
/// own builders in sealed.ts are asked for it.
fn every_kind_of_field() -> Vec<(FieldRef, Value)> {
    vec![
        (
            FieldRef::message(4711, 12, MessageField::BodyRaw),
            json!({ "kind": "message", "id": 4711, "conversationId": 12, "field": "body_raw" }),
        ),
        (
            FieldRef::message(4711, 12, MessageField::BodyHtml),
            json!({ "kind": "message", "id": 4711, "conversationId": 12, "field": "body_html" }),
        ),
        (
            FieldRef::message(4711, 12, MessageField::BodyBlocks),
            json!({ "kind": "message", "id": 4711, "conversationId": 12, "field": "body_blocks" }),
        ),
        (
            FieldRef::message(4711, 12, MessageField::ActionText),
            json!({ "kind": "message", "id": 4711, "conversationId": 12, "field": "action_text" }),
        ),
        (
            FieldRef::name(12),
            json!({ "kind": "name", "conversationId": 12 }),
        ),
        (
            FieldRef::excerpt(9, 12),
            json!({ "kind": "excerpt", "id": 9, "conversationId": 12 }),
        ),
        (
            FieldRef::snapshot(5, 2, 12),
            json!({ "kind": "snapshot", "id": 5, "n": 2, "conversationId": 12 }),
        ),
        (
            FieldRef::snapshot_picture(5, 2, 1, 12),
            json!({ "kind": "snapshotPicture", "id": 5, "n": 2, "k": 1, "conversationId": 12 }),
        ),
        (
            FieldRef::transcript(7, 12),
            json!({ "kind": "transcript", "id": 7, "conversationId": 12 }),
        ),
        (
            FieldRef::attachment_alt(4711, 33, 12),
            json!({ "kind": "attachmentAlt", "messageId": 4711, "uploadId": 33, "conversationId": 12 }),
        ),
        (
            FieldRef::import_item(3, 14, 12),
            json!({ "kind": "importItem", "importId": 3, "idx": 14, "conversationId": 12 }),
        ),
        (
            FieldRef::stored_response(42, "nøgle 1/2 (a)*'~!", 12),
            json!({ "kind": "storedResponse", "userId": 42, "key": "nøgle 1/2 (a)*'~!", "conversationId": 12 }),
        ),
    ]
}

#[tokio::test(flavor = "multi_thread")]
async fn the_original_opens_what_rust_seals_and_rust_what_the_original_seals() {
    let dm = snapshot_crypto();
    let long = "x".repeat(10_000);
    let texts = ["", "Hej Bo", "Blåbærgrød 🫐 — ÆØÅ", long.as_str()];
    let kinds = every_kind_of_field();

    // Rust mints and wraps a key and seals; the original unwraps and opens.
    let (key, wrapped) = dm.new_conversation_key().await.unwrap();
    let cases: Vec<(&FieldRef, &str)> = kinds
        .iter()
        .flat_map(|(field, _)| texts.iter().map(move |text| (field, *text)))
        .collect();
    let ops: Vec<Value> = cases
        .iter()
        .map(|(field, text)| {
            json!({ "op": "open", "wrapped": wrapped, "aad": field.aad(),
                    "value": seal_field(&key, field, text) })
        })
        .collect();
    for (answer, (field, text)) in original(&ops).iter().zip(&cases) {
        assert_eq!(answer["text"].as_str(), Some(*text), "{}", field.aad());
    }

    // The original mints, wraps and seals, naming the row with ITS OWN
    // builders; Rust unwraps and opens as the row its `FieldRef` names. A
    // field of a kind the snapshot does not hold is compared here.
    let ops: Vec<Value> = kinds
        .iter()
        .flat_map(|(_, their_ref)| {
            texts
                .iter()
                .map(move |text| json!({ "op": "seal", "ref": their_ref, "text": text }))
        })
        .collect();
    dm.forget_keys();
    for (answer, (field, text)) in original(&ops).iter().zip(&cases) {
        let wrapped = answer["wrapped"].as_str().unwrap().to_owned();
        let keys = dm
            .unwrap_keys(std::slice::from_ref(&wrapped))
            .await
            .unwrap();
        let opened = open_field(&keys[&wrapped], field, answer["value"].as_str().unwrap())
            .unwrap_or_else(|e| panic!("{}: {e}", field.aad()));
        // `sealStoredResponseWith` seals the JSON of what it is given.
        let expected = if field.aad().starts_with("idempotency_keys:") {
            serde_json::to_string(text).unwrap()
        } else {
            (*text).to_owned()
        };
        assert_eq!(opened, expected, "{}", field.aad());
    }

    // And the original refuses a Rust-sealed value moved to another row.
    let moved = json!({ "op": "open", "wrapped": wrapped, "aad": kinds[4].0.aad(),
                        "value": seal_field(&key, &kinds[0].0, "hemmelig") });
    assert!(original(&[moved])[0]["error"].is_string());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stored_field_moved_to_another_row_or_conversation_does_not_open() {
    let w = World::new("moved").await;
    let dm = snapshot_crypto();
    let (mette, jens) = (w.user("mette").await, w.user("jens").await);
    let pair = w.conversation(&["mette", "jens"]).await;
    let group = w.conversation(&["mette", "karin", "soeren"]).await;
    let (id, stored): (i64, String) = sqlx::query_as(
        "select id, body_raw from messages where conversation_id = $1 and body_raw like 'dm1.%' limit 1",
    )
    .bind(pair)
    .fetch_one(&w.admin)
    .await
    .unwrap();
    let mut tx = w.viewer(Some(mette)).await;
    let keys = dm.conversation_keys(&mut tx, &[pair, group]).await.unwrap();
    assert_eq!(keys.len(), 2, "mette is in both");

    let here = FieldRef::message(id, pair, MessageField::BodyRaw);
    assert!(open_field(&keys[&pair], &here, &stored).is_ok());
    for (key, field, why) in [
        (
            &keys[&pair],
            FieldRef::message(id + 1, pair, MessageField::BodyRaw),
            "another row",
        ),
        (
            &keys[&pair],
            FieldRef::message(id, pair, MessageField::BodyHtml),
            "another field",
        ),
        (
            &keys[&pair],
            FieldRef::message(id, group, MessageField::BodyRaw),
            "another conversation",
        ),
        (
            &keys[&group],
            FieldRef::message(id, group, MessageField::BodyRaw),
            "another conversation and its key",
        ),
        (&keys[&group], here.clone(), "another conversation's key"),
        (&keys[&pair], FieldRef::name(pair), "another table"),
    ] {
        assert_eq!(
            open_field(key, &field, &stored),
            Err(OpenError::Auth),
            "{why}"
        );
    }
    // What is not sealed is refused, never handed back as text.
    assert_eq!(
        open_field(&keys[&pair], &here, "hej"),
        Err(OpenError::Format)
    );

    // The other participant gets the same key; it opens the same words.
    let mut tx = w.viewer(Some(jens)).await;
    let theirs = dm.conversation_keys(&mut tx, &[pair]).await.unwrap();
    assert_eq!(
        open_field(&theirs[&pair], &here, &stored),
        open_field(&keys[&pair], &here, &stored)
    );
    w.drop().await;
}

// ---------------------------------------------------------------- who gets a key

#[tokio::test(flavor = "multi_thread")]
async fn the_database_itself_refuses_a_conversations_key_to_whoever_is_not_in_it() {
    let w = World::new("rls").await;
    let dm = snapshot_crypto();
    let pair = w.conversation(&["mette", "jens"]).await;
    let group = w.conversation(&["mette", "karin", "soeren"]).await;
    let all = [pair, group];

    // No predicate of our own: only row-level security stands between the
    // viewer and every wrapped key in the table.
    async fn visible(tx: &mut ViewerTx) -> Vec<i64> {
        sqlx::query_scalar("select id from conversations where dek_wrapped is not null order by id")
            .fetch_all(tx.conn())
            .await
            .unwrap()
    }
    let mut sorted = all.to_vec();
    sorted.sort_unstable();

    let mut tx = w.viewer(Some(w.user("mette").await)).await;
    assert_eq!(visible(&mut tx).await, sorted);
    assert_eq!(dm.conversation_keys(&mut tx, &all).await.unwrap().len(), 2);

    let mut tx = w.viewer(Some(w.user("jens").await)).await;
    assert_eq!(visible(&mut tx).await, vec![pair]);
    let keys = dm.conversation_keys(&mut tx, &all).await.unwrap();
    assert!(keys.contains_key(&pair) && !keys.contains_key(&group));

    // anne and ole are in no conversation. karin is platform staff and in the
    // group chat only: being staff opens no conversation she is not in.
    for outsider in ["anne", "ole"] {
        let mut tx = w.viewer(Some(w.user(outsider).await)).await;
        assert!(visible(&mut tx).await.is_empty(), "{outsider}");
        assert!(
            dm.conversation_keys(&mut tx, &all)
                .await
                .unwrap()
                .is_empty()
        );
    }
    let mut tx = w.viewer(Some(w.user("karin").await)).await;
    assert_eq!(visible(&mut tx).await, vec![group]);
    assert!(
        !dm.conversation_keys(&mut tx, &all)
            .await
            .unwrap()
            .contains_key(&pair)
    );

    let mut tx = w.viewer(None).await;
    assert!(visible(&mut tx).await.is_empty(), "anonymous");
    assert!(
        dm.conversation_keys(&mut tx, &all)
            .await
            .unwrap()
            .is_empty()
    );

    // The keys were unwrapped for mette and are cached now. The cache is
    // behind the database read, so it hands an outsider nothing either.
    assert!(dm.metrics().cache_hits() > 0);
    w.drop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_outsider_can_neither_read_nor_set_the_key_of_a_conversation_without_one() {
    let w = World::new("rls_write").await;
    let dm = snapshot_crypto();
    let pair = w.conversation(&["mette", "jens"]).await;
    w.store_key(pair, None).await;

    for outsider in [
        Some(w.user("anne").await),
        Some(w.user("karin").await),
        None,
    ] {
        let mut tx = w.viewer(outsider).await;
        let err = dm.ensure_conversation_key(&mut tx, pair).await.unwrap_err();
        assert!(
            matches!(err, DmError::KeysUnavailable(_)),
            "{outsider:?}: {err}"
        );
        tx.commit().await.unwrap();
        assert_eq!(w.stored_key(pair).await, None, "{outsider:?} stored a key");
    }
    w.drop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_reports_key_goes_to_whoever_may_moderate_it_and_to_nobody_else() {
    let w = World::new("reports").await;
    let dm = snapshot_crypto();
    let (mette, jens) = (w.user("mette").await, w.user("jens").await);
    let pair = w.conversation(&["mette", "jens"]).await;
    let garden: i64 = sqlx::query_scalar("select id from groups where name = $1")
        .bind("Haveklubben Østerbro")
        .fetch_one(&w.admin)
        .await
        .unwrap();

    // mette reports jens to the garden club, where she is the admin. The
    // snapshot line is sealed under the conversation's key, as the original
    // seals it.
    let report: i64 = sqlx::query_scalar(
        "insert into dm_reports (conversation_id, reported_user_id, reported_by_id, group_id, reason, messages_snapshot)
         values ($1, $2, $3, $4, 'test', '[]'::jsonb) returning id",
    )
    .bind(pair)
    .bind(jens)
    .bind(mette)
    .bind(garden)
    .fetch_one(&w.admin)
    .await
    .unwrap();
    let mut tx = w.viewer(Some(mette)).await;
    let key = dm.ensure_conversation_key(&mut tx, pair).await.unwrap();
    let line = FieldRef::snapshot(report, 0, pair);
    let sealed = seal_field(&key, &line, "det han skrev");

    // karin is platform staff and not in the conversation: she moderates.
    for moderator in ["karin", "mette"] {
        let mut tx = w.viewer(Some(w.user(moderator).await)).await;
        let keys = dm
            .report_keys(&mut tx, &[report, report, 0, -1])
            .await
            .unwrap();
        let got = keys
            .get(&report)
            .unwrap_or_else(|| panic!("{moderator} got no key"));
        assert_eq!(got.conversation_id, pair);
        assert_eq!(
            open_field(&got.key, &line, &sealed).unwrap(),
            "det han skrev"
        );
    }
    // The reported person never, a plain member of the group never, a
    // stranger never, nobody without a session.
    for (who, viewer) in [
        ("jens, the reported", Some(jens)),
        ("anne, a member", Some(w.user("anne").await)),
        ("soeren, a stranger", Some(w.user("soeren").await)),
        ("anonymous", None),
    ] {
        let mut tx = w.viewer(viewer).await;
        assert!(
            dm.report_keys(&mut tx, &[report]).await.unwrap().is_empty(),
            "{who} was handed the report's key"
        );
    }
    w.drop().await;
}

// ---------------------------------------------------------------- the key a write seals under

#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_without_a_key_gets_one_on_its_first_write_exactly_once() {
    let w = World::new("ensure").await;
    let dm = snapshot_crypto();
    let (mette, jens) = (w.user("mette").await, w.user("jens").await);
    let pair = w.conversation(&["mette", "jens"]).await;
    let updated_at: String =
        sqlx::query_scalar("select updated_at::text from conversations where id = $1")
            .bind(pair)
            .fetch_one(&w.admin)
            .await
            .unwrap();
    w.store_key(pair, None).await;

    let mut tx = w.viewer(Some(mette)).await;
    assert!(
        dm.conversation_keys(&mut tx, &[pair])
            .await
            .unwrap()
            .is_empty()
    );
    let first = dm.ensure_conversation_key(&mut tx, pair).await.unwrap();
    tx.commit().await.unwrap();
    let stored = w.stored_key(pair).await.expect("a key was stored");
    assert!(stored.starts_with("local:v1:"));

    let mut tx = w.viewer(Some(jens)).await;
    let second = dm.ensure_conversation_key(&mut tx, pair).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(w.stored_key(pair).await.as_deref(), Some(stored.as_str()));
    let field = FieldRef::name(pair);
    assert_eq!(
        open_field(&second, &field, &seal_field(&first, &field, "samme nøgle")).unwrap(),
        "samme nøgle"
    );
    // A key is not news: the inbox fingerprint did not move.
    let after: String =
        sqlx::query_scalar("select updated_at::text from conversations where id = $1")
            .bind(pair)
            .fetch_one(&w.admin)
            .await
            .unwrap();
    assert_eq!(after, updated_at);
    w.drop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn two_first_writers_end_up_sealing_under_the_same_key() {
    let w = World::new("race").await;
    let dm = Arc::new(snapshot_crypto());
    let (mette, jens) = (w.user("mette").await, w.user("jens").await);
    let pair = w.conversation(&["mette", "jens"]).await;
    w.store_key(pair, None).await;

    // mette stores her key and does not commit yet. jens sees no key either,
    // mints his own, and waits on the row lock.
    let mut hers = w.viewer(Some(mette)).await;
    let winner = dm.ensure_conversation_key(&mut hers, pair).await.unwrap();
    let mut his = w.viewer(Some(jens)).await;
    let loser = tokio::spawn({
        let dm = dm.clone();
        async move {
            let key = dm.ensure_conversation_key(&mut his, pair).await;
            his.commit().await.unwrap();
            key
        }
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        !loser.is_finished(),
        "the second writer waits for the first"
    );
    hers.commit().await.unwrap();
    let loser = loser.await.unwrap().unwrap();

    let field = FieldRef::name(pair);
    assert_eq!(
        open_field(&loser, &field, &seal_field(&winner, &field, "én nøgle")).unwrap(),
        "én nøgle"
    );
    w.drop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stored_key_that_does_not_unwrap_is_refused_not_replaced() {
    let w = World::new("refuse").await;
    let dm = snapshot_crypto();
    let pair = w.conversation(&["mette", "jens"]).await;
    // Wrapped under some other KEK: everything sealed under it would be lost
    // if a write minted a new key.
    let other = DmCrypto::new(DmConfig::Local {
        kek: Zeroizing::new([3; 32]),
    })
    .unwrap();
    let (_, foreign) = other.new_conversation_key().await.unwrap();
    w.store_key(pair, Some(&foreign)).await;

    let mut tx = w.viewer(Some(w.user("mette").await)).await;
    assert!(
        dm.conversation_keys(&mut tx, &[pair])
            .await
            .unwrap()
            .is_empty()
    );
    let err = dm.ensure_conversation_key(&mut tx, pair).await.unwrap_err();
    assert_eq!(
        err.to_string(),
        format!("DM keys unavailable: conversation {pair}: its key does not unwrap")
    );
    assert!(!err.to_string().contains(&foreign));
    tx.commit().await.unwrap();
    assert_eq!(w.stored_key(pair).await.as_deref(), Some(foreign.as_str()));
    w.drop().await;
}

// ---------------------------------------------------------------- OpenBao, mocked

#[derive(Debug, Clone, PartialEq, Eq)]
struct Seen {
    method: String,
    path: String,
    token: Option<String>,
    content_type: Option<String>,
    body: String,
}

fn seen(method: &str, path: &str, token: Option<&str>, body: &str) -> Seen {
    Seen {
        method: method.to_owned(),
        path: path.to_owned(),
        token: token.map(str::to_owned),
        content_type: Some("application/json".to_owned()),
        body: body.to_owned(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Datakey {
    Ok,
    /// A proxy's error page.
    Html,
    /// A cut-off JSON body.
    Truncated,
    Forbidden,
    ForbiddenOnce,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Decrypt {
    Ok,
    /// 200 without `batch_results`.
    Missing,
    /// One result short.
    Count,
    /// A 16-byte first plaintext.
    Short,
    /// A 400 without results.
    Refused,
    /// A first plaintext that is not a string.
    NotAString,
}

/// A stand-in for OpenBao's transit API that records every request it gets.
/// `datakey` mints `vault:v1:k<n>`; `decrypt` knows the keys it minted and
/// answers a per-item error for anything else, as OpenBao does.
struct Bao {
    seen: Mutex<Vec<Seen>>,
    logins: AtomicUsize,
    minted: AtomicUsize,
    keys: Mutex<HashMap<String, [u8; 32]>>,
    datakey: Mutex<Datakey>,
    decrypt: Mutex<Decrypt>,
    login_without_auth: AtomicBool,
    login_refused: AtomicBool,
    /// Sealed: every request is answered 503.
    sealed: AtomicBool,
    /// Rewrap answers 200 with a per-item error instead of a 400.
    rewrap_error_in_200: AtomicBool,
    slow_ms: AtomicU64,
    addr: String,
}

impl Bao {
    async fn start() -> Arc<Self> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let bao = Arc::new(Self {
            seen: Mutex::default(),
            logins: AtomicUsize::new(0),
            minted: AtomicUsize::new(0),
            keys: Mutex::default(),
            datakey: Mutex::new(Datakey::Ok),
            decrypt: Mutex::new(Decrypt::Ok),
            login_without_auth: AtomicBool::new(false),
            login_refused: AtomicBool::new(false),
            sealed: AtomicBool::new(false),
            rewrap_error_in_200: AtomicBool::new(false),
            slow_ms: AtomicU64::new(0),
            addr: format!("http://{}", listener.local_addr().unwrap()),
        });
        let app = axum::Router::new().fallback(answer).with_state(bao.clone());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        bao
    }

    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }
    fn requests_to(&self, path: &str) -> usize {
        self.seen().iter().filter(|s| s.path == path).count()
    }
    fn forget_requests(&self) {
        self.seen.lock().unwrap().clear();
    }
    fn mint(&self) -> (String, [u8; 32]) {
        let n = self.minted.fetch_add(1, Ordering::SeqCst) + 1;
        let key = [u8::try_from(n).unwrap(); 32];
        let wrapped = format!("vault:v1:k{n}");
        self.keys.lock().unwrap().insert(wrapped.clone(), key);
        (wrapped, key)
    }

    fn token_auth(&self) -> DmConfig {
        self.config(OpenBaoAuth::Token {
            token: "dev-token".into(),
        })
    }
    fn config(&self, auth: OpenBaoAuth) -> DmConfig {
        DmConfig::OpenBao(OpenBaoOptions {
            // A trailing slash is stripped, as the original strips it.
            addr: format!("{}/", self.addr),
            transit_mount: "transit-dm".into(),
            key_name: "theta-dm".into(),
            auth,
            timeout: Duration::from_secs(5),
            extra_ca_file: None,
        })
    }
}

const LOGIN: &str = "/v1/auth/k8s-backend/login";
const DATAKEY: &str = "/v1/transit-dm/datakey/plaintext/theta-dm";
const DECRYPT: &str = "/v1/transit-dm/decrypt/theta-dm";
const REWRAP: &str = "/v1/transit-dm/rewrap/theta-dm";
const LOOKUP: &str = "/v1/auth/token/lookup-self";

fn reply(status: u16, json: Value) -> Response {
    Response::builder()
        .status(StatusCode::from_u16(status).unwrap())
        .header("content-type", "application/json")
        .body(Body::from(json.to_string()))
        .unwrap()
}

async fn answer(
    State(bao): State<Arc<Bao>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: String,
) -> Response {
    let header = |name: &str| headers.get(name).map(|v| v.to_str().unwrap().to_owned());
    bao.seen.lock().unwrap().push(Seen {
        method: method.to_string(),
        path: uri.path().to_owned(),
        token: header("x-vault-token"),
        content_type: header("content-type"),
        body: body.clone(),
    });
    if bao.sealed.load(Ordering::SeqCst) {
        // As slow to refuse as to answer: a test of callers that overlap
        // needs the first still waiting when the second asks, however the
        // machine schedules them.
        if uri.path() == DECRYPT {
            tokio::time::sleep(Duration::from_millis(bao.slow_ms.load(Ordering::SeqCst))).await;
        }
        return reply(503, json!({ "errors": ["Vault is sealed"] }));
    }
    let inputs = || -> Vec<String> {
        let body: Value = serde_json::from_str(&body).unwrap();
        body["batch_input"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["ciphertext"].as_str().unwrap().to_owned())
            .collect()
    };
    match uri.path() {
        LOGIN => {
            let n = bao.logins.fetch_add(1, Ordering::SeqCst) + 1;
            // A slow login, so concurrent callers really do overlap.
            tokio::time::sleep(Duration::from_millis(40)).await;
            if bao.login_refused.load(Ordering::SeqCst) {
                return reply(403, json!({ "errors": ["permission denied"] }));
            }
            if bao.login_without_auth.load(Ordering::SeqCst) {
                return reply(200, json!({ "warnings": ["no auth here"] }));
            }
            reply(
                200,
                json!({ "auth": { "client_token": format!("t{n}"), "lease_duration": 3600, "renewable": true } }),
            )
        }
        DATAKEY => {
            let mode = *bao.datakey.lock().unwrap();
            match mode {
                Datakey::Forbidden => reply(403, json!({ "errors": ["permission denied"] })),
                Datakey::ForbiddenOnce => {
                    *bao.datakey.lock().unwrap() = Datakey::Ok;
                    reply(403, json!({ "errors": ["permission denied"] }))
                }
                Datakey::Html => Response::builder()
                    .header("content-type", "text/html")
                    .body(Body::from("<html>secret-proxy-page</html>"))
                    .unwrap(),
                Datakey::Truncated => Response::builder()
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"data":{"plaintext":"secret-trunc"#))
                    .unwrap(),
                Datakey::Ok => {
                    let (wrapped, key) = bao.mint();
                    reply(
                        200,
                        json!({ "data": { "plaintext": STANDARD.encode(key), "ciphertext": wrapped } }),
                    )
                }
            }
        }
        DECRYPT => {
            tokio::time::sleep(Duration::from_millis(bao.slow_ms.load(Ordering::SeqCst))).await;
            let mode = *bao.decrypt.lock().unwrap();
            if mode == Decrypt::Missing {
                return reply(200, json!({ "data": {} }));
            }
            if mode == Decrypt::Refused {
                return reply(400, json!({ "errors": ["encryption key not found"] }));
            }
            let keys = bao.keys.lock().unwrap().clone();
            let mut results: Vec<Value> = inputs()
                .iter()
                .enumerate()
                .map(|(i, wrapped)| match keys.get(wrapped) {
                    Some(_) if mode == Decrypt::NotAString && i == 0 => json!({ "plaintext": 7 }),
                    Some(key) if mode == Decrypt::Short && i == 0 => {
                        json!({ "plaintext": STANDARD.encode(&key[..16]) })
                    }
                    Some(key) => json!({ "plaintext": STANDARD.encode(key) }),
                    None => json!({ "error": "cipher: message authentication failed" }),
                })
                .collect();
            if mode == Decrypt::Count {
                results.remove(0);
            }
            // When EVERY entry fails OpenBao answers 400, with the results.
            let all_failed = results.iter().all(|r| r.get("error").is_some());
            reply(
                if all_failed { 400 } else { 200 },
                json!({ "data": { "batch_results": results } }),
            )
        }
        REWRAP => {
            let mut keys = bao.keys.lock().unwrap();
            let results: Vec<Value> = inputs()
                .iter()
                .map(|wrapped| match keys.get(wrapped).copied() {
                    Some(key) => {
                        let newer = wrapped.replace("vault:v1:", "vault:v2:");
                        keys.insert(newer.clone(), key);
                        json!({ "ciphertext": newer })
                    }
                    None => json!({ "error": "cipher: message authentication failed" }),
                })
                .collect();
            let failed = results.iter().any(|r| r.get("error").is_some());
            let in_200 = bao.rewrap_error_in_200.load(Ordering::SeqCst);
            reply(
                if failed && !in_200 { 400 } else { 200 },
                json!({ "data": { "batch_results": results } }),
            )
        }
        LOOKUP => reply(200, json!({ "data": { "policies": ["theta-backend"] } })),
        _ => reply(404, json!({ "errors": [] })),
    }
}

/// A clock a test moves.
fn clock(start: u64) -> (Arc<AtomicU64>, theta_server::dm_crypto::Clock) {
    let now = Arc::new(AtomicU64::new(start));
    let read = now.clone();
    (now, Arc::new(move || read.load(Ordering::SeqCst)))
}

/// A ServiceAccount token file, as the kubelet projects one.
struct TokenFile(PathBuf);

impl TokenFile {
    fn new(test: &str, jwt: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("theta-bao-{}-{test}.token", std::process::id()));
        std::fs::write(&path, jwt).unwrap();
        Self(path)
    }
    fn rotate(&self, jwt: &str) {
        std::fs::write(&self.0, jwt).unwrap();
    }
    fn kubernetes(&self) -> OpenBaoAuth {
        OpenBaoAuth::Kubernetes {
            mount: "k8s-backend".into(),
            role: "theta-backend".into(),
            token_file: self.0.clone(),
        }
    }
}

impl Drop for TokenFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn logs_in_with_the_service_account_token_and_reuses_the_openbao_token() {
    let bao = Bao::start().await;
    let file = TokenFile::new("login", "sa-jwt-1\n");
    let (now, clock) = clock(1_000_000);
    let dm = DmCrypto::with_clock(bao.config(file.kubernetes()), clock).unwrap();
    assert_eq!(dm.provider_name(), "openbao");

    let (_, wrapped) = dm.new_conversation_key().await.unwrap();
    assert_eq!(wrapped, "vault:v1:k1");
    dm.new_conversation_key().await.unwrap();
    assert_eq!(
        bao.seen(),
        [
            seen(
                "POST",
                LOGIN,
                None,
                r#"{"role":"theta-backend","jwt":"sa-jwt-1"}"#
            ),
            seen("POST", DATAKEY, Some("t1"), "{}"),
            seen("POST", DATAKEY, Some("t1"), "{}"),
        ]
    );
    assert_eq!(dm.metrics().openbao_up(), Some(true));

    // Inside the last minute of the lease it logs in again, re-reading the
    // token the kubelet has rotated since.
    file.rotate("sa-jwt-2\n");
    now.fetch_add(3_600_000 - 61_000, Ordering::SeqCst);
    dm.new_conversation_key().await.unwrap();
    assert_eq!(
        bao.logins.load(Ordering::SeqCst),
        1,
        "a minute and a second left"
    );
    now.fetch_add(2_000, Ordering::SeqCst);
    bao.forget_requests();
    dm.new_conversation_key().await.unwrap();
    assert_eq!(
        bao.seen(),
        [
            seen(
                "POST",
                LOGIN,
                None,
                r#"{"role":"theta-backend","jwt":"sa-jwt-2"}"#
            ),
            seen("POST", DATAKEY, Some("t2"), "{}"),
        ]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn logs_in_once_more_after_a_403_and_only_once() {
    let bao = Bao::start().await;
    let file = TokenFile::new("relogin", "sa-jwt-1");
    let dm = DmCrypto::new(bao.config(file.kubernetes())).unwrap();
    dm.new_conversation_key().await.unwrap();

    // A revoked token: one 403, one fresh login, and the call succeeds.
    *bao.datakey.lock().unwrap() = Datakey::ForbiddenOnce;
    bao.forget_requests();
    dm.new_conversation_key().await.unwrap();
    assert_eq!(
        bao.seen()
            .iter()
            .map(|s| (s.path.as_str(), s.token.as_deref()))
            .collect::<Vec<_>>(),
        [(DATAKEY, Some("t1")), (LOGIN, None), (DATAKEY, Some("t2"))]
    );
    assert_eq!(dm.metrics().openbao_up(), Some(true));

    // A 403 that survives the re-login is final: the same outage to a
    // request, the gauge down, and no third attempt.
    *bao.datakey.lock().unwrap() = Datakey::Forbidden;
    bao.forget_requests();
    let err = dm.new_conversation_key().await.unwrap_err();
    assert_eq!(
        err.to_string(),
        "DM keys unavailable: datakey: OpenBao refused transit-dm/datakey/plaintext/theta-dm (403)"
    );
    assert_eq!(bao.requests_to(DATAKEY), 2);
    assert_eq!(bao.requests_to(LOGIN), 1);
    assert_eq!(dm.metrics().openbao_up(), Some(false));
    assert_eq!(dm.metrics().openbao_errors(), 1);

    // A static token is never replaced: one 403 is the answer.
    let dm = DmCrypto::new(bao.token_auth()).unwrap();
    bao.forget_requests();
    assert!(dm.new_conversation_key().await.is_err());
    assert_eq!(bao.seen(), [seen("POST", DATAKEY, Some("dev-token"), "{}")]);
}

#[tokio::test(flavor = "multi_thread")]
async fn concurrent_calls_that_find_no_token_share_one_login() {
    let bao = Bao::start().await;
    let file = TokenFile::new("shared", "sa-jwt-1");
    let dm = DmCrypto::new(bao.config(file.kubernetes())).unwrap();
    let (a, b, c, d) = tokio::join!(
        dm.new_conversation_key(),
        dm.new_conversation_key(),
        dm.probe(),
        dm.new_conversation_key()
    );
    assert!(a.is_ok() && b.is_ok() && c.is_ok() && d.is_ok());
    assert_eq!(bao.logins.load(Ordering::SeqCst), 1);
    assert_eq!(bao.requests_to(DATAKEY), 3);

    // And they share its failure: a login without `auth` is unusable, for
    // every caller, without one login each.
    let bao = Bao::start().await;
    bao.login_without_auth.store(true, Ordering::SeqCst);
    let dm = DmCrypto::new(bao.config(file.kubernetes())).unwrap();
    let (a, b) = tokio::join!(dm.new_conversation_key(), dm.new_conversation_key());
    for err in [a.unwrap_err(), b.unwrap_err()] {
        assert_eq!(
            err.to_string(),
            "DM keys unavailable: OpenBao's answer to auth/k8s-backend/login was not usable"
        );
    }
    assert_eq!(bao.logins.load(Ordering::SeqCst), 1);
    assert_eq!(bao.requests_to(DATAKEY), 0);
    assert_eq!(dm.metrics().openbao_up(), Some(false));

    // A login OpenBao refuses is the same outage to a request, and names
    // the path it refused.
    let bao = Bao::start().await;
    bao.login_refused.store(true, Ordering::SeqCst);
    let dm = DmCrypto::new(bao.config(file.kubernetes())).unwrap();
    assert_eq!(
        dm.new_conversation_key().await.unwrap_err().to_string(),
        "DM keys unavailable: datakey: OpenBao refused auth/k8s-backend/login (403)"
    );
    assert_eq!(bao.requests_to(DATAKEY), 0);
    assert_eq!(dm.metrics().openbao_up(), Some(false));

    // A token file that cannot be read asks OpenBao nothing.
    let gone = OpenBaoAuth::Kubernetes {
        mount: "k8s-backend".into(),
        role: "theta-backend".into(),
        token_file: "/nonexistent/theta/token".into(),
    };
    let dm = DmCrypto::new(bao.config(gone)).unwrap();
    bao.forget_requests();
    assert_eq!(
        dm.probe().await.unwrap_err().to_string(),
        "DM keys unavailable: cannot read the ServiceAccount token file"
    );
    assert!(bao.seen().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn unwraps_a_batch_in_one_call_and_fails_only_the_entry_that_is_bad() {
    let bao = Bao::start().await;
    let dm = DmCrypto::new(bao.token_auth()).unwrap();
    let (k1, w1) = dm.new_conversation_key().await.unwrap();
    let (_, w2) = dm.new_conversation_key().await.unwrap();
    dm.forget_keys();
    bao.forget_requests();

    let field = FieldRef::name(1);
    let batch = [w1.clone(), "vault:v1:unknown".to_owned(), w2.clone()];
    let keys = dm.unwrap_keys(&batch).await.unwrap();
    assert_eq!(
        bao.seen(),
        [seen(
            "POST",
            DECRYPT,
            Some("dev-token"),
            r#"{"batch_input":[{"ciphertext":"vault:v1:k1"},{"ciphertext":"vault:v1:unknown"},{"ciphertext":"vault:v1:k2"}],"partial_failure_response_code":200}"#
        )]
    );
    assert_eq!(keys.len(), 2);
    assert!(!keys.contains_key("vault:v1:unknown"));
    assert_eq!(
        open_field(&keys[&w1], &field, &seal_field(&k1, &field, "samme")).unwrap(),
        "samme"
    );
    assert_eq!(dm.metrics().unwraps(), 2);

    // When EVERY entry fails OpenBao answers 400 WITH the results: nothing
    // unwraps, and that is not an outage.
    let none = dm.unwrap_keys(&["vault:v1:x".to_owned()]).await.unwrap();
    assert!(none.is_empty());
    assert_eq!(dm.metrics().openbao_up(), Some(true));

    // A plaintext that is not a 32-byte key is no key, and only that entry.
    dm.forget_keys();
    *bao.decrypt.lock().unwrap() = Decrypt::Short;
    let keys = dm.unwrap_keys(&[w1.clone(), w2.clone()]).await.unwrap();
    assert!(!keys.contains_key(&w1) && keys.contains_key(&w2));

    // An empty batch asks nothing.
    bao.forget_requests();
    assert!(dm.unwrap_keys(&[]).await.unwrap().is_empty());
    assert!(bao.seen().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_that_is_not_what_the_api_promises_is_unavailable_and_never_quoted() {
    let bao = Bao::start().await;
    let dm = DmCrypto::new(bao.token_auth()).unwrap();
    // An empty batch asks nothing, so the gauge must not claim an answer.
    assert!(dm.unwrap_keys(&[]).await.unwrap().is_empty());
    assert!(dm.rewrap(&[]).await.unwrap().is_empty());
    assert!(bao.seen().is_empty());
    assert_eq!(dm.metrics().openbao_up(), None, "nothing asked yet");
    let (_, w1) = dm.new_conversation_key().await.unwrap();
    let (_, w2) = dm.new_conversation_key().await.unwrap();
    dm.forget_keys();
    let batch = [w1, w2];

    for (mode, why) in [
        (
            Decrypt::Missing,
            "OpenBao's answer to transit-dm/decrypt/theta-dm was not usable",
        ),
        (
            Decrypt::Count,
            "OpenBao's answer to transit-dm/decrypt/theta-dm was not usable",
        ),
        (Decrypt::NotAString, "decrypt: TypeError"),
        // A 400 WITHOUT results is a refusal of the whole call.
        (
            Decrypt::Refused,
            "decrypt: OpenBao refused transit-dm/decrypt/theta-dm (400)",
        ),
    ] {
        *bao.decrypt.lock().unwrap() = mode;
        let err = dm.unwrap_keys(&batch).await.unwrap_err();
        assert_eq!(err.to_string(), format!("DM keys unavailable: {why}"));
        assert_eq!(dm.metrics().openbao_up(), Some(false));
    }
    assert_eq!(dm.metrics().openbao_errors(), 4);

    for mode in [Datakey::Html, Datakey::Truncated] {
        *bao.datakey.lock().unwrap() = mode;
        let err = dm.new_conversation_key().await.unwrap_err();
        assert_eq!(
            err.to_string(),
            "DM keys unavailable: OpenBao's answer to transit-dm/datakey/plaintext/theta-dm was not usable"
        );
        assert!(!format!("{err:?}").contains("secret"));
    }

    // Sealed, or a standby in trouble: a 5xx.
    bao.sealed.store(true, Ordering::SeqCst);
    assert_eq!(
        dm.unwrap_keys(&batch).await.unwrap_err().to_string(),
        "DM keys unavailable: OpenBao answered 503 to transit-dm/decrypt/theta-dm"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn rewraps_under_the_newest_version_and_hands_a_refusal_on_as_it_is() {
    let bao = Bao::start().await;
    let dm = DmCrypto::new(bao.token_auth()).unwrap();
    let (key, w1) = dm.new_conversation_key().await.unwrap();
    let (_, w2) = dm.new_conversation_key().await.unwrap();
    bao.forget_requests();

    let rewrapped = dm.rewrap(&[w1.clone(), w2.clone()]).await.unwrap();
    assert_eq!(rewrapped, ["vault:v2:k1", "vault:v2:k2"]);
    assert_eq!(
        bao.seen(),
        [seen(
            "POST",
            REWRAP,
            Some("dev-token"),
            r#"{"batch_input":[{"ciphertext":"vault:v1:k1"},{"ciphertext":"vault:v1:k2"}]}"#
        )]
    );
    // The data key did not change: the rewrapped form unwraps to it.
    let field = FieldRef::name(1);
    let keys = dm.unwrap_keys(&rewrapped[..1]).await.unwrap();
    assert_eq!(
        open_field(
            &keys["vault:v2:k1"],
            &field,
            &seal_field(&key, &field, "samme")
        )
        .unwrap(),
        "samme"
    );

    // The rotation job gets the refusal itself, not an outage.
    let bad = [w1.clone(), "vault:v1:unknown".to_owned()];
    let refused = |status: u16, path: &str| {
        ProviderError::Refused(theta_server::dm_crypto::OpenBaoRefused {
            status,
            path: path.to_owned(),
        })
    };
    assert_eq!(
        dm.rewrap(&bad).await.unwrap_err(),
        refused(400, "transit-dm/rewrap/theta-dm")
    );
    bao.rewrap_error_in_200.store(true, Ordering::SeqCst);
    assert_eq!(
        dm.rewrap(&bad).await.unwrap_err(),
        refused(400, "transit-dm/rewrap/theta-dm[1]")
    );
    assert_eq!(dm.metrics().openbao_up(), Some(false));

    bao.forget_requests();
    assert!(dm.rewrap(&[]).await.unwrap().is_empty());
    assert!(bao.seen().is_empty());
    bao.sealed.store(true, Ordering::SeqCst);
    assert!(matches!(
        dm.rewrap(&[w1]).await.unwrap_err(),
        ProviderError::Unavailable(_)
    ));
}

// ---------------------------------------------------------------- the key cache

#[tokio::test(flavor = "multi_thread")]
async fn a_page_of_conversations_is_one_unwrap_then_cached_for_five_minutes() {
    let w = World::new("cache").await;
    let bao = Bao::start().await;
    let (now, clock) = clock(1_000_000);
    let dm = DmCrypto::with_clock(bao.token_auth(), clock).unwrap();
    let mette = w.user("mette").await;
    let pair = w.conversation(&["mette", "jens"]).await;
    let group = w.conversation(&["mette", "karin", "soeren"]).await;
    let (w1, _) = bao.mint();
    let (w2, _) = bao.mint();
    w.store_key(pair, Some(&w1)).await;
    w.store_key(group, Some(&w2)).await;

    let mut tx = w.viewer(Some(mette)).await;
    let page = [pair, group, pair];
    assert_eq!(dm.conversation_keys(&mut tx, &page).await.unwrap().len(), 2);
    assert_eq!(bao.requests_to(DECRYPT), 1, "one batch for the page");
    let asked: Value = serde_json::from_str(&bao.seen()[0].body).unwrap();
    assert_eq!(asked["batch_input"].as_array().unwrap().len(), 2);

    now.fetch_add(
        theta_server::dm_crypto::KEY_CACHE_TTL_MS - 1,
        Ordering::SeqCst,
    );
    assert_eq!(dm.conversation_keys(&mut tx, &page).await.unwrap().len(), 2);
    assert_eq!(bao.requests_to(DECRYPT), 1, "served from the cache");
    assert_eq!(
        (
            dm.metrics().cache_misses(),
            dm.metrics().cache_hits(),
            dm.metrics().unwraps()
        ),
        (2, 2, 2)
    );

    now.fetch_add(1, Ordering::SeqCst);
    assert_eq!(dm.conversation_keys(&mut tx, &page).await.unwrap().len(), 2);
    assert_eq!(
        bao.requests_to(DECRYPT),
        2,
        "five minutes on, it asks again"
    );

    // Keyed by the wrapped value: a rewrapped key is a clean miss.
    let rewrapped = dm.rewrap(std::slice::from_ref(&w1)).await.unwrap();
    w.store_key(pair, Some(&rewrapped[0])).await;
    assert_eq!(
        dm.conversation_keys(&mut tx, &[pair]).await.unwrap().len(),
        1
    );
    assert_eq!(bao.requests_to(DECRYPT), 3);
    w.drop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn concurrent_misses_on_one_key_share_one_unwrap_and_its_failure() {
    let bao = Bao::start().await;
    let dm = DmCrypto::new(bao.token_auth()).unwrap();
    let (a, _) = bao.mint();
    let (b, _) = bao.mint();
    bao.slow_ms.store(150, Ordering::SeqCst);

    // The second caller wants `a`, which is already being unwrapped, and `b`,
    // which is not: it asks for `b` only and waits for the rest.
    let first = [a.clone()];
    let second = [a.clone(), b.clone()];
    let (one, two, three) = tokio::join!(
        dm.unwrap_keys(&first),
        async {
            tokio::time::sleep(Duration::from_millis(30)).await;
            dm.unwrap_keys(&second).await
        },
        dm.unwrap_keys(&first)
    );
    assert_eq!(one.unwrap().len(), 1);
    assert_eq!(two.unwrap().len(), 2);
    assert_eq!(three.unwrap().len(), 1);
    let asked: Vec<String> = bao.seen().into_iter().map(|s| s.body).collect();
    assert_eq!(
        asked,
        [
            r#"{"batch_input":[{"ciphertext":"vault:v1:k1"}],"partial_failure_response_code":200}"#,
            r#"{"batch_input":[{"ciphertext":"vault:v1:k2"}],"partial_failure_response_code":200}"#,
        ]
    );
    assert_eq!(dm.metrics().unwraps(), 2);

    // Every waiter sees the failure of the one call, and the next asks again.
    dm.forget_keys();
    bao.forget_requests();
    bao.sealed.store(true, Ordering::SeqCst);
    let (one, two) = tokio::join!(dm.unwrap_keys(&first), dm.unwrap_keys(&first));
    assert!(one.is_err() && two.is_err());
    assert_eq!(bao.requests_to(DECRYPT), 1);
    bao.sealed.store(false, Ordering::SeqCst);
    assert_eq!(dm.unwrap_keys(&first).await.unwrap().len(), 1);
    assert_eq!(bao.requests_to(DECRYPT), 2);

    // A batch in flight when the keys are forgotten does not refill the cache.
    dm.forget_keys();
    bao.forget_requests();
    let (got, ()) = tokio::join!(dm.unwrap_keys(&first), async {
        tokio::time::sleep(Duration::from_millis(30)).await;
        dm.forget_keys();
    });
    assert_eq!(got.unwrap().len(), 1, "the caller still gets its key");
    dm.unwrap_keys(&first).await.unwrap();
    assert_eq!(bao.requests_to(DECRYPT), 2, "it was not cached");
}

// ---------------------------------------------------------------- the provider is down

/// An address nothing listens on.
async fn nobody_home() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    format!("http://{}", listener.local_addr().unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn with_openbao_down_a_warm_cache_serves_and_a_cold_one_is_unavailable_never_a_stored_value()
{
    let w = World::new("down").await;
    let bao = Bao::start().await;
    let dm = DmCrypto::new(bao.token_auth()).unwrap();
    let mette = w.user("mette").await;
    let pair = w.conversation(&["mette", "jens"]).await;
    let group = w.conversation(&["mette", "karin", "soeren"]).await;
    let (wrapped, _) = bao.mint();
    w.store_key(pair, Some(&wrapped)).await;
    w.store_key(group, None).await;

    let mut tx = w.viewer(Some(mette)).await;
    let key = dm.ensure_conversation_key(&mut tx, pair).await.unwrap();
    let field = FieldRef::name(pair);
    let sealed = seal_field(&key, &field, "varm");

    bao.sealed.store(true, Ordering::SeqCst);
    // Warm: reads and writes go on.
    let keys = dm.conversation_keys(&mut tx, &[pair]).await.unwrap();
    assert_eq!(open_field(&keys[&pair], &field, &sealed).unwrap(), "varm");
    assert!(dm.ensure_conversation_key(&mut tx, pair).await.is_ok());

    // Cold: the caller is told the keys are unavailable (the original's
    // `dmUnavailable`, 503). It is handed no key, so nothing can be sealed
    // or opened, and no stored value comes back as text.
    dm.forget_keys();
    for err in [
        dm.conversation_keys(&mut tx, &[pair]).await.unwrap_err(),
        dm.ensure_conversation_key(&mut tx, pair).await.unwrap_err(),
        // A conversation with no key yet: a send cannot mint one either.
        dm.ensure_conversation_key(&mut tx, group)
            .await
            .unwrap_err(),
    ] {
        assert!(matches!(err, DmError::KeysUnavailable(_)), "{err}");
        assert!(
            err.to_string()
                .starts_with("DM keys unavailable: OpenBao answered 503 to ")
        );
        assert!(!err.to_string().contains(&wrapped));
    }
    tx.commit().await.unwrap();
    assert_eq!(
        w.stored_key(group).await,
        None,
        "a failed send wrote nothing"
    );
    assert_eq!(dm.metrics().openbao_up(), Some(false));
    assert_eq!(dm.metrics().openbao_errors(), 3);

    // An answer that takes longer than the timeout is no answer.
    bao.sealed.store(false, Ordering::SeqCst);
    bao.slow_ms.store(600, Ordering::SeqCst);
    let DmConfig::OpenBao(mut options) = bao.token_auth() else {
        unreachable!()
    };
    options.timeout = Duration::from_millis(100);
    let impatient = DmCrypto::new(DmConfig::OpenBao(options)).unwrap();
    let mut tx = w.viewer(Some(mette)).await;
    let err = impatient
        .conversation_keys(&mut tx, &[pair])
        .await
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "DM keys unavailable: OpenBao did not answer transit-dm/decrypt/theta-dm"
    );
    assert_eq!(impatient.metrics().openbao_up(), Some(false));

    // No answer at all is the same outage.
    let DmConfig::OpenBao(mut options) = bao.token_auth() else {
        unreachable!()
    };
    options.addr = nobody_home().await;
    let dm = DmCrypto::new(DmConfig::OpenBao(options)).unwrap();
    let mut tx = w.viewer(Some(mette)).await;
    let err = dm.conversation_keys(&mut tx, &[pair]).await.unwrap_err();
    assert_eq!(
        err.to_string(),
        "DM keys unavailable: OpenBao did not answer transit-dm/decrypt/theta-dm"
    );
    assert_eq!(dm.metrics().openbao_errors(), 1);
    assert_eq!(dm.metrics().openbao_up(), Some(false));
    w.drop().await;
}

/// Wait, at most five seconds, for something another task does.
async fn eventually(what: &str, check: impl Fn() -> bool) {
    for _ in 0..500 {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("never happened: {what}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_reachability_probe_asks_at_once_and_then_on_every_tick() {
    let bao = Bao::start().await;
    let dm = Arc::new(DmCrypto::new(bao.token_auth()).unwrap());

    dm.probe().await.unwrap();
    assert_eq!(bao.seen(), [seen("GET", LOOKUP, Some("dev-token"), "")]);
    assert_eq!(dm.metrics().openbao_up(), Some(true));

    bao.forget_requests();
    let probe = dm.start_probe(Duration::from_millis(25));
    eventually("three probes", || bao.requests_to(LOOKUP) >= 3).await;
    assert!(dm.metrics().render().ends_with("theta_dm_openbao_up 1\n"));

    // OpenBao goes away: the gauge drops and the errors are counted, with
    // nobody reading a DM. That is what the alert fires on.
    bao.sealed.store(true, Ordering::SeqCst);
    eventually("the gauge drops", || {
        dm.metrics().openbao_up() == Some(false)
    })
    .await;
    eventually("errors are counted", || dm.metrics().openbao_errors() >= 2).await;
    assert!(dm.metrics().render().ends_with("theta_dm_openbao_up 0\n"));
    assert_eq!(
        dm.probe().await.unwrap_err().to_string(),
        "DM keys unavailable: OpenBao answered 503 to auth/token/lookup-self"
    );
    // And comes back.
    bao.sealed.store(false, Ordering::SeqCst);
    eventually("the gauge recovers", || {
        dm.metrics().openbao_up() == Some(true)
    })
    .await;

    probe.stop();
    tokio::time::sleep(Duration::from_millis(60)).await;
    let stopped_at = bao.requests_to(LOOKUP);
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(bao.requests_to(LOOKUP), stopped_at, "stopped means stopped");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_probe_counts_an_openbao_that_does_not_answer_and_is_nothing_for_the_local_provider() {
    let bao = Bao::start().await;
    let DmConfig::OpenBao(mut options) = bao.token_auth() else {
        unreachable!()
    };
    options.addr = nobody_home().await;
    let dm = Arc::new(DmCrypto::new(DmConfig::OpenBao(options)).unwrap());
    assert_eq!(
        theta_server::dm_crypto::PROBE_INTERVAL,
        Duration::from_secs(60)
    );
    let probe = dm.start_probe(Duration::from_millis(25));
    eventually("two failed probes", || dm.metrics().openbao_errors() >= 2).await;
    assert_eq!(dm.metrics().openbao_up(), Some(false));
    probe.stop();
    assert_eq!(
        dm.probe().await.unwrap_err().to_string(),
        "DM keys unavailable: OpenBao did not answer auth/token/lookup-self"
    );

    // The local provider has nothing to reach: no gauge, no errors, no task.
    let local = Arc::new(snapshot_crypto());
    assert_eq!(local.provider_name(), "local");
    let probe = local.start_probe(Duration::from_millis(5));
    tokio::time::sleep(Duration::from_millis(40)).await;
    local.probe().await.unwrap();
    assert_eq!(local.metrics().openbao_up(), None);
    assert_eq!(local.metrics().openbao_errors(), 0);
    assert!(!local.metrics().render().contains("theta_dm_openbao_up"));
    probe.stop();
}
