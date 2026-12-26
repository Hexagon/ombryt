---
title: Deploying
description: Publish the output directory to GitHub Pages, any static host, or a server of your own.
nav_order: 8
---

`ombryt build` writes a complete site to `_site/`. There is nothing to run on the server.

## GitHub Pages

```yaml
# .github/workflows/pages.yml
name: pages
on:
  push:
    branches: [main]
permissions:
  contents: read
  pages: write
  id-token: write
jobs:
  deploy:
    runs-on: ubuntu-latest
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - uses: actions/checkout@v7
      - uses: Hexagon/ombryt@v0
      - run: ombryt build --strict
      - uses: actions/upload-pages-artifact@v5
        with:
          path: _site
          include-hidden-files: true # such as .well-known
      - id: deployment
        uses: actions/deploy-pages@v5
```

`Hexagon/ombryt@v0` installs the latest release and checks it against its checksums and build provenance; see
[its inputs](/guide/docs-sites/#only-installing-ombryt). Pick "GitHub Actions" as the source under Settings → Pages. For a custom domain, enter it there too, and point a
`CNAME` DNS record for it at `<user>.github.io`. (A `CNAME` file in the site is only read by branch-based Pages.)

The run shows broken links as errors, which stop it, and [recommendations](/guide/seo-and-ai/#recommendations) as
notices, which do not. `ombryt build --strict --silent` leaves the recommendations out.

## A site under a path

A project site on GitHub Pages is at `https://<user>.github.io/<repo>/`. Set that as the site's URL:

```toml
[site]
url = "https://you.github.io/project"
```

Links stay as they are: `/guide/` in markdown, templates and the docs theme becomes `/project/guide/` in the built
pages, in `href`, `src`, `srcset` and `poster`. That goes for links that lead to a page or file of the site; others
are left alone. Two places are not covered: `url(/…)` in CSS, where a relative path works, and paths in your own
JavaScript. `ombryt serve` shows the site without the path.

## Netlify, Cloudflare Pages and others

Their build machines have Node, so there is nothing to install:

| Host | Build command | Output directory |
| ---- | ------------- | ---------------- |
| Netlify | `npx --yes ombryt build --strict` | `_site` |
| Cloudflare Pages | `npx --yes ombryt build --strict` | `_site` |
| Vercel (preset "Other") | `npx --yes ombryt build --strict` | `_site` |

If the site is not at the top of the repository, set the host's root directory (Netlify: base directory) to the
directory with `ombryt.toml`. `npx --yes ombryt@0.6.0` stays on one version.

Read the Docs builds with Python, and takes the site from a directory of its own:

```yaml
# .readthedocs.yaml
version: 2
build:
  os: ubuntu-24.04
  tools:
    python: "3.13"
  jobs:
    install:
      - pip install ombryt
    build:
      html:
        - ombryt build --strict
        - mkdir -p $READTHEDOCS_OUTPUT
        - cp -r _site $READTHEDOCS_OUTPUT/html
```

## A server of your own

```sh
ombryt build --strict
rsync -a --delete _site/ server:/var/www/example.com/
```

Clean URLs need nothing special: `/posts/hello/` is `posts/hello/index.html`, which every web server serves.
Point the server's 404 page at `/404.html` if you have one.
