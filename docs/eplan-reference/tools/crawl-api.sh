#!/usr/bin/env bash
# Fetch every API reference page (Platform, Harness, Cable 2027) reachable by links from the cache, in rounds,
# three fetchers at a time, until no new page turns up. Usage: bash crawl-api.sh <cache-dir>
set -u
CACHE="$1"; T="$(dirname "$0")"
for round in 1 2 3 4 5 6; do
  node "$T/html2text.js" "$CACHE" > /dev/null
  awk -F'\t' 'NR>1{print $2}' "$CACHE/links.tsv" | sed 's#/en-US/#/en-us/#; s/#.*//' \
    | grep -E '^https://www\.eplan\.help/en-us/Infoportal/Content/(api|HarnessAPI|CableAPI)/2027/[^?]*\.html$' | sort -u > "$CACHE/api-all.txt"
  awk -F'\t' 'NR>1{print $1}' "$CACHE/index.tsv" | sed 's#/en-US/#/en-us/#' | sort -u > "$CACHE/have.txt"
  comm -23 "$CACHE/api-all.txt" "$CACHE/have.txt" > "$CACHE/api-todo.txt"
  n=$(wc -l < "$CACHE/api-todo.txt"); echo "round $round: $n new pages"
  [ "$n" -eq 0 ] && break
  rm -f "$CACHE"/api-todo.part*
  split -n l/3 -d "$CACHE/api-todo.txt" "$CACHE/api-todo.part"
  for p in "$CACHE"/api-todo.part*; do bash "$T/fetch.sh" "$p" "$CACHE" > /dev/null 2>&1 & done
  wait
done
node "$T/html2text.js" "$CACHE"
