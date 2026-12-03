#!/usr/bin/env bash
set -euo pipefail

day=$(printf "day%02d" "${1:?Usage: new-day.sh DAY}")

cp --update=none templates/day.rs "src/bin/$day.rs"
touch "inputs/$day.txt"
