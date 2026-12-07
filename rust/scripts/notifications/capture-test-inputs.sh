#!/usr/bin/env bash
# Records every call the original's own tests make to its notification
# renderer into corpus/original-tests.jsonl (sorted, de-duplicated), so the
# vector corpus holds their inputs mechanically instead of by transcription.
#
# Needs a Postgres the backend's suite may create a throwaway database in
# (TEST_PG_PORT defaults to REPLAY_PGPORT). Most of the files create users and
# groups, whose ids are random, so a rerun changes those lines: rerun this only
# when the original's tests change, then run make-vectors.sh.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$here/../replay/env.sh"
export TEST_PG_HOST="${TEST_PG_HOST:-$REPLAY_PGHOST}" TEST_PG_PORT="${TEST_PG_PORT:-$REPLAY_PGPORT}"

capture="$(mktemp)"
export NOTIFICATION_CAPTURE_FILE="$capture"

cd "$here/../../../backend"
# vitest resolves a config's and a setup file's imports from where they live,
# so both are copied next to the backend's node_modules for the run. The
# config is the body renderer's: it adds the `capture-setup.mts` beside it.
run=.notification-capture
trap 'rm -rf "$capture" "$run"' EXIT
mkdir -p "$run"
cp "$here/../body/capture.vitest.config.mts" "$here/capture-setup.mts" "$run/"
# The four files the ticket names (issue #21), and the three others that call
# the renderer.
pnpm exec vitest run --config "$run/capture.vitest.config.mts" \
  test/notification-policy.test.ts test/notification-producers.test.ts \
  test/i18n-delivery.test.ts test/i18n-delivery-labels.test.ts \
  test/api-v1-notifications.test.ts test/api-v1-event-series.test.ts \
  test/event-attendance-notifications.test.ts

LC_ALL=C sort -u "$capture" > "$here/corpus/original-tests.jsonl"
echo "captured $(wc -l < "$here/corpus/original-tests.jsonl") distinct calls"
