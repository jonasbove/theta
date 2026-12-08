//! The pieces `GET /me`, `GET /meta` and `GET /sessions` are built from,
//! against the original's own answers.
//!
//! `tests/vectors/account.json` is computed by the original
//! (`rust/scripts/parity/account-vectors.mts` calls its `avatarObject`,
//! `displayName`, `stateOfPayload`, `stateHit`, `platformMeta`, `verificationPolicy`, … and writes down
//! what they returned). These tests do the same in Rust and compare.
//!
//! The recording proves the three routes for the snapshot's people in the
//! recording's one environment. This is the rest: a name with no Latin
//! letter, a state token
//! with a deadline, a deployment that sets the limits.
//!
//! NEEDS `node` (22 or newer) and `backend/node_modules`, and does not skip
//! without: `the_committed_vectors_are_what_the_original_computes` runs the
//! script and fails when the committed file is stale.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use chrono::{DateTime, Utc};
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;
use theta_server::avatar::{ALPHABET, avatar};
use theta_server::meta::platform_meta;
use theta_server::platform::Settings;
use theta_server::users::display_name;
use theta_server::{me, state};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn vectors() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/account.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn section<'a>(vectors: &'a Value, name: &str) -> &'a Vec<Value> {
    let list = vectors[name].as_array().unwrap();
    assert!(!list.is_empty(), "the vectors have no `{name}`");
    list
}

fn instant(written: &Value) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(written.as_str().unwrap())
        .unwrap()
        .with_timezone(&Utc)
}

#[test]
fn the_letter_avatars_alphabet_is_the_originals() {
    let vectors = vectors();
    let original: String = section(&vectors, "alphabet")
        .iter()
        .map(|glyph| glyph.as_str().unwrap())
        .collect();
    assert_eq!(ALPHABET, original);
}

#[test]
fn every_person_gets_the_originals_label_and_face() {
    let vectors = vectors();
    let people = section(&vectors, "people");
    for person in people {
        let name = display_name(person["id"].as_i64().unwrap(), person["name"].as_str());
        assert_eq!(name, person["displayName"].as_str().unwrap(), "{person}");
        let face = avatar(&name, person["avatarUploadId"].as_i64());
        assert_eq!(
            serde_json::to_value(&face).unwrap(),
            person["avatar"],
            "{person}"
        );
    }
    // What the list is there for: a picture, no name, and glyphs that are
    // not the name's first character as written.
    let small = |name: &str| {
        people
            .iter()
            .find(|p| p["name"].as_str() == Some(name))
            .unwrap_or_else(|| panic!("no vector for {name:?}"))["avatar"]["small"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert!(small("ß").contains("/letter-avatars/S/"));
    assert!(small("ứng").contains("/letter-avatars/U/"));
    assert!(small("中文").contains("/letter-avatars/%3F/"));
    assert!(small("Łucja").contains("/letter-avatars/%C5%81/"));
    assert!(people.iter().any(|p| p["name"].is_null()));
    assert!(people.iter().any(|p| p["avatarUploadId"].is_i64()));
}

#[test]
fn a_documents_state_is_the_originals() {
    let vectors = vectors();
    let mut refused = 0;
    for vector in section(&vectors, "states") {
        let json = vector["json"].as_str().unwrap();
        let content = state::of_payload(json);
        assert_eq!(content, vector["state"].as_str().unwrap(), "{json}");
        // What is published with it: the state, or (a signed media URL in
        // the document) the original's to say.
        match state::published(content, json) {
            Ok(published) => assert_eq!(published, vector["published"].as_str().unwrap()),
            Err(_) => {
                assert!(json.contains("?exp="), "{json}");
                refused += 1;
            }
        }
    }
    assert!(refused > 0, "no vector carries a signed media URL");
}

#[test]
fn an_if_changed_hits_exactly_when_the_originals_does() {
    let vectors = vectors();
    let (mut hits, mut misses, mut left) = (0, 0, 0);
    for vector in section(&vectors, "stateHits") {
        let sent = vector["sent"].as_str();
        let answer = state::hit(
            sent,
            vector["content"].as_str().unwrap(),
            instant(&vector["now"]).timestamp_millis(),
            3600,
        );
        let original = vector["hit"].as_bool().unwrap();
        match answer {
            Ok(hit) => {
                assert_eq!(hit, original, "{sent:?}");
                if hit { hits += 1 } else { misses += 1 }
            }
            // Left to the original: never a wrong answer, and only for a
            // deadline that is not written in digits.
            Err(_) => {
                let deadline = sent.unwrap().rsplit_once('.').unwrap().1;
                assert!(
                    !deadline.starts_with(|c: char| c.is_ascii_digit()),
                    "{sent:?}"
                );
                left += 1;
            }
        }
    }
    assert!(
        hits >= 5 && misses >= 15 && left <= 3,
        "{hits} {misses} {left}"
    );
}

#[test]
fn the_experiments_and_the_news_lines_are_the_originals() {
    let vectors = vectors();
    assert_eq!(
        serde_json::json!(me::USER_FEATURES),
        vectors["userFeatures"]
    );
    // Written into `me.rs`'s unread-messages statement as literals.
    assert_eq!(
        vectors["newsSystemCodes"],
        serde_json::json!(["user_left", "user_rejoined", "call_missed"])
    );
}

#[test]
fn a_deployments_settings_read_as_the_original_reads_them() {
    let vectors = vectors();
    let platforms = section(&vectors, "platforms");
    for vector in platforms {
        let name = vector["name"].as_str().unwrap();
        let env = vector["env"].as_object().unwrap();
        let settings = Settings::from_lookup(
            |key| env.get(key).map(|value| value.as_str().unwrap().to_owned()),
            None,
        )
        .unwrap_or_else(|why| panic!("{name}: {why}"));

        // `GET /meta`'s document. `verification.enforced` in it is the
        // clock's: the script computed it when it ran, and every date it sets
        // is either long past or far off.
        let meta = serde_json::to_value(platform_meta(&settings, chrono::Utc::now())).unwrap();
        assert_eq!(meta, vector["meta"], "{name}");

        // 15 s is `/me`'s own cadence.
        let floor = vector["pollFloorMs"].as_u64().unwrap();
        assert_eq!(
            settings.poll_after_ms(15_000),
            Ok(floor.max(15_000)),
            "{name}"
        );
        assert_eq!(settings.poll_after_ms(0), Ok(floor), "{name}");
        let plain = theta_server::config::Settings::from_lookup(|key| {
            env.get(key).map(|value| value.as_str().unwrap().to_owned())
        })
        .unwrap_or_else(|why| panic!("{name}: {why}"));
        assert_eq!(
            plain.media_signed_window_seconds,
            vector["mediaSignedWindowSeconds"].as_u64().unwrap()
        );

        for at in section(vector, "policy") {
            let policy = settings.verification_policy(instant(&at["at"]));
            assert_eq!(policy.required_from, at["requiredFrom"].as_str(), "{name}");
            assert_eq!(
                policy.enforced,
                at["enforced"].as_bool().unwrap(),
                "{name} at {}",
                at["at"]
            );
        }
    }
    // Both sides of midnight in Denmark, in winter and in summer time.
    let enforced: Vec<bool> = platforms
        .iter()
        .flat_map(|p| p["policy"].as_array().unwrap())
        .map(|at| at["enforced"].as_bool().unwrap())
        .collect();
    assert!(enforced.iter().filter(|e| **e).count() >= 7);
    assert!(enforced.iter().filter(|e| !**e).count() >= 7);
}

/// The committed vectors are the ones the original computes TODAY. Without
/// this, a glyph, a constant in `GET /meta` or a notification type the
/// original gains would leave every test above green against a stale file.
#[test]
fn the_committed_vectors_are_what_the_original_computes() {
    let output = Command::new("node")
        .arg("--experimental-strip-types")
        .arg(repo().join("rust/scripts/parity/account-vectors.mts"))
        .current_dir(repo().join("backend"))
        .env("NODE_NO_WARNINGS", "1")
        .output()
        .expect("`node` is needed to run the original");
    assert!(
        output.status.success(),
        "account-vectors.mts failed (is backend/node_modules installed?):\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let computed: Value = serde_json::from_slice(&output.stdout).unwrap();
    let committed = vectors();
    for (name, section) in computed.as_object().unwrap() {
        assert!(
            *section == committed[name],
            "`{name}` in tests/vectors/account.json is not what the original computes now. \
             Regenerate it (cd backend && node --experimental-strip-types \
             ../rust/scripts/parity/account-vectors.mts --write) and port what changed."
        );
    }
    assert_eq!(
        computed.as_object().unwrap().len(),
        committed.as_object().unwrap().len()
    );
}
