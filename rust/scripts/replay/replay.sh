#!/usr/bin/env bash
# THE REPLAY GATE: one recording through the front door, and who answered what.
#
#   bash rust/scripts/replay/replay.sh reads
#   bash rust/scripts/replay/replay.sh writes
#
# Runs the same `rust-anything app replay … --build front-door.sh` as before
# (it writes `replay-report.md`), asks it for the machine-readable report too,
# and turns that into `replay-routes.md` beside it: the routes Rust answered
# and the routes that fell back (routes-report.mjs). Build the front door
# first: (cd rust/app && cargo build --release).
#
# Exits non-zero when a case does not match, like the replay itself.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../.." && cd .. && pwd)"
mode="${1:-}"
case "$mode" in
  reads) recording=.; build="bash rust/scripts/replay/front-door.sh reads" ;;
  writes) recording=rust/writes; build="bash ../scripts/replay/front-door.sh writes" ;;
  *) echo "usage: replay.sh reads|writes" >&2; exit 2 ;;
esac
json="$(mktemp)"
cd "$repo"
# The cases name their sessions (#134): the tokens are in the files only
# while the replay runs (sessions.sh).
node "$here/sessions.mjs" hide >/dev/null
trap 'rm -f "$json"; node "$here/sessions.mjs" hide >/dev/null' EXIT
node "$here/sessions.mjs" show >/dev/null
status=0
rust-anything app replay "$recording" --json --build "$build" > "$json" || status=$?
node "$here/routes-report.mjs" "$mode" "$json" || status=$?
exit "$status"
