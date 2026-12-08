//! The two files theta-web takes from next-app are what next-app has NOW:
//! the words (`src/messages.json`, `rust/scripts/web/messages.mjs`) and the
//! colour tokens (`public/css/tokens.css`, `rust/scripts/web/tokens.mjs`).
//! Each script is run and its output compared with the committed file, so a
//! changed sentence or a retuned colour upstream fails here and says how to
//! regenerate.
//!
//! NEEDS `node` and `next-app/node_modules` (the messages are compiled with
//! next-app's own TypeScript).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::Command;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn generated(script: &str) -> String {
    let output = Command::new("node")
        .arg(repo().join(script))
        .output()
        .expect("`node` is needed to read next-app");
    assert!(
        output.status.success(),
        "{script} failed (is next-app/node_modules installed?):\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn committed(path: &str) -> String {
    std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn the_words_are_next_apps() {
    assert!(
        generated("rust/scripts/web/messages.mjs") == committed("src/messages.json"),
        "src/messages.json is not what next-app has now: node rust/scripts/web/messages.mjs --write, \
         and port any function message that changed (src/text.rs)"
    );
}

#[test]
fn the_colours_are_next_apps() {
    assert!(
        generated("rust/scripts/web/tokens.mjs") == committed("public/css/tokens.css"),
        "public/css/tokens.css is not next-app's tokens now: node rust/scripts/web/tokens.mjs --write"
    );
}
