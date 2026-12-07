#!/usr/bin/env bash
# `app record/replay --db-reset`: a known database before every server start.
set -euo pipefail
. "$(cd "$(dirname "$0")" && pwd)/env.sh"
# This DROPs a database by a name from the environment. Refuse any name that
# is not plainly a replay database (backend/CONVENTIONS.md has the same rule
# for the test suite's databases).
case "$REPLAY_DB" in
  theta_replay | theta_replay_[a-z0-9_]*) ;;
  *) echo "db-reset: refusing to drop '$REPLAY_DB' (not a theta_replay database)" >&2; exit 2 ;;
esac
case "$REPLAY_DB" in "$REPLAY_TEMPLATE_DB") echo "db-reset: REPLAY_DB is the template" >&2; exit 2 ;; esac
replay_psql postgres \
  -c "DROP DATABASE IF EXISTS $REPLAY_DB WITH (FORCE)" \
  -c "CREATE DATABASE $REPLAY_DB TEMPLATE $REPLAY_TEMPLATE_DB"
