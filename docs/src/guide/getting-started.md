---
title: Getting started
description: Install ombryt, make a site and publish it.
nav_order: 1
---

## Install

Use the one you have:

<div class="tabs" data-labels="npm,uv,pip,Homebrew,winget,Cargo">

```sh
npm install --global ombryt
```

```sh
uv tool install ombryt
```

```sh
pip install ombryt    # or: pipx install ombryt
```

```sh
brew tap hexagon/ombryt https://github.com/Hexagon/ombryt
brew install hexagon/ombryt/ombryt
```

```sh
winget install Hexagon.Ombryt
```

```sh
cargo install ombryt --locked
```

</div>

It is the same program in all of them, for Linux and macOS (x86_64 and arm64) and Windows (x86_64). Homebrew is for macOS
and Linux, winget for Windows (open a new terminal afterwards, so that it finds `ombryt`), and Cargo builds it from
source.

**Without installing:** write `npx ombryt` or `uvx ombryt` instead of `ombryt` in the commands below.

**As a download:** unpack the archive for your system from the
[latest release](https://github.com/Hexagon/ombryt/releases/latest), and put `ombryt` somewhere on your `PATH`.
[Releases](/reference/releases/) explains how to check that a download is genuine.

## Make a site

Begin with what you have, or with a starter:

<div class="tabs" data-labels="Existing docs,New docs,Blog or site">

```sh
# in a repository with a docs folder
ombryt serve docs
```

```sh
ombryt init my-docs --theme docs
cd my-docs
ombryt serve
```

```sh
ombryt init my-site
cd my-site
ombryt serve
```

</div>

`serve` builds the site, serves it at `http://127.0.0.1:8000/`, and rebuilds and reloads the browser when a file
changes.

- **Existing docs:** the markdown is used as it is, without configuration.
  [Documentation sites](/guide/docs-sites/#a-folder-you-already-have) says how titles and the menu are made.
- **New docs:** a few pages on the docs theme, to replace with your own. See
  [Documentation sites](/guide/docs-sites/#start-from-scratch). For an app or another product, `--theme product` instead
  also makes [a front page](/guide/product-sites/) with features, screenshots and questions.
- **Blog or site:** a small blog with templates that are yours to change, described [below](#the-blog-starter).

To write the templates yourself, without a starter, see [From scratch](/guide/from-scratch/). To move a site from another
generator, see [Migrating to ombryt](/guide/migrating/).

## Publish

<div class="tabs" data-labels="Existing docs,New docs,Blog or site">

```sh
ombryt build docs --strict    # writes docs/_site/
```

```sh
ombryt build --strict    # writes _site/
```

```sh
ombryt build --strict    # writes _site/
```

</div>

Copy the output directory to any web server or static host. `--strict` makes the build fail on broken internal links,
which is a good default in CI. A [GitHub workflow](/guide/deploying/#github-pages) publishes
documentation to GitHub Pages, and [Deploying](/guide/deploying/) has examples for other sites and hosts.

## The blog starter

`ombryt init my-site` makes this:

```text
my-site/
├── ombryt.toml              site settings
└── src/
    ├── _data.yaml           data for every page (here: the default layout)
    ├── _includes/           templates; never copied to the output
    │   ├── base.html
    │   └── post.html
    ├── index.jinja          the front page, a template
    ├── archive.jinja        one page per tag
    ├── 404.md
    ├── css/style.css        copied as it is
    └── posts/
        ├── _data.yaml       layout and tag for everything in posts/
        └── 2026-01-01_hello-world.md
```

To write a post:

```sh
ombryt new "What I learned this week"
```

This makes `src/posts/<today>_what-i-learned-this-week.md` with some front matter. The date in the file name is
the post's date, and the URL is `/posts/what-i-learned-this-week/`. Add `--draft` to keep it out of the site until
you remove `draft: true`; `ombryt serve --drafts` shows drafts.
