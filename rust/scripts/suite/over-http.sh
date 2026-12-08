#!/usr/bin/env bash
# THE SUITE-OVER-HTTP GATE (ADR 0007): the original's own backend tests, with
# every `app.inject()` sent to a front door over HTTP, so a wired route is
# tested by the tests upstream wrote for it.
#
#   bash rust/scripts/suite/over-http.sh          # = wired
#   bash rust/scripts/suite/over-http.sh wired    # the files that ask for a wired route: the loop while porting
#   bash rust/scripts/suite/over-http.sh all      # every file listed `http` in files.tsv: what CI runs
#   bash rust/scripts/suite/over-http.sh fails    # the files listed `fails`; not a gate, says which pass now
#
# Build the front door first: (cd rust/app && cargo build --release).
#
# Which files: rust/scripts/suite/files.tsv has one row per test file of
# backend/test, and the run stops before it starts when the two disagree, so a
# test file upstream adds is noticed instead of skipped.
#
# What it starts: vitest as upstream runs it, plus THETA_SUITE_OVER_HTTP=1
# (backend/vitest.config.ts, the one gated `setupFiles` entry). Each `buildServer()` in a
# test then starts a front door of its own on the run's throwaway database
# (`theta_test_<pid>`, created and dropped by the suite as always).
#
# SUITE_KEEP_LOGS=1 keeps the run's logs (kept anyway when it fails) and says
# where.
#
# SUITE_SHARDS=n runs n vitest processes side by side, each with its own
# database (default 1 for wired and fails, 3 for all). A shard is a vitest
# process, a front door and an original: about 1 GB.
#
# The database server is the replay's (REPLAY_PGHOST, REPLAY_PGPORT, … in
# ../replay/env.sh), handed to the suite under the names it reads (TEST_PG_*).
#
# Exits non-zero when a test fails, a selected file did not run, or no request
# on a wired route was answered by Rust. With
# RUST_ANYTHING_UNIT_THETA_SERVER=original the same run goes to the original
# alone: the control, when a failure might be the harness rather than Rust.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
. "$here/../replay/env.sh"
mode="${1:-wired}"
case "$mode" in
  wired|fails) shards="${SUITE_SHARDS:-1}" ;;
  all) shards="${SUITE_SHARDS:-3}" ;;
  *) echo "usage: over-http.sh [wired|all|fails]" >&2; exit 2 ;;
esac
[ -x "$repo/rust/app/target/release/theta" ] \
  || { echo "build the front door first: (cd rust/app && cargo build --release)" >&2; exit 1; }

node "$here/suite.mjs" check
selected="$(node "$here/suite.mjs" select "$mode")"
if [ -z "$selected" ]; then
  echo "suite over HTTP ($mode): no file selected" >&2
  [ "$mode" = fails ] && exit 0
  exit 1
fi
mapfile -t files <<< "$selected"
[ "$shards" -le "${#files[@]}" ] || shards="${#files[@]}"

out="$(mktemp -d)"
pids=()
# Interrupted or cancelled: stop the shards before the logs go. Each shard is
# a process group of its own (setsid below), so the signal reaches vitest, its
# worker and the front doors; a front door told to stop stops its original.
stop_shards() {
  local pid
  for pid in "${pids[@]}"; do kill -TERM -- "-$pid" 2>/dev/null || true; done
  wait 2>/dev/null || true
}
# A failed run keeps its logs (every shard's output, the front doors' and the
# originals' stderr, the requests, vitest's JSON) and says where; a passing run
# removes them (#133), unless SUITE_KEEP_LOGS=1.
status=1
trap 'stop_shards; if [ "$status" -eq 0 ] && [ "${SUITE_KEEP_LOGS:-}" != 1 ]; then rm -rf "$out"; else echo "suite over HTTP: the logs are kept in $out"; fi' EXIT
trap 'exit 130' INT TERM
export TEST_PG_HOST="$REPLAY_PGHOST" TEST_PG_PORT="$REPLAY_PGPORT"
export TEST_PG_ADMIN_USER="$REPLAY_ADMIN_USER" TEST_PG_ADMIN_PASSWORD="$REPLAY_ADMIN_PASSWORD"
export TEST_PG_APP_USER="$REPLAY_APP_USER" TEST_PG_APP_PASSWORD="$REPLAY_APP_PASSWORD"
unset THETA_TEST_DB # each shard names its own database after its pid
export THETA_SUITE_OVER_HTTP=1
export THETA_SUITE_FRONT_DOOR_LOG="$out/front-door.log"

echo "suite over HTTP ($mode): ${#files[@]} files in $shards shard(s)"
cd "$repo/backend"
# Roles are one per database SERVER, and upstream's global-setup and
# migrations create the ones that are missing (theta_app, theta_stats_reader,
# ...) in every vitest process. On a fresh server (CI) the shards would race
# to: "duplicate key value violates unique constraint pg_authid_rolname_index".
# So the migrations run once here first, on a database that is dropped again.
if [ "$shards" -gt 1 ]; then
  SUITE_PRIME_DB="theta_test_prime_$$" node --input-type=module -e '
    import postgres from "postgres";
    import { drizzle } from "drizzle-orm/postgres-js";
    import { migrate } from "drizzle-orm/postgres-js/migrator";
    const e = process.env;
    const to = (database) => postgres({ host: e.TEST_PG_HOST, port: Number(e.TEST_PG_PORT), user: e.TEST_PG_ADMIN_USER,
      password: e.TEST_PG_ADMIN_PASSWORD, database, max: 1, onnotice: () => {} });
    const server = to("postgres");
    const [role] = await server`SELECT 1 FROM pg_roles WHERE rolname = ${e.TEST_PG_APP_USER}`;
    if (!role) await server.unsafe(`CREATE ROLE "${e.TEST_PG_APP_USER}" LOGIN PASSWORD ${"\x27" + e.TEST_PG_APP_PASSWORD.replaceAll("\x27", "\x27\x27") + "\x27"}`);
    await server.unsafe(`DROP DATABASE IF EXISTS "${e.SUITE_PRIME_DB}" WITH (FORCE)`);
    await server.unsafe(`CREATE DATABASE "${e.SUITE_PRIME_DB}"`);
    const scratch = to(e.SUITE_PRIME_DB);
    try {
      await migrate(drizzle(scratch), { migrationsFolder: "./drizzle" });
    } finally {
      await scratch.end();
      await server.unsafe(`DROP DATABASE IF EXISTS "${e.SUITE_PRIME_DB}" WITH (FORCE)`);
      await server.end();
    }
  '
fi
started=$SECONDS
for ((s = 0; s < shards; s++)); do
  shard=()
  for ((i = s; i < ${#files[@]}; i += shards)); do shard+=("${files[i]}"); done
  # Every shard's output is kept in $out for a failure; the first shard's is also shown.
  log="$out/shard$s.log"
  # What the tests sent and what the front doors passed on, per shard.
  THETA_SUITE_REQUEST_LOG="$out/requests$s.log" RUST_ANYTHING_FALLBACK_LOG="$out/fallbacks$s.log" \
  setsid pnpm exec vitest run --reporter=default --reporter=json --outputFile.json="$out/shard$s.json" \
    "${shard[@]}" > "$log" 2>&1 &
  pids+=("$!")
  if [ "$s" -eq 0 ]; then tail -n +1 -F --pid="$!" "$log" 2>/dev/null & shown=$!; fi
done
status=0
for ((s = 0; s < shards; s++)); do
  wait "${pids[s]}" || status=1
  # The first shard's live view ends before another shard's tail is shown.
  [ "$s" -eq 0 ] && { wait "$shown" 2>/dev/null || true; }
  [ "$s" -eq 0 ] || [ "$status" -eq 0 ] || { echo "--- shard $s ---"; tail -n 150 "$out/shard$s.log"; }
done
[ "$mode" = fails ] && status=0
node "$here/suite.mjs" report "$mode" "$out" || status=1
echo "suite over HTTP ($mode): $((SECONDS - started)) s"
# What the front doors said, without the line every other method on a wired
# path writes: on a failure, the reason a wired request fell back is here.
if [ "$status" -ne 0 ] && [ -s "$out/front-door.log" ]; then
  echo "--- the front doors' last lines ---"
  grep -av "no wired operation for this method" "$out/front-door.log" | tail -n 20 || true
fi
exit "$status"
