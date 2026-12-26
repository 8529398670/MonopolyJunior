#!/usr/bin/env bash
# Play the computer players against each other, checking the rules after every
# move. What it reports is in src/engine/arena.rs.
#
#   scripts/arena.sh [games]     games at each table size (default 1000)
set -euo pipefail
cd "$( dirname "${BASH_SOURCE[0]}" )/.."
exec cargo run --quiet -- arena "$@"
