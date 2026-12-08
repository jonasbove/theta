#!/usr/bin/env bash
# Rebuild the replay snapshot from scratch: Drizzle migrations, the local seed,
# the personas and rows the seed lacks (widen-snapshot.mts), then the sessions
# and document folders (make-fixtures.mts); and dump its DATA to
# rust/app-cases/fixtures/.
#
# RARELY RUN, and always followed by a new recording (record.sh): the seed
# draws random public ids, so a new snapshot invalidates every recorded case.
# Day to day, and in CI, setup-template.sh loads the committed dump instead.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
. "$here/env.sh"
tpl="$REPLAY_TEMPLATE_DB"

replay_psql postgres -c "DROP DATABASE IF EXISTS $tpl WITH (FORCE)" -c "CREATE DATABASE $tpl"
cd "$repo/backend"
export DATABASE_ADMIN_URL="$(replay_admin_url "$tpl")" DATABASE_URL="$(replay_app_url "$tpl")"
export NODE_ENV=development HOST=127.0.0.1 THETA_JOBS=off THETA_EMAILS_ENABLED=0
node --experimental-strip-types src/db/migrate.ts >/dev/null
node --experimental-strip-types tools/seed-local/main.ts >/dev/null
# The limiter is per-process memory and this step signs in and writes in a burst.
RATE_LIMIT_ENABLED=0 node --experimental-strip-types "$here/widen-snapshot.mts" >/dev/null
node --experimental-strip-types "$here/make-fixtures.mts" | replay_psql "$tpl"
# The tokens of the sessions just made, for the cases' placeholders (#134):
# gitignored; only their hashes are in the snapshot.
node "$here/sessions.mjs" mint

out="$repo/rust/app-cases/fixtures/seed-data.sql"
{
  echo "-- The replay snapshot's DATA: backend/tools/seed-local plus"
  echo "-- rust/scripts/replay/make-fixtures.mts, dumped by make-snapshot.sh."
  echo "-- Made-up people and groups only; the password hashes are of the public"
  echo "-- seed password and the session hashes are under the published dev key."
  echo "-- Generated; do not edit. Loaded by setup-template.sh after db:migrate."
  PGPASSWORD="$REPLAY_ADMIN_PASSWORD" pg_dump -h "$REPLAY_PGHOST" -p "$REPLAY_PGPORT" -U "$REPLAY_ADMIN_USER" \
    --data-only --schema=public --schema=stats --column-inserts --rows-per-insert=200 \
    --no-owner --no-privileges "$tpl" 2>/dev/null \
    | grep -v -e '^-- Dumped' -e '^\\restrict' -e '^\\unrestrict' -e '^SET transaction_timeout'
} > "$out"
replay_psql "$tpl" -At -c "select to_char(now() at time zone 'utc','YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')" > "$repo/rust/app-cases/fixtures/snapshot-cutoff.txt"
REPLAY_DUMP_DB="$tpl" bash "$here/db-dump.sh" --full > "$repo/rust/app-cases/fixtures/snapshot-dump.txt"
echo "wrote $out ($(wc -c < "$out") bytes)"
