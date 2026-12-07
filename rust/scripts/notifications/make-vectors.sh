#!/usr/bin/env bash
# Recomputes the files the notification catalogue is held to from the ORIGINAL
# (issue #21):
#
#   rust/crates/theta-server/tests/notification_catalogue/catalogue.json
#   rust/crates/theta-server/tests/notification_catalogue/vectors.jsonl
#
# One command, no arguments. Rerun it when upstream changes the registry, the
# renderer, its wording or anything else `catalogue.json` holds a hash of
# (`cargo test -p theta-server --test notification_catalogue` says so), or
# when corpus/ changes; then run that test.
#
# Needs backend/node_modules. No database: the renderer is pure.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
out="${NOTIFICATION_VECTORS_OUT:-$here/../../crates/theta-server/tests/notification_catalogue}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

cd "$here/../../../backend"
# The original's config insists on a database URL at import; nothing connects.
export DATABASE_URL="${DATABASE_URL:-postgres://theta_app:theta_app@127.0.0.1:5432/theta_replay_template}" NODE_ENV=development
# The dates are formatted for Europe/Copenhagen whatever the machine's zone is.
node --experimental-strip-types --no-warnings "$here/make-vectors.mts" "$out"
