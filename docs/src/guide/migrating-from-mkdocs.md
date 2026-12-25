---
title: Migrating from MkDocs
nav_title: From MkDocs
description: "Move an MkDocs or Material for MkDocs site to ombryt: pages, navigation and admonitions, with the same URLs."
parent: Migrating to ombryt
grand_parent: Guide
nav_order: 1
---

Material for MkDocs gets critical fixes only, [until 5 May 2027](https://squidfunk.github.io/mkdocs-material/blog/2026/02/18/mkdocs-2.0),
and does not work with MkDocs 2.0. Its authors' own successor is [Zensical](https://zensical.org), which is meant to
read your `mkdocs.yml`. ombryt is the option if you want one small binary and no Python.

```sh
curl -O https://ombryt.56k.guru/migrate.py
pip install pyyaml
python3 migrate.py old-site new-site
uvx ombryt -C new-site serve    # or ombryt, if it is installed
```

`old-site` is the directory with `mkdocs.yml`.

## What it does

| MkDocs | ombryt |
| ------ | ------ |
| `site_name`, `site_url`, `site_description` | `[site]` in `ombryt.toml` |
| `nav` | `parent` and `nav_order` in each page; links go to `nav_links` in `src/_data.yaml` |
| a section without a page | a page that lists what is in it |
| `!!! note "Title"` | `> [!NOTE]`, with the title in bold |
| `??? note` | `<details>` |
| `=== "Tab"` | [tabs](/guide/docs-sites/#tabs-for-code) if each has one code block, or else the tab's name in bold, then its content |
| the `redirects` plugin | [`aliases`](/guide/content/#urls) in the pages they lead to |
| `[text](other.md#section)` | `[text](/other/#section)` |
| `use_directory_urls: false` | `url: /page.html` in the front matter |
| `hide: [toc]` | `hide_toc: true` |

Search, highlighting, light and dark mode, "Last updated" from git and the sitemap are built in.

## Left for you

- **Plugins and macros.** What they generated is not in the markdown: API pages from mkdocstrings, the blog plugin's
  lists, social cards.
- **Snippets** (`--8<--`): paste the text in.
- **Redirects to other sites**: the script lists them. Set them up at your host.
- **Overrides and extra CSS**: see [Links and customizing](/guide/docs-sites/#links-and-customizing).
- **Navigation deeper than three levels** is moved up to the third.
- Icons (`:material-…:`) and attributes (`{ .md-button }`) are removed.
- **Publishing**: replace `mkdocs gh-deploy` or its workflow with [the ombryt one](/guide/migrating/#publish-with-github-actions).

[Gaps](/guide/migrating/#gaps-and-what-to-do-about-them) has the rest, and what to do instead.
