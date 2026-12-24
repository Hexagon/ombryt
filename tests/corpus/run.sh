#!/usr/bin/env bash
# Builds the documentation folders of the projects in tests/corpus/projects as they are, without configuration, and
# compares the pages and warnings of each with what the file says. A build that fails, or takes more than a minute,
# fails the run. The archives are kept in $CORPUS (default: a new temporary directory) and are not fetched twice.
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build --release --locked
ombryt="$PWD/target/release/ombryt"
dir=${CORPUS:-$(mktemp -d)}
mkdir -p "$dir"
failed=0
while read -r name url sha256 folder pages warnings; do
  case "$name" in "" | "#"*) continue ;; esac
  archive="$dir/$name.tgz"
  [ -f "$archive" ] || curl -fsSL --retry 3 -o "$archive" "$url"
  echo "$sha256  $archive" | sha256sum --check --quiet
  rm -rf "${dir:?}/$name"
  mkdir "$dir/$name"
  tar -xzf "$archive" -C "$dir/$name" --strip-components=1
  if ! report=$(cd "$dir/$name" && timeout 60 "$ombryt" build "$folder" --url https://example.com 2>&1); then
    echo "$name: the build failed"
    echo "$report" | tail -n 5
    failed=1
    continue
  fi
  got=$(echo "$report" | sed -n 's/^built \([0-9]*\) pages\{0,1\} and .* ms\(, \([0-9]*\) warnings\{0,1\}\)\{0,1\}$/\1 \3/p')
  got_pages=${got% *}
  got_warnings=${got#* }
  echo "$name: $got_pages pages, ${got_warnings:-0} warnings"
  if [ "$got_pages" != "$pages" ] || [ "${got_warnings:-0}" != "$warnings" ]; then
    echo "  tests/corpus/projects has $pages pages and $warnings warnings"
    echo "$report" | grep '^warning' | sed 's/^/  /' | head -n 40
    failed=1
  fi
done < tests/corpus/projects
exit $failed
