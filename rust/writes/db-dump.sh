#!/usr/bin/env bash
exec bash "$(cd "$(dirname "$0")" && pwd)/../scripts/replay/db-dump.sh"
