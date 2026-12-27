---
title: Stability
description: "What stays the same from ombryt 1.0 on: addresses, settings, templates, themes and commands, and what can still change."
nav_order: 7
---

From 1.0 on, **a site that builds with one 1.x version builds with every later one, with the same addresses and the
same content.** This page says what that covers. Until 1.0, a minor version (0.9 → 0.10) can still change what is
listed here, and the [changelog](https://github.com/Hexagon/ombryt/blob/main/CHANGELOG.md) says what to do.

## The rules

1. What is promised is not removed or renamed, and does not get another meaning, before 2.0. What is to go gives a
   warning in at least one 1.x version first.
2. A new feature that changes a site's output is off until you turn it on. Defaults do not change, and that goes for
   the ones that a built-in theme sets too.
3. `--strict` does not get stricter. A new check is a [recommendation](/guide/seo-and-ai/#recommendations), which never
   stops a build, and can become an error in 2.0.
4. Two things can be corrected in any version: security problems, and ombryt doing something else than its documentation
   says. The changelog has them.
5. Fixes are made in the newest version only.

## What it covers

The promise is about what this documentation describes. What it does not mention is not covered.

| | Promised | Not promised |
| - | -------- | ------------ |
| Addresses | how [file names become URLs](/guide/content/#urls), the ids of headings, `aliases` | |
| [Settings](/reference/configuration/) | their names, meanings and defaults | that an older ombryt knows newer settings |
| [Page data](/reference/page-data/) | the fields, the order of the [data cascade](/guide/content/#the-data-cascade), how dates are read | |
| [Templates](/guide/templates/) | layouts, `site`, `page`, `search`, `theme/…`, the [filters](/reference/filters/), the [query language](/reference/queries/), and the syntax of MiniJinja 3 | the text of error messages |
| [Themes](/guide/themes/) | the names of themes, layouts, [blocks](/guide/docs-sites/#blocks), CSS variables, fields and [section types](/guide/product-sites/#sections); the files that a site can add, such as `custom.css` and `head.html`; the format of themes of your own | other HTML, classes and ids; a site's whole copy of a theme's template or stylesheet |
| How themes look | that a variable sets the same thing | exact colours, sizes and icons |
| [Highlighting](/guide/content/#syntax-highlighting) | the class prefix and where the stylesheet is | the classes of single tokens, and which highlighting themes there are: they come from bat |
| [Commands](/reference/cli/) | commands, options and exit codes | the text that is printed |
| [Search index](/guide/search/#the-index) | its fields, for as long as `version` is 1. There can be new ones | how the docs theme's search orders results |
| Feeds, sitemap, `llms.txt` | that they are at the same addresses and valid | their exact content. The [llms.txt](https://llmstxt.org) format is still changing |
| [Installing](/reference/releases/) | the names of the packages and release files, and the inputs of the GitHub action and workflow | the oldest Rust that builds ombryt, and [`migrate.py`](/guide/migrating/) |

A new field in the docs theme gets a name with a prefix, such as `nav_` or `hide_`, and not a common word that a site can
already have in its own data.

## With GitHub Actions

`Hexagon/ombryt@v0` stays on 0.x when 1.0 is out, and `@v1` will follow 1.x. Moving to the next major version is a
change that you make. To stay on one version, set [`version`](/guide/deploying/#a-workflow-of-your-own).

## When 1.0 comes

When people have used 0.9 for a month on sites of their own, and nothing on this page had to change. The
[roadmap](https://github.com/Hexagon/ombryt/blob/main/ROADMAP.md) has what is left.
