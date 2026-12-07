#!/usr/bin/env bash
# Start the FRONT DOOR (rust/app) the way the replay needs it: the Rust
# process that owns the port, answers the wired routes itself and proxies the
# rest to the original, which it starts as a child (original.sh).
#
#   rust-anything app replay . --build "bash rust/scripts/replay/front-door.sh reads"
#   rust-anything app replay rust/writes --build "bash ../scripts/replay/front-door.sh writes"
#
# The Rust side reads the same settings as the original, from the same names:
# the UNPRIVILEGED database URL and the key ring (here the published dev ring,
# which both refuse outside NODE_ENV=development on a loopback HOST).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
. "$here/env.sh"
export THETA_REPLAY_MODE="${1:-reads}"
export DATABASE_URL="$(replay_app_url "$REPLAY_DB")"
export NODE_ENV=development HOST=127.0.0.1
replay_shared_settings "$THETA_REPLAY_MODE"
bin="$repo/rust/app/target/release/theta"
[ -x "$bin" ] || { echo "build the front door first: (cd rust/app && cargo build --release)" >&2; exit 1; }
exec "$bin"
