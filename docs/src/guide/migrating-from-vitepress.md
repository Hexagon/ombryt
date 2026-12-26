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
| `title`, `description` in the configuration | `[site]` in `ombryt.toml` |
| `public/` | `src/` |
| `/guide/page.html` | the same, as `url` in the front matter |
| `cleanUrls: true` | `/guide/page/` |
| `::: tip Title` | `> [!TIP]`, with the title in bold |
| `::: details` | `<details>` |
| `::: code-group` | [tabs](/guide/docs-sites/#tabs-for-code) |
| `layout: home`, with its `hero` and `features` | [`layout: product.html`](/guide/product-sites/), with the same texts, buttons and links |
| `<script setup>`, `<style>` | removed |

## Left for you

- **The sidebar is code, and is not read.** The navigation follows the directories. Adjust `nav_order`.
- **Pictures on the front page**: `hero.image` and icons that are image files or SVG are left out, and the script says
  so. Emoji stay. There are [icons to choose from](/guide/product-sites/#sections), and the front page can also have
  screenshots and questions.
- **The site's address**: set `url` in `ombryt.toml`.
- **Vue** (`{{ … }}` and components): the script lists the pages.
- **Included files** (`<<<`, `@include`): paste the text in.
- **Publishing**: replace the VitePress workflow with [the ombryt one](/guide/migrating/#publish-with-github-actions).

[Gaps](/guide/migrating/#gaps-and-what-to-do-about-them) has the rest, and what to do instead.
