#!/usr/bin/env bash
# Makes the stylesheets for the theme menu on the documentation site: docs/src/theme/picker/<name>.css, each a built-in
# theme's highlighting and theme.css. Not of product, which is the docs theme with a starter of its own. Run it before the docs are built: docs/themes.sh [path to ombryt]
set -euo pipefail
ombryt=$(realpath "${1:-target/release/ombryt}")
cd "$(dirname "$0")/.."
site=$(mktemp -d)
trap 'rm -rf "$site"' EXIT
mkdir -p "$site/src" docs/src/theme/picker
echo "# x" > "$site/src/index.md"
for dir in themes/*/; do
  name=$(basename "$dir")
  case "$name" in docs | product) continue ;; esac
  printf '[build]\ntheme = "%s"\n' "$name" > "$site/ombryt.toml"
  "$ombryt" build "$site" --url https://example.com > /dev/null
  cat "$site/_site/css/highlight.css" "$site/_site/theme/theme.css" > "docs/src/theme/picker/$name.css"
done
