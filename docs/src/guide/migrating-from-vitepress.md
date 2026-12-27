---
title: Migrating from VitePress
nav_title: From VitePress
description: "Move a VitePress site to ombryt: containers, code groups and links become plain markdown, with no Node.js or Vue."
parent: Migrating to ombryt
nav_order: 3
---

This suits documentation that is mostly markdown. If your pages use Vue components, stay with VitePress.

```sh
curl -O https://ombryt.56k.guru/migrate.py
pip install pyyaml
python3 migrate.py old-site new-site
uvx ombryt -C new-site serve    # or ombryt, if it is installed
```

ombryt has to be 0.8.0 or later if the site has a front page with `layout: home`. `old-site` is the directory that has `.vitepress/` in it, often `docs/`.

## What it does

| VitePress | ombryt |
| --------- | ------ |
| `title`, `description`, `sitemap.hostname` in the configuration | `[site]` in `ombryt.toml` |
| the order and the short titles in the sidebar | `nav_order`, `nav_title` |
| `srcExclude`, `rewrites` | the same pages and addresses |
| `public/` | `src/` |
| `/guide/page.html` | the same, as `url` in the front matter |
| `cleanUrls: true` | `/guide/page/` |
| `::: tip Title` | `> [!TIP]`, with the title in bold |
| `::: details` | `<details>` |
| `::: code-group` | [tabs](/guide/docs-sites/#tabs-for-code) |
| `<!--@include: ./part.md-->`, `<<< ./code.js` | the text or the code itself |
| `layout: home`, with its `hero` and `features` | [`layout: product.html`](/guide/product-sites/), with the same texts, buttons and links |
| `<script setup>`, `<style>` | removed |

## Left for you

- **The groups in the sidebar.** The configuration is code, and is not run. The script reads the links that are written
  out in it, for the order and the short titles, but the groups follow the directories. Adjust `parent` and `nav_order`.
- **A front page that is a Vue component** has no text to move. Write it as a
  [product page](/guide/product-sites/).
- **Translations** are copied, each as a group of its own in the navigation.
- **Links from other sites to a heading** that begins with a digit: VitePress writes `#_1-setup`, and ombryt `#1-setup`.
  Links inside the site are changed.
- **Pictures on the front page**: `hero.image` and icons that are image files or SVG are left out, and the script says
  so. Emoji stay. There are [icons to choose from](/guide/product-sites/#sections), and the front page can also have
  screenshots and questions.
- **The site's address**: set `url` in `ombryt.toml`, if the configuration has no `sitemap.hostname`.
- **Vue** (`{{ … }}` and components): the script lists the pages.
- **Publishing**: replace the VitePress workflow with [the ombryt one](/guide/migrating/#publish-with-github-actions).

[Gaps](/guide/migrating/#gaps-and-what-to-do-about-them) has the rest, and what to do instead.
