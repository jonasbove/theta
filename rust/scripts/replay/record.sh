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
# The cases name their sessions (`${session:mette}`, #134); the recorder needs
# the tokens in its inputs, and writes them into the cases it makes. Show
# them for the recording and hide them all again however it ends.
node rust/scripts/replay/sessions.mjs hide >/dev/null
trap 'node rust/scripts/replay/sessions.mjs hide >/dev/null' EXIT
node rust/scripts/replay/sessions.mjs show >/dev/null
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
  # The request limiter's clock: how many seconds are left of the window, in
  # the 429's sentence (three languages) and its `retryAfter`. The same number
  # in the HEADERS is beyond a normalizer; see `forget_the_limiters_clock`.
  --normalize 'retry_after="retryAfter":[0-9]+'
  --normalize 'retry_sentence=(igen om|again in|Sekundit) [0-9.]+'
  --name theta)

# `x-ratelimit-reset` and `retry-after` are the seconds left of the limiter's
# window when the request arrived. The recorder wildcards a header only when
# its two runs differ, and here they usually agree to the second, which froze
# one run's clock into the case (the canary then failed whenever a replay ran
# a second slower). `--normalize` rewrites bodies, not headers, so this writes
# the recorder's own wildcard for those two headers in every case: replay
# still requires the header, with any value. The values are pinned by tests
# instead (backend/test/fork-shared-state.test.ts and the `shared_state`
# tests of theta-server).
forget_the_limiters_clock() { # $1 = a recording's http/ folder
  find "$1" -name '*.toml' -exec \
    sed -i -E 's/^(x-ratelimit-reset|retry-after) = "[^"]*"$/\1 = "[..]"/' {} +
  # What the recording is for: without these it proves nothing about #9.
  grep -q '^x-ratelimit-remaining = ' "$1"/*.toml \
    || { echo "record.sh: no case in $1 carries the limiter's headers (is it on? env.sh)" >&2; exit 1; }
}

# THE SERVER'S PORT (#133): from THETA_PORT_RANGE when it is set (free-port.mjs),
# so that worktrees recording or replaying at once never pick the same one;
# unset, rust-anything picks it, as in CI. `record --port` saves the port with
# the cases, where it would pin every later replay to this worktree's range, so
# it is taken out of rust-anything.json again after each recording.
port() { node rust/scripts/replay/free-port.mjs; }
forget_the_port() { # $1 = a recording's rust-anything.json
  node -e '
    const fs = require("fs"); const file = process.argv[1];
    const saved = JSON.parse(fs.readFileSync(file, "utf8"));
    if (saved.http) delete saved.http.port;
    fs.writeFileSync(file, JSON.stringify(saved, null, 2) + "\n");' "$1"
}

what="${1:-all}"

if [ "$what" != writes ]; then
# 1. READS, in the repository's own rust/app-cases: what the front door is
#    wired against. No job queue, so nothing moves except by a request.
#    THE CALENDAR (#100). The snapshot's rows carry the day they were seeded
#    (2026-12-07), and parts of two answers are counted back from TODAY in
#    SQL (`now()` in `app_admin_stat_activity`, the three
#    `app_admin_stat_top_*` and `app_group_stat_activity`/`_totals`), so
#    the recorded day was frozen into the case and the original stopped
#    answering its own recording the next morning. Each of these replaces
#    exactly the windowed part of one route's body, and nothing else in any
#    other body (checked against every case):
#    - the staff statistics' 30-day `activity` series (`GET /admin/stats`);
#    - its three 7-day `mostActive*` lists. A post's excerpt may hold a `]`, so
#      the list is read string by string;
#    - a group's 12-month `activity` series (`GET /groups/{ref}/stats`);
#    - and its `activeMembers`, the members who posted in the last 30 days.
#    The windows themselves are proven by the slices' own tests: #47 for the
#    staff statistics, #32 for a group's. The event list is not normalized:
#    `gen-inputs.mjs` asks it for a fixed `from`/`to` around the committed
#    snapshot's events, which the route answers without the clock; the check
#    after the recording fails if a new snapshot moves them out of it.
p="$(port)"
rust-anything app record . "${common[@]}" ${p:+--port "$p"} \
  --normalize 'admin_activity="activity":\[(\{"date":"[0-9]{4}-[0-9]{2}-[0-9]{2}","userCount":[0-9]+,"postCount":[0-9]+,"commentCount":[0-9]+,"eventCount":[0-9]+\},?)+\]' \
  --normalize 'admin_top="mostActive(Groups|Users|Posts)":\[([^\]"]|"([^"\\]|\\.)*")*\]' \
  --normalize 'group_activity="activity":\[(\{"date":"[0-9]{4}-[0-9]{2}-01","posts":[0-9]+,"comments":[0-9]+\},?)+\]' \
  --normalize 'group_active="activeMembers":[0-9]+' \
  --inputs rust/app-cases/inputs.jsonl \
  --db-reset "bash rust/scripts/replay/db-reset.sh" \
  --db-dump "bash rust/scripts/replay/db-dump.sh" \
  -- bash rust/scripts/replay/original.sh reads
forget_the_limiters_clock rust/app-cases/http
forget_the_port rust/app-cases/rust-anything.json
grep -q '"startsAt"' rust/app-cases/http/r026-events-anon.body \
  || { echo "record.sh: the event list is empty; move its from/to in gen-inputs.mjs to the snapshot's events (#100)" >&2; exit 1; }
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
p="$(port)"
rust-anything app record rust/writes "${common[@]}" ${p:+--port "$p"} --pace 3000 --normalize timestamps \
  --normalize 'session_cookie=_t=k[0-9]+\.[A-Za-z0-9_-]+' \
  --normalize 'session_token="token":"k[0-9]+\.[A-Za-z0-9_-]+"' \
  --normalize 'cookie_expiry=Expires=[^;"]+' \
  --inputs rust/writes/inputs.jsonl \
  --effects http,smtp --effect-env THETA_EXPO_PUSH_URL=http-url \
  --db-reset "bash db-reset.sh" --db-dump "bash db-dump.sh" \
  -- bash original.sh
forget_the_limiters_clock rust/writes/rust/app-cases/http
forget_the_port rust/writes/rust/app-cases/rust-anything.json
grep -q '^status = 429$' rust/writes/rust/app-cases/http/w50-limit-*-refused.toml \
  || { echo "record.sh: the w50 cases did not reach the limit (RATE_LIMIT_MAX for the writes, env.sh)" >&2; exit 1; }
