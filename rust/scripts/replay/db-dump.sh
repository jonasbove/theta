#!/usr/bin/env bash
# `app record/replay --db-dump`: the database's state after a request, small
# enough to store per case and stable enough to compare.
#
# Per table of the `public`, `stats` and `shared_state` schemas: the row count and an md5 (written `md5 <hex>` with no `=`, so a secret scanner does not read `…_keys` as a key assignment) over
# its rows in a fixed order; then only the lines that DIFFER from the
# snapshot's own (fixtures/snapshot-dump.txt) are printed, so a case's file
# reads as "what this run of requests has changed so far", and a read that
# changed nothing prints `unchanged`. `--full` prints every line. A timestamp later than the snapshot is written as
# "<after-snapshot>" first, so "this request stamped last_seen_at" compares
# equal run to run while "it stamped nothing" does not. A table that gained
# rows with random ids hashes differently on every run; the recorder turns
# that line into a wildcard and still compares the count beside it.
#
# NOT COVERED: the `pgboss` schema. Its rows move on the worker's clock, not
# on the request's, so they are compared through what the jobs DO (mail, push)
# in the recorded effects instead.
# Nor `group_ranks` and `news_items`, which the worker rewrites by the clock
# (db-dump.sql says when); no request writes either.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
. "$here/env.sh"
fx="$here/../../app-cases/fixtures"
full="$(replay_psql "${REPLAY_DUMP_DB:-$REPLAY_DB}" -At -v cutoff="$(cat "$fx/snapshot-cutoff.txt")" -f "$here/db-dump.sql")"
if [ "${1:-}" = "--full" ]; then
  printf '%s\n' "$full"
else
  printf '%s\n' "$full" | grep -vxFf "$fx/snapshot-dump.txt" || echo unchanged
fi
