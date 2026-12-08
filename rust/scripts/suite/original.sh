#!/usr/bin/env bash
# Start the ORIGINAL for its own test suite sent over HTTP (ADR 0007).
#
# The front door runs this instead of replay/original.sh when
# THETA_SUITE_OVER_HTTP is set. It changes nothing a test set up: the
# environment is the vitest worker's at the moment the test called
# `buildServer()` (the database of this run, NODE_ENV=test, the test key ring,
# whatever the test put in `process.env` first), handed down through the
# front door, which adds PORT.
#
#   THETA_JOBS=off   `buildServer()` in-process never opens pg-boss; src/index.ts
#                    would, with its default (`all`), and start working queues
#                    and cron jobs against the test's rows.
#   HOST=127.0.0.1   the original's default, said out loud.
#   LOG_LEVEL        `silent` (the suite's default, vitest.config.ts) becomes
#                    `error`: the original's log is its stderr, which no test
#                    reads over HTTP, and it is how a boot that failed (exit 1,
#                    "failed to start") says why in the front door's log (#133).
#   stdout -> stderr the log is written to stdout, which the harness does not
#                    keep (test/fork-over-http/app.ts keeps the front door's
#                    stderr, and the original inherits both).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
export THETA_JOBS=off HOST=127.0.0.1
[ "${LOG_LEVEL:-silent}" = silent ] && export LOG_LEVEL=error
cd "$repo/backend"
exec node --experimental-strip-types src/index.ts >&2
