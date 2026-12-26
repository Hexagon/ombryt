---
title: Migrating to ombryt
nav_title: Migrating
description: Move a site from MkDocs, Docusaurus, VitePress, Jekyll, Hugo or plain markdown with one command, and what to do about the gaps.
nav_order: 12
---

A script copies your pages, images and settings into a new ombryt project. The old site is only read.

1. [Install ombryt](/guide/getting-started/#install) 0.4.0 or later, Python 3.11 or later, and PyYAML
   (`pip install pyyaml`).
2. Download [migrate.py](/migrate.py) and run it:

   ```sh
   curl -O https://ombryt.56k.guru/migrate.py
   python3 migrate.py old-site new-site
   ```

   `old-site` is the directory with the old configuration file, such as `mkdocs.yml`.
3. Look at the result, and go through the list that the script printed:

   ```sh
   ombryt -C new-site serve
   ```

It knows [MkDocs](/guide/migrating-from-mkdocs/), [Docusaurus](/guide/migrating-from-docusaurus/),
[VitePress](/guide/migrating-from-vitepress/), [Jekyll](/guide/migrating-from-jekyll/) and
[Hugo](/guide/migrating-from-hugo/). A plain folder of markdown needs no move: see
[Documentation sites](/guide/docs-sites/).
From Lume or Eleventy, the templates can come along: see [Coming from Lume](/guide/migrating-from-lume/).

## What moves

- **Addresses.** Pages keep their URLs, so links and search results still work.
- **Titles, dates, tags, descriptions and drafts**, from the front matter.
- **Links and images**, rewritten to the new addresses, `#fragments` included.
- **Callouts, tabs and collapsible blocks.** Callouts become [alerts](/guide/content/#markdown). Tabs with a code
  block each become [tabs](/guide/docs-sites/#tabs-for-code), and other tabs headings in bold, one after the other.
- **Navigation**, for documentation: from `mkdocs.yml`, or from the directories.
- **Redirects** become [`aliases`](/guide/content/#urls): Hugo's `aliases`, Jekyll's `redirect_from`, the MkDocs
  `redirects` plugin and Docusaurus' client redirects.

The design does not move. Documentation gets the [docs theme](/guide/docs-sites/), and a blog gets the starter that
`ombryt init` makes. `--as docs` or `--as blog` overrides the guess for Jekyll and Hugo.

## Before you switch

1. Fix the broken links that the build lists, and set `strict_links = true` in `ombryt.toml`.
2. Compare a few addresses with the old site.
3. If pages moved, give them their old addresses as [`aliases`](/guide/content/#urls), or set up redirects at your
   host.
4. For documentation, set [`build.repo_url`](/reference/configuration/#build) to the address of the new `src/` in the
   repository, and pages get an "Edit this page" link. "Last updated" comes from git, so until a page is changed it is
   the day of the move: `git_dates = false` under `[build]` leaves it out.

## Publish with GitHub Actions

Put `new-site` in your repository, and replace the old generator's workflow with this one. It installs ombryt, checks
the links and publishes to GitHub Pages:

```yaml
# .github/workflows/site.yml
name: site
on:
  push:
    branches: [main]
  workflow_dispatch:
jobs:
  site:
    uses: Hexagon/ombryt/.github/workflows/docs.yml@v0
    permissions:
      contents: read
      pages: write
      id-token: write
    with:
      path: new-site    # the directory with ombryt.toml
```

Then pick "GitHub Actions" as the source under Settings → Pages. It works for blogs too. The link check is strict: add
`strict: false` under `with:` until the old links are fixed.

For another host, or a workflow of your own, the [Setup ombryt](https://github.com/marketplace/actions/setup-ombryt)
action installs ombryt in one step:

```yaml
- uses: Hexagon/ombryt@v0
- run: ombryt -C new-site build --strict
```

[Documentation sites](/guide/docs-sites/#publishing-with-github-actions) lists the settings of both, and
[Deploying](/guide/deploying/) has other hosts.

## Gaps, and what to do about them

ombryt is small, and leaves some things out. Check this list before you move.

| Missing | Instead |
| ------- | ------- |
| Plugins, shortcodes, components in markdown | HTML in the markdown, or a [template page](/guide/templates/#template-pages) |
| Several languages | A directory per language works, but nothing links the translations |
| Several versions of the docs | Build each version to a (sub)domain of its own |
| Image resizing | Resize before the build, or let the host or CDN do it |
| Redirects | [`aliases`](/guide/content/#urls) in a page's front matter, or the host's own. For Netlify and Cloudflare Pages, put `_redirects` in `src/` and set `include = ["_redirects"]` under `[build]` |
| Pagination | One long list, or [a page per tag](/guide/templates/#taxonomy-pages) |
| Comments | Paste the service's script into the layout |
| Mermaid diagrams | [A script in the page head](#mermaid) |
| Math | KaTeX's auto-render script, the same way. Markdown is read first, so `_` and `*` in formulas may need a `\` |
| API reference from source code | Generate markdown with another tool before the build |

If one of these is what your site is built around, stay where you are.
[Alternatives](/guide/alternatives/) says which generator is good at what.

### Mermaid

Put this in `src/_includes/head.html` (docs theme), or in the `<head>` of your layout:

```html
<script type="module">
  import mermaid from "https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs";
  mermaid.initialize({ startOnLoad: false });
  await mermaid.run({ querySelector: "code.language-mermaid" });
</script>
```
