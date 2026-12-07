# Shared settings for the replay harness (sourced, not executed).
#
# The recording runs against its own database, never the dev one, so a replay
# cannot be skewed by whatever a developer did in `theta_stage`. Everything
# here is the public local-dev default from docker-compose.yml and
# backend/.env.example; nothing is a secret. Override any of them from the
# environment (CI does, for its service container).
: "${REPLAY_PGHOST:=127.0.0.1}"
: "${REPLAY_PGPORT:=5432}"
: "${REPLAY_ADMIN_USER:=theta}"
: "${REPLAY_ADMIN_PASSWORD:=theta}"
: "${REPLAY_APP_USER:=theta_app}"
: "${REPLAY_APP_PASSWORD:=theta_app}"
: "${REPLAY_DB:=theta_replay}"
: "${REPLAY_TEMPLATE_DB:=theta_replay_template}"
export REPLAY_PGHOST REPLAY_PGPORT REPLAY_ADMIN_USER REPLAY_ADMIN_PASSWORD \
  REPLAY_APP_USER REPLAY_APP_PASSWORD REPLAY_DB REPLAY_TEMPLATE_DB

replay_admin_url() { # $1 = database
  printf 'postgres://%s:%s@%s:%s/%s' "$REPLAY_ADMIN_USER" "$REPLAY_ADMIN_PASSWORD" "$REPLAY_PGHOST" "$REPLAY_PGPORT" "$1"
}
replay_app_url() { # $1 = database
  printf 'postgres://%s:%s@%s:%s/%s' "$REPLAY_APP_USER" "$REPLAY_APP_PASSWORD" "$REPLAY_PGHOST" "$REPLAY_PGPORT" "$1"
}
# psql as the superuser, quiet, stop on the first error.
replay_psql() { # $1 = database, rest = psql args
  local db="$1"; shift
  PGPASSWORD="$REPLAY_ADMIN_PASSWORD" psql -X -q -v ON_ERROR_STOP=1 \
    -h "$REPLAY_PGHOST" -p "$REPLAY_PGPORT" -U "$REPLAY_ADMIN_USER" -d "$db" "$@"
}

# What the original AND the Rust side must be started with, so the two cannot
# disagree: both read these names (backend/src/config.ts,
# rust/crates/theta-server/src/config.rs). original.sh and front-door.sh call
# this; nothing else sets them.
#
#   THETA_SHARED_STATE=postgres    the limiter's counters and the session
#                                  cache's invalidation are shared through
#                                  Postgres (ADR 0006); without it the original
#                                  keeps both in its own memory, as upstream.
#   RATE_LIMIT_WINDOW_MS, an hour  longer than any recording, so a counter
#                                  never starts over mid-run and
#                                  `x-ratelimit-remaining` depends on the order
#                                  of the requests alone.
#   RATE_LIMIT_MAX                 reads: far above what any one key sends, so
#                                  adding cases never turns a recorded answer
#                                  into a 429. writes: 20, so the `w50` cases
#                                  can run one key out of allowance in two dozen
#                                  requests (gen-inputs.mjs checks that no
#                                  other key gets near it).
#   THETA_SESSION_CACHE_TTL_MS, a  the longest the original allows, so a read
#   minute                         three paced requests after a sign-out is
#                                  still inside it: answered right only if the
#                                  sign-out reached the other process's cache.
replay_shared_settings() { # $1 = reads|writes
  export THETA_SHARED_STATE=postgres
  export RATE_LIMIT_ENABLED=1 RATE_LIMIT_WINDOW_MS=3600000
  export THETA_SESSION_CACHE_TTL_MS=60000
  case "$1" in
    writes) export RATE_LIMIT_MAX=20 ;;
    *) export RATE_LIMIT_MAX=100000 ;;
  esac
}
