---
title: Documentation sites
description: The built-in docs theme, and a reusable GitHub workflow that publishes a project's docs to GitHub Pages.
nav_order: 9
---

ombryt has a built-in theme for documentation. A project needs a folder of markdown; the theme brings the layout,
the navigation, search, highlighting and light and dark modes. These pages are made with it. The
[other built-in themes](/themes/) are the same theme with another look, and [`product`](/guide/product-sites/) adds a
front page for a product.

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
  the root of the repository, and `#fragments`, as headings get the ids that GitHub gives them. A fragment with
  upper case, such as `#Getting-Started`, is written as the id, which is in lower case.

The site's title is the front page's. To set it, and the address, add an `ombryt.toml` to the folder:

```toml
[site]
url = "https://docs.example.com"
title = "My Project"
```

The site is written to `_site/` in the folder; add that to `.gitignore`. All other files in the folder are copied to
the site, except those whose names start with `.` or `_`, and `node_modules`.

Links to files outside of the folder, such as `../CONTRIBUTING.md`, lead to the file in the repository. For a clone
from GitHub or GitLab the address comes from the `origin` remote and the current branch. Anywhere else, or to
name another branch, [say where the repository is](/guide/content/#links-between-files): `repo_url` under `[build]`.

When the address of the repository is known, each page ends with an "Edit this page" link to its file there.
`edit_link: false` in `_data.yaml`, or in a page, leaves it out.

In a git repository, each page also says when it was last updated: the day of the last commit that changed its file.
See [Dates from git](/guide/content/#dates-from-git), also for what your own workflow needs.

A folder that is written for another generator builds too, but what that generator adds to markdown, such as the
`!!! note` of MkDocs, is shown as text. When the folder or the one above has the configuration file of MkDocs,
Docusaurus, VitePress, Jekyll, Hugo or Sphinx, the build ends with a note that says so, with a link to the
[guide for moving the site](/guide/migrating/).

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
| `seo_title` | the whole text of `<title>`, for search engines and link previews, instead of the title and the site's name |
| `nav_title` | a shorter title for the sidebar and the pager |
| `nav_exclude: true` | leave the page out of the navigation |
| `hide_title: true` | no `<h1>` from the title (when the page has its own) |
| `hide_toc: true` | no "On this page" list |
| `edit_link: false` | no "Edit this page" link |
| `grand_parent` | shown in the breadcrumb when the parent has no `parent` of its own |

With more than 30 pages in the navigation, sections are folded: a page that has pages below it gets an arrow that
opens and closes them, and is open when it leads to the page that is shown. Below the first level, the pages of a
folded section are not in the page at all, and the arrow is a part of the link to the section, where they are shown.
That keeps the pages of a large site small. To decide yourself, in `src/_data.yaml` (`_data.yaml` in a plain folder):

| Field | |
| ----- | - |
| `nav_fold: true` | fold the sections, however few the pages are (`false`: never) |
| `nav_open: true` | in a page's front matter: its section is open on every page |

`parent: Guide` in `src/guide/_data.yaml` saves writing it in every page of a directory. The directory's own
`index.md` then needs `parent: ""`.

## Notes and warnings

GitHub's [alerts](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax#alerts)
have a colour and a label, as on GitHub. The kinds are `NOTE`, `TIP`, `IMPORTANT`, `WARNING` and `CAUTION`:

```markdown
> [!WARNING]
> This deletes the output directory.
```

## Tabs for code

The same thing for several package managers or languages: put the code blocks in a `<div class="tabs">` with a label
for each, and leave empty lines around them:

````markdown
<div class="tabs" data-labels="npm,pnpm,yarn">

```sh
npm install croner
```

```sh
pnpm add croner
```

```sh
yarn add croner
```

</div>
````

<div class="tabs" data-labels="npm,pnpm,yarn">

```sh
npm install croner
```

```sh
pnpm add croner
```

```sh
yarn add croner
```

</div>

One block is shown at a time. A choice is made in every group on the page that has the label, and the browser
remembers it for the other pages of the site (in its `localStorage`, as `tab`). On GitHub, and where scripts are off,
the blocks are shown one after another, without the labels. The script, `theme/tabs.js`, is only on pages that have
tabs.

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

Other things to change without a template of your own:

| To change | Add |
| --------- | --- |
| colours, fonts, sizes | `src/theme/custom.css`, see [below](#colours-and-fonts) |
| the icon | `src/favicon.svg` |
| tags in `<head>` (analytics, scripts) | `src/_includes/head.html` |
| the footer | `src/_includes/footer.html` (`footer_hide_generator: true` drops the "Built with" line) |
| highlighting, search | the same settings in `ombryt.toml` |
| no "Copy" button on code blocks | `code_copy: false` |

For the rest, [replace a block](#blocks) of the theme's templates.

### Colours and fonts

`src/theme/custom.css` is loaded after the theme's stylesheets. The theme's own values are in variables:

```css
:root { --accent: #15824a; --font: Georgia, serif; }
@media (prefers-color-scheme: dark) { :root { --accent: #4cc38a; } }
```

| Variable | |
| -------- | - |
| `--accent` | links and the current page |
| `--fg`, `--bg`, `--muted`, `--line`, `--code-bg` | text, background, secondary text, borders, code blocks |
| `--font`, `--mono` | the fonts of text and code |
| `--radius`, `--radius-small` | rounded corners |
| `--page-width`, `--content-width`, `--sidebar-width` | the whole page, the text, the navigation |

The colours have other values in dark mode, so set them for both. The [highlight themes](/guide/features/#syntax-highlighting),
Coldark-Cold and Coldark-Dark, are chosen to be readable (4.5 to 1) on the theme's `--code-bg`: if you change one,
check the other. The stylesheet becomes part of each page: addresses
in `url()` have to start with `/`, and include the path if the site is [under one](/guide/deploying/#a-site-under-a-path).

### Blocks

A template in `src/_includes/` can [replace one block](/guide/themes/#replace-a-block) and keep the rest of the theme's.

| In `base.html` | |
| -------------- | - |
| `html_attrs`, `body_attrs` | empty; attributes for `<html>` and `<body>`, starting with a space |
| `title` | the text in `<title>` |
| `styles` | the stylesheets |
| `head` | `head.html` |
| `header` | the whole header, with the two below and the search box |
| `brand` | the site's title in the header |
| `header_links` | `top_links` in the header |
| `before_footer` | empty; between the page and the footer |
| `footer` | what is in the footer |

| In `page.html` | |
| -------------- | - |
| `sidebar` | the navigation, `top_links` on narrow screens, and `nav_links` |
| `breadcrumbs` | the pages above |
| `heading` | the `<h1>`, unless `hide_title` is set |
| `before_content`, `after_content` | empty; around the page's text |
| `edit` | the "Edit this page" link |
| `updated` | "Last updated" and the date |
| `pager` | the links to the previous and the next page |
| `toc` | "On this page" |

Pages with the navigation begin with a "Skip to content" link, shown when it gets the keyboard focus. A layout of your
own on `base.html` gets it with `<main id="_main">`.

The names of blocks, variables and fields stay the same between versions; if one has to change, the
[release notes](/reference/releases/) say so.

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
| `version` | `latest` | the ombryt version, such as `0.7.0` |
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

## Only installing ombryt

For workflows of your own, the `Hexagon/ombryt` action
([Setup ombryt](https://github.com/marketplace/actions/setup-ombryt) on the GitHub Marketplace) installs a release,
checks it against its checksums and its build provenance, and puts it on the `PATH`:

```yaml
steps:
  - uses: actions/checkout@v7
    with:
      fetch-depth: 0   # for "Last updated"
  - uses: Hexagon/ombryt@v0
    with:
      version: latest
  - run: ombryt -C docs build --strict
```

| Input | Default | What it does |
| ----- | ------- | ------------ |
| `version` | `latest` | the version to install, such as `0.7.0` |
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
