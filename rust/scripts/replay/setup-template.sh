#!/usr/bin/env bash
# Build the replay TEMPLATE database: the schema from Drizzle (the only
# migration owner), the data from the committed snapshot. db-reset.sh then
# clones it before every server start, which takes a fraction of a second.
#
# Run once per machine/CI job, and again after pulling new migrations.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
. "$here/env.sh"
tpl="$REPLAY_TEMPLATE_DB"

replay_psql postgres -c "DROP DATABASE IF EXISTS $tpl WITH (FORCE)" -c "CREATE DATABASE $tpl"
( cd "$repo/backend"
  DATABASE_ADMIN_URL="$(replay_admin_url "$tpl")" DATABASE_URL="$(replay_app_url "$tpl")" \
  NODE_ENV=development HOST=127.0.0.1 \
    node --experimental-strip-types src/db/migrate.ts >/dev/null )

# Migrations insert a few reference rows of their own; the snapshot already
# holds them, so empty every table first. `session_replication_role=replica`
# switches the FK and audit triggers off for the load: the dump is a
# consistent state, and its tables reference each other in circles.
{
  echo "SET session_replication_role = replica;"
  replay_psql "$tpl" -At -c "select format('TRUNCATE %I.%I CASCADE;', schemaname, tablename)
     from pg_tables where schemaname in ('public','stats') order by 1"
  cat "$repo/rust/app-cases/fixtures/seed-data.sql"
} | replay_psql "$tpl" >/dev/null
replay_psql "$tpl" -c "ANALYZE" 
# The rebuilt template must BE the snapshot: if a new migration changed what
# the loaded rows look like, every recorded case is suspect, so say so here.
if ! REPLAY_DUMP_DB="$tpl" bash "$here/db-dump.sh" --full | cmp -s - "$repo/rust/app-cases/fixtures/snapshot-dump.txt"; then
  echo "template $tpl does not match rust/app-cases/fixtures/snapshot-dump.txt" >&2
  echo "(a migration changed the data? rebuild with make-snapshot.sh and record again)" >&2
  exit 1
fi
echo "template $tpl ready: $(replay_psql "$tpl" -At -c 'select count(*) from users') users, $(replay_psql "$tpl" -At -c 'select count(*) from sessions') sessions"
