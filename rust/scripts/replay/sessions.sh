#!/usr/bin/env bash
# Run a command with the personas' session tokens in the recorded cases, and
# take them out again when it ends, however it ends (#134; sessions.mjs).
#
#   bash rust/scripts/replay/sessions.sh run -- rust-anything app replay .
#   bash rust/scripts/replay/sessions.sh hide     # after a run that was killed
#
# The tracked cases hold placeholders (`${session:mette}`); Rust Anything
# reads a case file as it is, so a recording or a replay needs the tokens in
# the files while it runs. Never commit while a run is going: the pre-commit
# gitleaks rule refuses a session token, and `hide` puts the placeholders
# back.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
sessions() { node "$here/sessions.mjs" "$@"; }
case "${1:-}" in
  run)
    shift
    [ "${1:-}" = "--" ] && shift
    # A run killed with SIGKILL leaves tokens behind: hide them first.
    sessions hide >/dev/null
    trap 'sessions hide >/dev/null' EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM
    sessions show >/dev/null
    "$@"
    ;;
  mint | show | hide | check) sessions "$1" ;;
  *)
    echo "usage: sessions.sh run -- <command...> | mint | show | hide | check" >&2
    exit 2
    ;;
esac
