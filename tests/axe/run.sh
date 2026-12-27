#!/usr/bin/env bash
# Builds the documentation and the product theme's starter in every theme, and checks every page with axe (https://github.com/dequelabs/axe-core): light and dark, wide
# and narrow. Run it before a release, and after a change to the docs or product theme. `tests/axe/run.sh <directory>` checks a site
# that is already built. Needs Node.js, and Playwright with its Chromium: `npm install -g playwright` and
# `playwright install chromium`. axe is kept in $AXE (default: a new temporary directory) and is not fetched twice.
set -euo pipefail
site=${1:+$(cd "$1" && pwd)}
cd "$(dirname "$0")/../.."
version=4.14.1
sha256=e6b0ce02b84d892e2e33e403485e7f3d6c29e2be6df65daf44d89ba564139745
dir=${AXE:-$(mktemp -d)}
mkdir -p "$dir"
archive="$dir/axe-core-$version.tgz"
[ -f "$archive" ] || curl -fsSL --retry 3 -o "$archive" "https://registry.npmjs.org/axe-core/-/axe-core-$version.tgz"
echo "$sha256  $archive" | sha256sum --check --quiet
tar -xzf "$archive" -C "$dir" package/axe.min.js
product=
if [ -z "$site" ]; then
  cargo run --release --locked -- -C docs build --strict
  site="$PWD/docs/_site"
  product="$dir/product"
  rm -rf "$product" "$product-site"
  target/release/ombryt init "$product-site" --theme product > /dev/null
  for theme in themes/*/; do
    name=$(basename "$theme")
    sed -i.old "s/^theme = .*/theme = \"$name\"/" "$product-site/ombryt.toml"
    target/release/ombryt build "$product-site" --strict --silent --url "https://example.com/$name"
    mkdir -p "$product"
    mv "$product-site/_site" "$product/$name"
  done
fi
export NODE_PATH="${NODE_PATH:-$(npm root -g)}"
node tests/axe/run.cjs "$site" "$dir/package/axe.min.js"
if [ -n "$product" ]; then node tests/axe/run.cjs "$product" "$dir/package/axe.min.js"; fi
