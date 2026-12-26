#!/usr/bin/env bash
# Builds the documentation of the projects in docs/examples/projects into <directory>/<name>/, for
# https://ombryt.56k.guru/examples/. pages.yml runs it after it has built docs/.
#
#   scripts/examples.sh docs/_site/examples
#
# The markdown is as it is in the project. What is added is for a copy on another site: `robots: noindex`, a canonical
# link to the project's own documentation, a note at the top of each page (docs/examples/_includes/) and the licence.
# Last, product/ is what `ombryt init --theme product` makes, for the theme gallery, with this site's theme menu.
# Needs target/release/ombryt, or $OMBRYT.
set -euo pipefail
cd "$(dirname "$0")/.."
ombryt=$(realpath "${OMBRYT:-target/release/ombryt}")
mkdir -p "${1:?usage: scripts/examples.sh <directory>}"
out=$(realpath "$1")
page=docs/src/examples.md
clones=$(mktemp -d)
trap 'rm -rf "$clones"' EXIT

build() {
  local name=$1 repo=$2 version=$3 commit=$4 folder=$5 pages=$6 license=$7 docs=$8
  local clone="$clones/$name" source="https://github.com/$2/tree/$3/$5" row report file license_file=""

  row="| [$name](//ombryt.56k.guru/examples/$name/) | [$version]($source) | \`ombryt build $folder\` | $pages |"
  if ! grep -qF "$row" "$page"; then
    echo "$name: $page has no row that starts with"
    echo "  $row"
    return 1
  fi

  git init -q "$clone"
  git -C "$clone" remote add origin "https://github.com/$repo"
  git -C "$clone" fetch -q --depth 1 origin "$commit"
  git -C "$clone" checkout -q FETCH_HEAD

  local src="$clone/$folder"
  for file in _data.yaml _includes src ombryt.toml; do
    if [ -e "$src/$file" ]; then
      echo "$name: the folder has a $file of its own"
      return 1
    fi
  done
  for file in LICENSE LICENSE.md LICENSE.txt; do
    if [ -f "$clone/$file" ]; then license_file=$file && break; fi
  done
  if [ -z "$license_file" ]; then
    echo "$name: no licence file"
    return 1
  fi
  cp -r docs/examples/_includes "$src/_includes"
  cat > "$src/_data.yaml" <<YAML
robots: noindex
example:
  name: $name
  version: $version
  source: $source
  license: $license
  license_url: https://github.com/$repo/blob/$version/$license_file
  docs: $docs
YAML

  if ! report=$("$ombryt" build "$src" --url "https://ombryt.56k.guru/examples/$name" 2>&1); then
    echo "$name: the build failed"
    echo "$report" | tail -n 5
    return 1
  fi
  if ! grep -q "^built $pages pages " <<< "$report"; then
    echo "$name: $(grep '^built' <<< "$report"), but docs/examples/projects has $pages pages"
    return 1
  fi
  # Every page says that it is a copy.
  while IFS= read -r -d '' file; do
    if ! grep -q 'name="robots" content="noindex"' "$file" || ! grep -qF "rel=\"canonical\" href=\"$docs\"" "$file"; then
      echo "$name: no noindex or canonical link in $file"
      return 1
    fi
  done < <(find "$src/_site" -name '*.html' -print0)

  # Both licences ask for their text in copies; Apache-2.0 for the NOTICE too.
  cp "$clone/$license_file" "$src/_site/LICENSE.txt"
  if [ -f "$clone/NOTICE" ]; then cp "$clone/NOTICE" "$src/_site/NOTICE.txt"; fi
  rm -rf "${out:?}/$name"
  mv "$src/_site" "$out/$name"
  echo "$name: $(grep '^built' <<< "$report")"
}

while read -r -a project; do
  case "${project[0]:-}" in "" | "#"*) continue ;; esac
  build "${project[@]}"
done < docs/examples/projects

product="$clones/product"
"$ombryt" init "$product" --theme product > /dev/null
echo "robots: noindex" >> "$product/src/_data.yaml"
mkdir -p "$product/src/_includes" "$product/src/theme"
cp docs/src/_includes/theme-picker.html "$product/src/_includes/"
cp docs/src/theme/custom.css "$product/src/theme/"
cat > "$product/src/_includes/base.html" <<'HTML'
{% extends "theme/base.html" %}
{% block header_links %}{{ super() }}
    {% include "theme-picker.html" %}
    <script>{
      const select = document.getElementById("theme-picker");
      select.value = "product";
      select.hidden = false;
      select.addEventListener("change", () => {
        const name = select.value;
        select.value = "product";
        try { localStorage.setItem("theme", name); } catch {}
        location.href = "/";
      });
    }</script>{% endblock %}
HTML
"$ombryt" build "$product" --strict --silent --url https://ombryt.56k.guru/examples/product
rm -rf "$out/product"
mv "$product/_site" "$out/product"
