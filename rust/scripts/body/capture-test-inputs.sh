#!/usr/bin/env bash
# Records every call the original's own renderer tests make into
# corpus/original-tests.jsonl (sorted, de-duplicated), so the vector corpus
# holds their inputs mechanically instead of by transcription.
#
# Needs a Postgres the backend's suite may create a throwaway database in
# (TEST_PG_PORT defaults to REPLAY_PGPORT). Two of the files create users, whose
# ids are random, so a rerun changes those lines: rerun this only when the
# original's tests change, then run make-vectors.sh.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$here/../replay/env.sh"
export TEST_PG_HOST="${TEST_PG_HOST:-$REPLAY_PGHOST}" TEST_PG_PORT="${TEST_PG_PORT:-$REPLAY_PGPORT}"

capture="$(mktemp)"
export BODY_CAPTURE_FILE="$capture"

cd "$here/../../../backend"
# vitest resolves a config's and a setup file's imports from where they live,
# so both are copied next to the backend's node_modules for the run.
run=.body-capture
trap 'rm -rf "$capture" "$run"' EXIT
mkdir -p "$run"
cp "$here/capture.vitest.config.mts" "$here/capture-setup.mts" "$run/"
# The seven files the ticket names (issue #19).
pnpm exec vitest run --config "$run/capture.vitest.config.mts" \
  test/markdown.test.ts test/body-blocks.test.ts test/body-blocks-writes.test.ts \
  test/glued-mentions.test.ts test/excerpt-mention-cut.test.ts test/excerpt-surrogate.test.ts \
  test/alt-text-twin.test.ts

LC_ALL=C sort -u "$capture" > "$here/corpus/original-tests.jsonl"
echo "captured $(wc -l < "$here/corpus/original-tests.jsonl") distinct calls"
