#!/usr/bin/env bash
# THE CANARY: the original replayed against its own recording (must be 100%).
#
#   bash rust/scripts/replay/canary.sh reads
#   bash rust/scripts/replay/canary.sh writes
#
# `rust-anything app replay` under sessions.sh (the cases name their sessions,
# #134), with the server's port taken from THETA_PORT_RANGE when it is set
# (#133; free-port.mjs), so that worktrees running at once on one machine never
# pick the same one. Unset, rust-anything picks it, as in CI.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
case "${1:-}" in
  reads) recording=. ;;
  writes) recording=rust/writes ;;
  *) echo "usage: canary.sh reads|writes" >&2; exit 2 ;;
esac
cd "$repo"
port="$(node "$here/free-port.mjs")"
exec bash "$here/sessions.sh" run -- rust-anything app replay "$recording" ${port:+--port "$port"}
