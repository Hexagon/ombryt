---
title: Documentation sites
description: The built-in docs theme, and a reusable GitHub workflow that publishes a project's docs to GitHub Pages.
nav_order: 8
---

ombryt has a built-in theme for documentation. A project needs a folder of markdown; the theme brings the layout,
the navigation, search, highlighting and light and dark modes. These pages are made with it.

## A folder you already have

```sh
ombryt serve docs
```

A folder of markdown needs no configuration and no front matter. When there is no `src/` in it, ombryt uses the folder
as it is, with the docs theme:

- `README.md` is the front page, or the index page of its directory, unless there is an `index.md`. A directory
  without either gets a page that lists what is in it.
- A page's title is its first `#` heading. Without one, or when the heading is the same on several pages, it comes
  from the file name: `02-getting-started.md` is "Getting started".
- The navigation follows the directories, in the order of the file names. `nav_order`, `parent` and the other fields
  [below](#navigation) still work where you want something else.
- Links work as on GitHub: [relative paths](/guide/content/#links-between-files), directories, `/docs/usage.md` from
  the root of the repository, and `#fragments`, as headings get the ids that GitHub gives them.

The site's title is the front page's. To set it, and the address, add an `ombryt.toml` to the folder:

```toml
[site]
url = "https://docs.example.com"
title = "My Project"
```

The site is written to `_site/` in the folder; add that to `.gitignore`. All other files in the folder are copied to
the site, except those whose names start with `.` or `_`, and `node_modules`.

Links to files outside of the folder, such as `../CONTRIBUTING.md`, need to know [where the repository
is](/guide/content/#links-between-files): `repo_url` under `[build]`.

A project with a `src/` can have the same with [`build.infer`](/reference/configuration/#build).

## Start from scratch

```sh
ombryt init docs --theme docs
cd docs
ombryt serve
```

That makes:

```text
docs/
├── ombryt.toml          [build] theme = "docs"
└── src/
    ├── _data.yaml       links in the header and the navigation
    ├── index.md
    └── guide/
        ├── index.md
        ├── installation.md
        └── usage.md
```

## Navigation

In a project with a `src/`, every page with a `title` is in the sidebar. The front matter decides
where:

```markdown
---
title: Installation
parent: Guide       # the title of the page this one is under; leave out for the top level
nav_order: 1        # order among its siblings (then by title)
---
```

Pages nest up to three levels (a page, its children, their children). The previous and next links at the end of
each page follow the same order. Other fields the theme reads:

| Field | |
| ----- | - |
| `nav_title` | a shorter title for the sidebar and the pager |
| `nav_exclude: true` | leave the page out of the navigation |
| `hide_title: true` | no `<h1>` from the title (when the page has its own) |
| `hide_toc: true` | no "On this page" list |
| `grand_parent` | shown in the breadcrumb when the parent has no `parent` of its own |

`parent: Guide` in `src/guide/_data.yaml` saves writing it in every page of a directory. The directory's own
`index.md` then needs `parent: ""`.

## A page for missing addresses

GitHub Pages and most other hosts show `/404.html` when there is no page at an address. Make one as `src/404.md`:

```markdown
---
title: Not found
url: /404.html
nav_exclude: true
search: false
---

There is no page at this address. Try the search, or [the front page](/).
```

It is left out of the sitemap, and search engines are asked not to list it.

## Links and customizing

`src/_data.yaml` has the links:

```yaml
top_links:            # in the header; in the menu on narrow screens
  - title: GitHub
    url: https://github.com/you/project
nav_links:            # below the navigation
  - title: Changelog
    url: https://github.com/you/project/blob/main/CHANGELOG.md
```

A file in the project wins over the theme's file of the same name:

| To change | Add |
| --------- | --- |
| the stylesheet | `src/theme/docs.css` (start from [the theme's](https://github.com/Hexagon/ombryt/tree/main/themes/docs/assets/theme/docs.css)) |
| the icon | `src/favicon.svg` |
| tags in `<head>` (analytics, fonts) | `src/_includes/head.html` |
| the footer | `src/_includes/footer.html` (`footer_hide_generator: true` drops the "Built with" line) |
| the page layout | `src/_includes/page.html` or `base.html` |
| highlighting, search | the same settings in `ombryt.toml` |

A theme can also be a directory: `theme = "my-theme"` reads `my-theme/theme.toml`, `_data.yaml`, `_includes/` and
`assets/`, with the same rules.

## Publishing with GitHub Actions

ombryt has a [reusable workflow](https://docs.github.com/en/actions/sharing-automations/reusing-workflows) that
installs ombryt, builds the docs and deploys them to GitHub Pages. In a project, add
`.github/workflows/docs.yml`:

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
      path: docs
```

Docs that have never been checked often have a few broken links, and those stop the workflow. `ombryt build docs` lists
them; `strict: false` under `with:` publishes anyway.

Then pick "GitHub Actions" as the source under Settings → Pages. A custom domain is set there as well, with a
`CNAME` DNS record pointing at `<user>.github.io`.

| Input | Default | |
| ----- | ------- | - |
| `path` | `docs` | the directory with `ombryt.toml`, or [a folder of markdown](#a-folder-you-already-have) |
| `version` | `latest` | the ombryt version, such as `0.2.2` |
| `strict` | `true` | fail on broken links |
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

## Only installing ombryt

For workflows of your own, the `Hexagon/ombryt` action
([Setup ombryt](https://github.com/marketplace/actions/setup-ombryt) on the GitHub Marketplace) installs a release,
checks it against its checksums and its build provenance, and puts it on the `PATH`:

```yaml
steps:
  - uses: actions/checkout@v4
  - uses: Hexagon/ombryt@v0
    with:
      version: latest
  - run: ombryt -C docs build --strict
```

| Input | Default | What it does |
| ----- | ------- | ------------ |
| `version` | `latest` | the version to install, such as `0.2.2` |
| `verify-attestation` | `true` | check the build provenance with `gh attestation verify` |
| `token` | `github.token` | the token `gh` uses for that check |

The installed version is in the `version` output. It works on Linux (x64, ARM64), macOS (ARM64, x64) and Windows
(x64) runners. A self-hosted runner needs `bash`, `curl`, `tar`, `sha256sum` or `shasum`,
and `gh` unless `verify-attestation` is `false`.

`@v0` follows the newest 0.x release, and before 1.0 a minor release can change behaviour; set `version` for builds
that must not change.

## Coming from Lumocs

[Lumocs](https://github.com/Hexagon/lumocs) projects move with few changes: `title`, `nav_order` and `parent` mean
the same, and `top_links` and `nav_links` in `_data.json` work as they are (icons are ignored). Replace
`_config.ts` and `deno.json` with an `ombryt.toml`, and the Deno steps in the workflow with the reusable one.
