#!/usr/bin/env bash
# Fetch every URL of urls.txt into the cache, one at a time, with a pause. Resumable: skips files already fetched.
# Usage: bash fetch.sh <urls.txt> <cache-dir>
set -u
URLS="$1"; CACHE="$2"
mkdir -p "$CACHE/html"
INDEX="$CACHE/index.tsv"
[ -f "$INDEX" ] || printf 'url\tstatus\tbytes\tfile\n' > "$INDEX"
while IFS= read -r url; do
  [ -z "$url" ] && continue
  name=$(printf '%s' "${url#https://www.eplan.help/en-us/Infoportal/Content/}" | tr -c 'A-Za-z0-9._-' '_')
  name="${name:0:180}"
  out="$CACHE/html/$name"
  if [ -s "$out" ]; then continue; fi
  code=$(curl -s -L --max-time 60 --retry 2 --retry-delay 5 -A "Mozilla/5.0 (docs reader)" -o "$out" -w '%{http_code}' "$url")
  bytes=$(stat -c %s "$out" 2>/dev/null || echo 0)
  printf '%s\t%s\t%s\t%s\n' "$url" "$code" "$bytes" "$name" >> "$INDEX"
  [ "$code" = "200" ] || rm -f "$out"
  sleep 0.3
done < "$URLS"
echo "done: $(tail -n +2 "$INDEX" | wc -l) lines in index"
