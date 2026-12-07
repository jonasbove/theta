#!/usr/bin/env bash
# THE ONE WAY TO (RE-)RECORD the original. Everything `app replay` needs
# afterwards is saved in rust/app-cases/rust-anything.json by this command.
#
#   rust/scripts/replay/setup-template.sh    # once
#   rust/scripts/replay/record.sh [reads|writes]     # default: both
#
# Then replay the original against its own recording (must be 100%) before
# trusting it: `rust-anything app replay .`
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
cd "$repo"
node rust/scripts/replay/gen-inputs.mjs
# --no-traps: the recorder derives traps from EVERY case, which multiplies
# ~930 requests; the edge cases that matter are written out in gen-inputs.mjs.
# The first two normalizers cover /health, whose body is a stopwatch.
common=(--http --no-traps --ready "GET /health" --timeout 60
  --normalize 'latency="database_latency_ms":[0-9.e-]+'
  --normalize 'uptime="uptime_s":[0-9]+'
  # Values that differ on every run but can coincide between the recorder's
  # two runs, which would freeze one run's value into the case: the request
  # id, a media URL's signature (its expiry is rounded to the hour) and the
  # session list's own last-seen stamp (`null` still differs from a time).
  --normalize 'request_id="requestId":"req_[A-Za-z0-9_-]+"'
  --normalize 'signed_url=exp=[0-9]+&sig=k[0-9]+\.[A-Za-z0-9_-]+'
  --normalize 'last_seen="lastSeenAt":"[0-9T:.Z-]+"'
  --name theta)

what="${1:-all}"

if [ "$what" != writes ]; then
# 1. READS, in the repository's own rust/app-cases: what the front door is
#    wired against. No job queue, so nothing moves except by a request.
rust-anything app record . "${common[@]}" \
  --inputs rust/app-cases/inputs.jsonl \
  --db-reset "bash rust/scripts/replay/db-reset.sh" \
  --db-dump "bash rust/scripts/replay/db-dump.sh" \
  -- bash rust/scripts/replay/original.sh reads
fi
[ "$what" = reads ] && exit 0

# 2. WRITES, in rust/writes (a second case folder; the recorder keeps one per
#    root). Mail and push leave through pg-boss, which polls every 2 s, so
#    each request is followed by a pause long enough for its jobs to run;
#    that pause is why the writes are not in the big recording.
#    `--normalize timestamps`: a write answers with the time it happened. The
#    recorder only wildcards what differed between its two runs, which are a
#    minute apart, so the date and hour would be frozen into the case and the
#    recording would stop replaying at the top of the hour (it did, in CI).
#    A successful sign-in answers with a new session: its token is in the
#    cookie and (without `Origin`) in the body, and the cookie's expiry is a
#    year from now, in a date format `timestamps` does not know. Left alone,
#    the day would be frozen into the case and the token beside it refused.
rust-anything app record rust/writes "${common[@]}" --pace 3000 --normalize timestamps \
  --normalize 'session_cookie=_t=k[0-9]+\.[A-Za-z0-9_-]+' \
  --normalize 'session_token="token":"k[0-9]+\.[A-Za-z0-9_-]+"' \
  --normalize 'cookie_expiry=Expires=[^;"]+' \
  --inputs rust/writes/inputs.jsonl \
  --effects http,smtp --effect-env THETA_EXPO_PUSH_URL=http-url \
  --db-reset "bash db-reset.sh" --db-dump "bash db-dump.sh" \
  -- bash original.sh
