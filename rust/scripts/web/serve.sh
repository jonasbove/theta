#!/usr/bin/env bash
# THE FRONT DOOR WITH THE WEB PAGES, on a clone of the replay snapshot: what
# the frontend gates (rust/scripts/web/e2e.sh) run against, and a dev server.
#
#   PORT=4100 rust/scripts/web/serve.sh            # front door + original, pages on
#   WEB_DB=theta_web_e2e   the database to clone the template into (default)
#
# Its own database, never `theta_replay`: a replay or a recording may be
# running there. DIOXUS_PUBLIC_PATH is the bundle `build.sh` made; the
# front door serves the pages only when it is set.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
. "$repo/rust/scripts/replay/env.sh"
export REPLAY_DB="${WEB_DB:-theta_web_e2e}"
db="$REPLAY_DB"
PGPASSWORD="$REPLAY_ADMIN_PASSWORD" psql -q -h "$REPLAY_PGHOST" -p "$REPLAY_PGPORT" -U "$REPLAY_ADMIN_USER" -d postgres \
  -c "DROP DATABASE IF EXISTS $db WITH (FORCE)" -c "CREATE DATABASE $db TEMPLATE ${REPLAY_TEMPLATE_DB:-theta_replay_template}" >/dev/null
export DIOXUS_PUBLIC_PATH="${DIOXUS_PUBLIC_PATH:-$repo/rust/target/dx/theta-web/release/web/public}"
[ -f "$DIOXUS_PUBLIC_PATH/index.html" ] || { echo "web/serve.sh: build the bundle first (rust/scripts/web/build.sh)" >&2; exit 1; }
exec bash "$repo/rust/scripts/replay/front-door.sh" reads
