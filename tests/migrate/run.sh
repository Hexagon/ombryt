#!/usr/bin/env bash
# Moves the sites in this directory with docs/src/migrate.py, and builds the results with --strict.
# Each has an `expect` file: paths that must be in the output, and after a tab, text the file must have.
# `expect-not`, where there is one, has paths that must not be there.
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
python3 -c "import yaml" 2>/dev/null || python3 -m pip install --quiet pyyaml
out=$(mktemp -d)
for old in tests/migrate/*/; do
  name=$(basename "$old")
  python3 docs/src/migrate.py "$old" "$out/$name"
  ombryt -C "$out/$name" build --strict
  while IFS=$'\t' read -r file text; do
    grep -qF -- "$text" "$out/$name/_site/$file" || { echo "$name: $file has no: $text"; exit 1; }
  done < "$old/expect"
  if [ -f "$old/expect-not" ]; then
    while read -r file; do
      [ ! -e "$out/$name/_site/$file" ] || { echo "$name: $file should not be there"; exit 1; }
    done < "$old/expect-not"
  fi
done
