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
