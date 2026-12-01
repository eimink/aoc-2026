#!/usr/bin/env bash
# Usage: ./new-day.sh <day>   (year defaults to 2026, override with AOC_YEAR=2025)
# Creates src/bin/dayDD.rs from the template and fetches input/DD.txt
# if a .session file holds your adventofcode.com session cookie.
set -euo pipefail
cd "$(dirname "$0")"

day=$((10#${1:?usage: ./new-day.sh <day>}))
year=${AOC_YEAR:-2026}
dd=$(printf %02d "$day")
bin=src/bin/day$dd.rs

mkdir -p src/bin input
if [[ -e $bin ]]; then
  echo "$bin already exists, leaving it alone"
else
  sed "s/const DAY: u8 = 0;/const DAY: u8 = $day;/" template/day.rs > "$bin"
  echo "created $bin"
fi

if [[ -s input/$dd.txt ]]; then
  echo "input/$dd.txt already present"
elif [[ -f .session ]]; then
  curl -fsS -A "personal aoc-rust workspace" \
    --cookie "session=$(tr -d '[:space:]' < .session)" \
    "https://adventofcode.com/$year/day/$day/input" -o "input/$dd.txt"
  echo "fetched input/$dd.txt"
else
  echo "no .session file: paste your input into input/$dd.txt"
fi

echo "next: cargo test --bin day$dd   |   cargo run --release --bin day$dd"
