#!/usr/bin/env bash
# Start the ORIGINAL Fastify server the way the recording needs it. This is
# the command `app record` saves and `app replay` (and the front door) rerun.
#
# Every setting that differs from backend/.env.example is here for
# determinism, and each one is a behaviour the recording therefore does NOT
# cover (they have their own rows in PARITY.md):
#   the limiter and the session   ON, and shared with the Rust side through
#   cache                         Postgres: `replay_shared_settings` in env.sh
#                                 has the values and why. What stays out of
#                                 the comparison is the limiter's clock: the
#                                 seconds in `x-ratelimit-reset`, `retry-after`
#                                 and the 429's body (record.sh).
#   mail over SMTP, mail enabled   so the recorder's SMTP sink sees every mail.
#   uploads in a temp dir          nothing is written into the checkout.
#
#   original.sh reads    no job queue (THETA_JOBS=off): a read enqueues
#                        nothing, and the worker's boot and cron jobs would
#                        otherwise write rows on the wall clock's schedule.
#   original.sh writes   the queue on, so mail and push leave the process,
#                        but no cron schedule (THETA_JOBS_CRON=off, #126): a
#                        digest, reminder or purge that fired during the run
#                        made its effects depend on the time of day.
set -euo pipefail
# THETA_REPLAY_MODE wins over the argument: the front door starts the original
# with the command the READS recording saved, also when it replays the writes.
mode="${THETA_REPLAY_MODE:-${1:-reads}}"
case "$mode" in
  reads) export THETA_JOBS=off ;;
  writes) export THETA_JOBS=all THETA_JOBS_CRON=off ;;
  *) echo "usage: original.sh reads|writes" >&2; exit 2 ;;
esac
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
. "$here/env.sh"
export DATABASE_URL="$(replay_app_url "$REPLAY_DB")"
export DATABASE_ADMIN_URL="$(replay_admin_url "$REPLAY_DB")"
export NODE_ENV=development HOST=127.0.0.1 LOG_LEVEL=warn COOKIE_SECURE=0
replay_shared_settings "$mode"
export THETA_EMAILS_ENABLED=1 THETA_MAIL_TRANSPORT=auto SMTP_SECURE=0 SMTP_REQUIRE_TLS=0
export UPLOADS_DRIVER=local UPLOADS_LOCAL_ROOT="${TMPDIR:-/tmp}/theta-replay-uploads"
cd "$repo/backend"
exec node --experimental-strip-types src/index.ts
