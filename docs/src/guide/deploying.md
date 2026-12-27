---
title: Deploying
description: "Publish a site to GitHub Pages with a ready-made workflow or your own, to Netlify, Cloudflare Pages and Read the Docs, or to a server."
parent: Getting started
nav_order: 2
---

`ombryt build` writes a complete site to `_site/`. There is nothing to run on the server.

## GitHub Pages

ombryt has a [reusable workflow](https://docs.github.com/en/actions/sharing-automations/reusing-workflows) that
installs ombryt, builds the site and deploys it to GitHub Pages. It works for documentation, blogs and other sites. In
your repository, add `.github/workflows/docs.yml`:

```yaml
name: docs
on:
  push:
    branches: [main]
  workflow_dispatch:
jobs:
  docs:
    uses: Hexagon/ombryt/.github/workflows/docs.yml@v0
    permissions:
      contents: read
      pages: write
      id-token: write
    with:
      path: docs    # the directory with ombryt.toml, or a folder of markdown; "." is the whole repository
```

Pages that have never been checked often have a few broken links, and those stop the workflow. `ombryt build docs` lists
them; `strict: false` under `with:` publishes anyway.

Then pick "GitHub Actions" as the source under Settings → Pages. A custom domain is set there as well, with a
`CNAME` DNS record pointing at `<user>.github.io`. (A `CNAME` file in the site is only read by branch-based Pages.)

| Input | Default | |
| ----- | ------- | - |
| `path` | `docs` | the directory with `ombryt.toml`, or [a folder of markdown](/guide/docs-sites/#a-folder-you-already-have) |
| `version` | the newest 0.x with `@v0` | the ombryt version, such as `0.8.0`, or `latest` |
| `strict` | `true` | fail on broken links |
| `silent` | `false` | leave out the [recommendations](/guide/seo-and-ai/#recommendations) |
| `deploy` | `true` | `false` builds (and checks) without deploying, for pull requests |
| `url` | the site's | override `site.url`, e.g. for a preview. Without either, the address GitHub Pages has for the repository |

With `deploy: false` the workflow is a check that the docs build, which suits pull requests:

```yaml
on: pull_request
jobs:
  docs:
    uses: Hexagon/ombryt/.github/workflows/docs.yml@v0
    with:
      deploy: false
```

## A workflow of your own

For workflows of your own, the `Hexagon/ombryt` action
([Setup ombryt](https://github.com/marketplace/actions/setup-ombryt) on the GitHub Marketplace) installs a release,
checks it against its checksums and its build provenance, and puts it on the `PATH`. This one does what the reusable
workflow does, for you to change:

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
        with:
          fetch-depth: 0 # for "Last updated"
      - uses: Hexagon/ombryt@v0
      - run: ombryt build --strict
      - uses: actions/upload-pages-artifact@v5
        with:
          path: _site
          include-hidden-files: true # such as .well-known
      - id: deployment
        uses: actions/deploy-pages@v5
```

| Input | Default | What it does |
| ----- | ------- | ------------ |
| `version` | the version of the tag you use | the version to install, such as `0.8.0`, or `latest` |
| `verify-attestation` | `true` | check the build provenance with `gh attestation verify` |
| `token` | `github.token` | the token `gh` uses for that check |

The installed version is in the `version` output. It works on Linux (x64, ARM64), macOS (ARM64, x64) and Windows
(x64) runners. A self-hosted runner needs `bash`, `curl`, `tar`, `sha256sum` or `shasum`,
and `gh` unless `verify-attestation` is `false`.

`@v0` follows the newest 0.x release, and before 1.0 a minor release can change behaviour; set `version` for builds
that must not change. It stays on 0.x when 1.0 is out: see [Stability](/reference/stability/).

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
directory with `ombryt.toml`. `npx --yes ombryt@0.8.0` stays on one version.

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
