#!/usr/bin/env bash
# `app record/replay --db-reset`: a known database before every server start.
set -euo pipefail
. "$(cd "$(dirname "$0")" && pwd)/env.sh"
replay_psql postgres \
  -c "DROP DATABASE IF EXISTS $REPLAY_DB WITH (FORCE)" \
  -c "CREATE DATABASE $REPLAY_DB TEMPLATE $REPLAY_TEMPLATE_DB"
