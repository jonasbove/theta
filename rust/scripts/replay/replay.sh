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
trap 'rm -f "$json"' EXIT
cd "$repo"
status=0
# The cases name their sessions (#134): the tokens are in the files only
# while the replay runs. The front door's port from THETA_PORT_RANGE when it
# is set (#133); the front door takes the original's from the same range.
port="$(node "$here/free-port.mjs")"
bash "$here/sessions.sh" run -- \
  rust-anything app replay "$recording" --json --build "$build" ${port:+--port "$port"} > "$json" || status=$?
node "$here/routes-report.mjs" "$mode" "$json" || status=$?
exit "$status"
