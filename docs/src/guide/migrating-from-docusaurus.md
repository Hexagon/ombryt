---
title: Migrating from Docusaurus
nav_title: From Docusaurus
description: "Move Docusaurus docs to ombryt: pages, categories and admonitions become plain markdown, with no Node.js or React."
parent: Migrating to ombryt
grand_parent: Guide
nav_order: 2
---

This suits documentation that is mostly markdown. If your pages are full of React components, or you need versions or
translations of the docs, stay with Docusaurus.

```sh
curl -O https://ombryt.56k.guru/migrate.py
pip install pyyaml
python3 migrate.py old-site new-site
uvx ombryt -C new-site serve    # or ombryt, if it is installed
```

`old-site` is the directory with `docusaurus.config.js` (or `.ts`).

## What it does

| Docusaurus | ombryt |
| ---------- | ------ |
| `docs/intro.mdx` | `src/docs/intro.md`, still at `/docs/intro/` |
| `static/` | `src/` |
| `sidebar_position`, `sidebar_label` | `nav_order`, `nav_title` |
| `_category_.json` | the section's own page |
| `slug`, `id`, number prefixes | the same URL as before, as `url` where it is needed |
| `:::note Title` | `> [!NOTE]`, with the title in bold |
| `<Tabs>`, `<TabItem label="npm">` | [tabs](/guide/docs-sites/#tabs-for-code) if each has one code block, or else the label in bold, then the content |
| `redirects` of `plugin-client-redirects` | [`aliases`](/guide/content/#urls) in the pages they lead to |
| `last_update` with a `date` | `updated` |
| `import` lines, `{/* comments */}` | removed |

Search and the link check are built in, and need no service or plugin.

## Left for you

- **Other components** (`<MyChart />`): the script lists the pages. Replace them with markdown or HTML.
- **`sidebars.js` is code, and is not read.** The navigation follows the directories. Adjust `nav_order`.
- **Redirects from `createRedirects`** are code, and are not read. Write them as `aliases` in the pages.
- **The site's address**, if it is a variable in the configuration: set `url` in `ombryt.toml`.
- **The blog, React pages, old versions and translations** are not copied.
- **Trailing slashes**: `/docs/intro` becomes `/docs/intro/`. Most hosts redirect by themselves.
- **Publishing**: replace `docusaurus deploy` or its workflow with [the ombryt one](/guide/migrating/#publish-with-github-actions).

[Gaps](/guide/migrating/#gaps-and-what-to-do-about-them) has the rest, and what to do instead.
