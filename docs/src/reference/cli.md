---
title: Command line
description: Every ombryt command and option.
nav_order: 1
---

```text
ombryt [-C <dir>] <command>
```

`-C <dir>` runs in another project directory (the one with `ombryt.toml`). Without a config file, the
[defaults](/reference/configuration/) are used. `build` and `serve` also take the directory as an argument, and it can
be [a plain folder of markdown](/guide/docs-sites/#a-folder-you-already-have): `ombryt serve docs`.

## build

```sh
ombryt build [dir] [--drafts] [--strict] [--silent] [--url <url>]
```

Builds the site into the output directory, which is emptied first. Prints the number of pages and files, the time
it took, warnings such as broken links, and
[recommendations](/guide/seo-and-ai/#recommendations).

| Option | |
| ------ | - |
| `--drafts` | include pages with `draft: true` |
| `--strict` | fail on broken internal links, on taxonomy terms whose pages clash, and on blocks that the theme does not have |
| `--silent` | leave out the recommendations; warnings are still shown |
| `--url <url>` | build for another URL than `site.url`, such as a preview |

The exit code is 0 on success, 1 when something is wrong with the site or its files, and 2 when the command itself is
written wrong, such as an option that does not exist. That goes for every command.

## serve

```sh
ombryt serve [dir] [--port 8000] [--host 127.0.0.1] [--drafts] [--open]
```

Builds, serves the output, watches the source directory and `ombryt.toml`, rebuilds on changes and reloads open
pages. A failed rebuild prints the error, shows it over the open pages and keeps the last good build.
`--host 0.0.0.0` serves on the local network; `--open` opens a browser.

`ombryt serve` adds a small script to each page that reloads it after a rebuild. Nothing is added by
`ombryt build`. The dev server uses `http://<host>:<port>` as the site URL, so absolute links stay local.

## init

```sh
ombryt init [dir] [--force] [--theme <name>]
```

Writes a starter site into `dir` (default: the current directory): a blog, or with `--theme docs` or another
[built-in theme](/themes/) a documentation site on that theme (with `product`, one for [a product](/guide/product-sites/), with a front page). It stops if there is an `ombryt.toml` already;
`--force` overwrites the starter's files and leaves others alone.

## new

```sh
ombryt new "Title" [--section posts] [--draft]
```

Makes `src/<section>/<today>_<slug>.md` with front matter, and prints its path.

## themes

```sh
ombryt themes
```

Lists the built-in [site themes](/guide/themes/), for `[build] theme`, and the syntax highlighting themes, for `[highlight] theme` and
`light_theme`.
