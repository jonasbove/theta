#!/usr/bin/env bash
# The writes recording's server: see ../scripts/replay/original.sh.
exec bash "$(cd "$(dirname "$0")" && pwd)/../scripts/replay/original.sh" writes
