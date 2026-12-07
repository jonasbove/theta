//! Cursor paging against the ORIGINAL, in both directions.
//!
//! `tests/vectors/cursor.json` is what the original's `cursor.ts` computes
//! (`rust/scripts/parity/cursor-vectors.mts`): fingerprints, cursors, what
//! its `decodeCursor` makes of good and bad ones, and `page` objects, under
//! the development ring and under a rotated one (`k2` active). This holds
//! `theta_server::paging` to it byte for byte, and then hands cursors RUST
//! minted to the original's `decodeCursor`.
//!
//! NEEDS `node` (22 or newer) and `backend/node_modules`, and does not skip
//! without, like `tests/problem_catalogue.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use base64::Engine;
use serde_json::{Value, json};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use theta_server::crypto::KeyRing;
use theta_server::paging::{Cursors, DEFAULT_LIMIT, MAX_LIMIT, Part, Position, limit_of};
use theta_server::problem::Problem;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn vectors() -> Value {
    let path = repo().join("rust/crates/theta-server/tests/vectors/cursor.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The original, on `stdin` (the `--decode` direction) or without.
fn original(args: &[&str], stdin: Option<&Value>) -> Value {
    let mut child = Command::new("node")
        .arg("--experimental-strip-types")
        .arg(repo().join("rust/scripts/parity/cursor-vectors.mts"))
        .args(args)
        .current_dir(repo().join("backend"))
        .env("NODE_NO_WARNINGS", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("`node` is needed to run the original's cursor.ts");
    let mut pipe = child.stdin.take().unwrap();
    if let Some(input) = stdin {
        pipe.write_all(input.to_string().as_bytes()).unwrap();
    }
    drop(pipe);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "cursor-vectors.mts failed (is backend/node_modules installed?):\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

/// The ring a vector section was computed under.
fn ring(section: &Value) -> KeyRing {
    match section["masters"].as_object() {
        None => KeyRing::dev(b"dev-insecure-master-key-00000000"),
        Some(masters) => {
            let raw = masters
                .iter()
                .map(|(kid, key)| {
                    let key = key.as_str().unwrap();
                    format!(
                        "{kid}:{}",
                        base64::engine::general_purpose::STANDARD.encode(key)
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            KeyRing::parse(&raw, section["active"].as_str().unwrap()).unwrap()
        }
    }
}

fn parts(case: &Value) -> Vec<Part<'_>> {
    case["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|part| match part {
            Value::String(text) => Part::Text(text),
            Value::Number(number) => Part::Integer(number.as_i64().unwrap()),
            Value::Bool(flag) => Part::Flag(*flag),
            Value::Null => Part::Absent,
            other => panic!("a part that is {other}"),
        })
        .collect()
}

fn position(value: &Value) -> Position {
    Position {
        unpinned: value["unpinned"].as_bool().unwrap(),
        key: value["key"].as_str().unwrap().to_owned(),
        id: value["id"].as_i64().unwrap(),
    }
}

/// An answer of the original's `decodeCursor`, as Rust's.
fn answer(value: &Value) -> Result<Position, Problem> {
    match value.get("position") {
        Some(found) => Ok(position(found)),
        None => Err(Problem::from_code(value["problem"].as_str().unwrap()).unwrap()),
    }
}

fn sections() -> Vec<Value> {
    let all = vectors()["rings"].as_array().unwrap().clone();
    assert_eq!(all.len(), 2, "the development ring and a rotated one");
    all
}

#[test]
fn the_committed_vectors_are_what_the_original_computes() {
    assert_eq!(
        original(&[], None),
        vectors(),
        "tests/vectors/cursor.json is stale. Regenerate it (cd backend && node \
         --experimental-strip-types ../rust/scripts/parity/cursor-vectors.mts --write) and port \
         what changed."
    );
}

#[test]
fn fingerprints_are_the_originals() {
    for section in sections() {
        let keys = ring(&section);
        let cases = section["fingerprints"].as_array().unwrap();
        assert!(cases.len() >= 8);
        for case in cases {
            assert_eq!(
                Cursors::of(&keys, &parts(case)).fingerprint(),
                case["fingerprint"].as_str().unwrap(),
                "{} {}",
                section["name"],
                case["parts"]
            );
        }
    }
    // The rotated ring's active key is another key: nothing carries over.
    let [dev, rotated] = &sections()[..] else {
        unreachable!()
    };
    assert_ne!(dev["fingerprints"], rotated["fingerprints"]);
}

/// A cursor the original minted is the one Rust mints for the same row, and
/// Rust reads it back to that row.
#[test]
fn a_cursor_minted_by_the_original_is_accepted_and_minted_alike() {
    for section in sections() {
        let keys = ring(&section);
        let cases = section["cursors"].as_array().unwrap();
        assert!(cases.len() >= 24);
        for case in cases {
            let cursors = Cursors::of(&keys, &parts(case));
            let minted = case["cursor"].as_str().unwrap();
            let label = format!("{} {} {}", section["name"], case["parts"], case["position"]);
            assert_eq!(
                cursors.encode(&position(&case["position"])),
                minted,
                "{label}"
            );
            assert_eq!(
                cursors.decode(minted),
                Ok(position(&case["position"])),
                "{label}"
            );
            assert_eq!(
                answer(&case["decoded"]),
                Ok(position(&case["position"])),
                "{label}"
            );
        }
    }
}

/// A cursor for another collection or group, a broken one and a cursor from
/// before a key rotation are refused exactly where the original refuses.
#[test]
fn a_cursor_is_refused_where_the_original_refuses_it() {
    let mut refusals = 0;
    for section in sections() {
        let keys = ring(&section);
        for case in section["presented"].as_array().unwrap() {
            let expected = answer(&case["answer"]);
            assert_eq!(
                Cursors::of(&keys, &parts(case)).decode(case["cursor"].as_str().unwrap()),
                expected,
                "{} {}",
                section["name"],
                case["why"]
            );
            refusals += usize::from(expected == Err(Problem::CursorMismatch));
        }
        // Blobs the original never mints, with a signature that is good.
        let rules = json!({"parts": ["groupRules", 586247096632357_i64]});
        let cursors = Cursors::of(&keys, &parts(&rules));
        for case in section["signed"].as_array().unwrap() {
            assert_eq!(
                cursors.decode(case["cursor"].as_str().unwrap()),
                answer(&case["answer"]),
                "{} {}",
                section["name"],
                case["blob"]
            );
        }
    }
    assert!(refusals >= 28, "{refusals}");

    // After a rotation an open cursor is a mismatch: it carries no key id.
    let [dev, rotated] = &sections()[..] else {
        unreachable!()
    };
    let case = &dev["cursors"][0];
    assert_eq!(
        Cursors::of(&ring(rotated), &parts(case)).decode(case["cursor"].as_str().unwrap()),
        Err(Problem::CursorMismatch)
    );
}

#[test]
fn the_page_object_is_the_originals() {
    for section in sections() {
        let keys = ring(&section);
        for case in section["pages"].as_array().unwrap() {
            let last = (!case["last"].is_null()).then(|| position(&case["last"]));
            let page = Cursors::of(&keys, &parts(case)).page(
                u32::try_from(case["limit"].as_u64().unwrap()).unwrap(),
                case["hasMore"].as_bool().unwrap(),
                last.as_ref(),
            );
            // As text: the key order is part of the wire.
            assert_eq!(
                serde_json::to_string(&page).unwrap(),
                case["page"].as_str().unwrap(),
                "{} {case}",
                section["name"]
            );
        }
    }
    let limits = &vectors()["limits"];
    assert_eq!(limits["default"], DEFAULT_LIMIT);
    assert_eq!(limits["max"], MAX_LIMIT);
    for case in limits["of"].as_array().unwrap() {
        let raw = case["limit"].as_u64().map(|limit| limit.to_string());
        assert_eq!(limit_of(raw.as_deref()), case["answer"], "{case}");
    }
}

/// THE REVERSE: cursors Rust mints, read by the original's `decodeCursor`.
/// Positions the vectors do not hold, so nothing here is an echo of them.
#[test]
fn a_cursor_minted_by_rust_is_accepted_by_the_original() {
    let positions = [
        Position::unpinned("1", 424_627_292_136_498),
        Position::unpinned("15", 9_007_199_254_740_991),
        Position {
            unpinned: false,
            key: "2026-12-07 16:24:20.855001+00".into(),
            id: 1,
        },
        Position::unpinned("a\u{1f}b\u{1e}c\"d\\e\n\r\t\u{8}\u{c}\u{0}\u{7f}/<>&", 77),
        Position::unpinned("æøå ☃ 😀 \u{2028}\u{2029}", 3),
        Position::unpinned("", 12),
    ];
    for section in sections() {
        let keys = ring(&section);
        let collections = [
            json!({"parts": ["groupRules", 163311912076323_i64]}),
            json!({"parts": ["sessions"]}),
            json!({"parts": ["feed", "newest", null, true, -3]}),
        ];
        let mut cases = Vec::new();
        let mut expected = Vec::new();
        for collection in &collections {
            let cursors = Cursors::of(&keys, &parts(collection));
            for position in &positions {
                cases.push(
                    json!({"parts": collection["parts"], "cursor": cursors.encode(position)}),
                );
                expected.push(Ok(position.clone()));
            }
        }
        // And one of Rust's presented where it does not belong.
        let stray = Cursors::of(&keys, &parts(&collections[0])).encode(&positions[0]);
        for elsewhere in [
            json!(["groupRules", 163311912076324_i64]),
            json!(["sessions"]),
        ] {
            cases.push(json!({"parts": elsewhere, "cursor": stray}));
            expected.push(Err(Problem::CursorMismatch));
        }

        let answers = original(
            &["--decode"],
            Some(&json!({"ring": section["name"], "cases": cases})),
        );
        let answers: Vec<_> = answers.as_array().unwrap().iter().map(answer).collect();
        assert_eq!(answers, expected, "{}", section["name"]);
    }
}
