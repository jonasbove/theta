#!/usr/bin/env bash
# THE FRONTEND GATE: the web's counterpart of `app replay` (ADR 0009). The
# same Playwright specs run against the Dioxus build served by the front door
# and against next-app, the parity target, each on its own clone of the replay
# snapshot; a spec that passes on next-app and fails on Dioxus is a difference
# in the port.
#
#   rust/scripts/web/e2e.sh [dioxus|next|all]     # default: all
#
# The specs: next-app/e2e-fork/ (sign-in, a group's folders, axe WCAG 2.1 A/AA
# on both pages, Theta's house rules reported) and upstream's
# `e2e-port/smoke.spec.ts` "the login form signs a real user in".
#
# Needs: the replay template (rust/scripts/replay/setup-template.sh) and
# REPLAY_PGPORT; dioxus-cli 0.7.10 on PATH; next-app/node_modules with
# Playwright's Chromium (PLAYWRIGHT_BROWSERS_PATH, default ~/.cache/ms-playwright).
# WEB_PORT (default 4100), and the two ports two and three after it, are used.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
which="${1:-all}"
case "$which" in dioxus|next|all) ;; *) echo "usage: e2e.sh [dioxus|next|all]" >&2; exit 2 ;; esac
base="${WEB_PORT:-4100}"
export PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-$HOME/.cache/ms-playwright}"
logs="$(mktemp -d "${TMPDIR:-/tmp}/theta-web-e2e.XXXXXX")"
groups=()
cleanup() {
  for g in "${groups[@]}"; do kill -- "-$g" 2>/dev/null || true; done
  # `next dev` writes next-app/AGENTS.md; remove it only if it is untracked.
  if [ -f "$repo/next-app/AGENTS.md" ] && ! git -C "$repo" ls-files --error-unmatch next-app/AGENTS.md >/dev/null 2>&1; then
    rm -f "$repo/next-app/AGENTS.md"
  fi
}
trap cleanup EXIT

wait_for() { # url, what
  for _ in $(seq 1 180); do curl -sf -o /dev/null "$1" && return 0; sleep 1; done
  echo "e2e.sh: $2 did not come up ($1); logs in $logs" >&2; exit 1
}
start() { # name, command...
  local name="$1"; shift
  setsid "$@" > "$logs/$name.log" 2>&1 &
  groups+=("$!")
}

export DIOXUS_PUBLIC_PATH="${DIOXUS_PUBLIC_PATH:-$("$here/build.sh")}"
(cd "$repo/rust/app" && cargo build --release >&2)

status=0
run_specs() { # leg, origin
  local leg="$1" origin="$2"
  echo "== $leg ($origin)"
  (cd "$repo/next-app" \
    && WEB_E2E_BASE_URL="$origin" PLAYWRIGHT_JSON_OUTPUT_NAME="$logs/$leg.json" \
       npx playwright test -c e2e-fork/playwright.config.ts \
         --reporter=list,json > "$logs/$leg.out" 2> "$logs/$leg.err") \
    || status=1
  grep -E "✓|✘" "$logs/$leg.out" | sed 's/^/  /' || true
  # The house rules' findings, reported (the json reporter's annotations).
  node -e '
    const json = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8"));
    const walk = (s) => [...(s.specs ?? []), ...(s.suites ?? []).flatMap(walk)];
    for (const spec of json.suites.flatMap(walk))
      for (const t of spec.tests)
        for (const a of t.annotations.filter((a) => a.type === "house-count"))
          console.log(`  house: ${spec.title}: ${a.description} finding(s)`);
  ' "$logs/$leg.json" || true
  (cd "$repo/next-app" \
    && PORT_E2E_BASE_URL="$origin" PORT_E2E_EMAIL=mette@theta.test PORT_E2E_PASSWORD=theta-test-1234 \
       npx playwright test -c playwright.port.config.ts e2e-port/smoke.spec.ts \
         -g "the login form signs a real user in" --reporter=list > "$logs/$leg-upstream.out" 2>&1) \
    || status=1
  grep -E "✓|✘" "$logs/$leg-upstream.out" | sed 's/^/  upstream: /' || true
}

if [ "$which" != next ]; then
  start dioxus-door env PORT="$base" WEB_DB=theta_web_e2e bash "$here/serve.sh"
  wait_for "http://127.0.0.1:$base/health" "the front door (Dioxus)"
  run_specs dioxus "http://127.0.0.1:$base"
fi
if [ "$which" != dioxus ]; then
  door=$((base + 2)); next=$((base + 3))
  # next-app's proxy sends the API's own Host, so its origin must be allowed.
  start next-door env PORT="$door" WEB_DB=theta_web_e2e_next CORS_ORIGINS="http://127.0.0.1:$next" bash "$here/serve.sh"
  wait_for "http://127.0.0.1:$door/health" "the front door (behind next-app)"
  start next-app bash -c "cd '$repo/next-app' && NEXT_PUBLIC_API_URL=http://127.0.0.1:$door NEXT_TELEMETRY_DISABLED=1 exec npx next dev -p $next -H 127.0.0.1"
  wait_for "http://127.0.0.1:$next/login" "next-app"
  run_specs next "http://127.0.0.1:$next"
fi
[ "$status" = 0 ] && echo "web e2e ($which): PASS" || echo "web e2e ($which): FAIL (logs in $logs)"
exit "$status"
