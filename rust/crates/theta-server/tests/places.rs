//! The area shapes against the original, over the WHOLE dataset: every token
//! of `backend/src/modules/places/boundaries.json` must answer the bytes the
//! original's `areaShape` answers, and a token it has no shape for must have
//! none here.
//!
//! NEEDS, and does not skip without: `node` (22 or newer). The original is
//! run as it is, by `rust/scripts/places/original-shapes.mts`.
//!
//! The route itself (status, headers, the envelope, who is asking) is proven
//! by the recording: the `t*` cases of `rust/scripts/replay/gen-inputs.mjs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;

use theta_server::places::Areas;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Tokens the original answers 404 for: the country, an unknown area of each
/// tier, a Copenhagen postnummer the dataset leaves out, keys every
/// JavaScript object has, and near misses of a real token.
const WITHOUT_A_SHAPE: &[&str] = &[
    "land:dk",
    "kommune:9999",
    "region:1080",
    "postnummer:1050",
    "constructor",
    "__proto__",
    "toString",
    "Kommune:0101",
    "kommune:0101 ",
    "kommune:101",
    "0101",
    "kommune",
];

#[test]
fn every_area_token_answers_the_originals_shape() {
    let output = Command::new("node")
        .arg("--experimental-strip-types")
        .arg(repo().join("rust/scripts/places/original-shapes.mts"))
        .args(WITHOUT_A_SHAPE)
        .current_dir(repo().join("backend"))
        .env("NODE_NO_WARNINGS", "1")
        .output()
        .expect("`node` is needed to run the original's `areaShape`");
    assert!(
        output.status.success(),
        "original-shapes.mts failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let original = String::from_utf8(output.stdout).unwrap();

    let areas = Areas::committed().unwrap();
    let mut answered = HashSet::new();
    let mut without = Vec::new();
    for line in original.lines() {
        let (token, shape) = line.split_once('\t').unwrap();
        let ours = serde_json::to_string(&areas.shape(token)).unwrap();
        // Not `assert_eq!`: a mismatch would print two outlines of up to 160 kB.
        assert!(
            ours == shape,
            "{token}: not the original's shape; first difference at byte {}",
            ours.bytes()
                .zip(shape.bytes())
                .take_while(|(a, b)| a == b)
                .count()
        );
        if shape == "null" {
            without.push(token);
        } else {
            answered.insert(token);
        }
    }

    // Both sides read the same file, so the sets of tokens are the same: a
    // token only one side knows would be a different way of reading it.
    let ours: HashSet<&str> = areas.tokens().collect();
    assert_eq!(answered, ours);
    assert_eq!(without, WITHOUT_A_SHAPE);
    // The dataset is the one this port was written against: all three tiers.
    for (tier, at_least) in [("region:", 5), ("kommune:", 98), ("postnummer:", 500)] {
        let count = ours.iter().filter(|token| token.starts_with(tier)).count();
        assert!(count >= at_least, "{count} tokens of tier {tier}");
    }
}
