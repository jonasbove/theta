#!/usr/bin/env bash
# Build theta-web's client bundle (wasm, JS, CSS and the index.html shell)
# with dioxus-cli 0.7.10, the version `dioxus` is pinned to. The front door
# serves it when DIOXUS_PUBLIC_PATH names the directory this prints.
#
#   rust/scripts/web/build.sh            # release; prints the public directory
#
# `dx` builds the server half as well (it is a fullstack build); the front
# door does not use that binary, it links theta-web's `server` feature itself.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(cd "$here/../../.." && pwd)"
want="0.7.10"
have="$(dx --version 2>/dev/null | awk '{print $2}')" || true
if [ "$have" != "$want" ]; then
  echo "web/build.sh: needs dioxus-cli $want on PATH (have: ${have:-none}):" >&2
  echo "  cargo install --locked --root <dir> dioxus-cli@$want" >&2
  exit 1
fi
cd "$repo/rust"
public="$repo/rust/target/dx/theta-web/release/web/public"
rm -rf "$public"
dx build --web --fullstack --release -p theta-web >&2
[ -f "$public/index.html" ] || { echo "web/build.sh: no $public/index.html" >&2; exit 1; }
echo "$public"
