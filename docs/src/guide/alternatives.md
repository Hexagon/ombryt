---
title: ombryt and the alternatives
nav_title: Alternatives
description: ombryt compared with MkDocs, Docusaurus, VitePress, Starlight, mdBook, Hugo, Jekyll, Zola, Eleventy and Astro, and when to choose which.
parent: Migrating to ombryt
nav_order: 7
---

ombryt is for blogs and documentation that are mostly markdown, by people who want one small program and little to
maintain. Other generators do more, and are better for some sites. Checked in December 2026; tell us
[if something is wrong](https://github.com/Hexagon/ombryt/issues).

## Documentation

| Generator | Needs | Choose it for | Choose ombryt for |
| --------- | ----- | ------------- | ----------------- |
| [MkDocs](https://www.mkdocs.org) with [Material](https://squidfunk.github.io/mkdocs-material/) | Python | many plugins, API pages from Python code | no Python; Material gets [critical fixes only, until May 2027](https://squidfunk.github.io/mkdocs-material/blog/2026/02/18/mkdocs-2.0) |
| [Docusaurus](https://docusaurus.io) | [Node.js 20](https://docusaurus.io/docs/installation) | React in pages, versions, translations | no Node.js; [search](https://docusaurus.io/docs/search) without a service or plugin |
| [VitePress](https://vitepress.dev) | [Node.js 22](https://vitepress.dev/guide/getting-started) | Vue in pages, translations | no Node.js; feeds and tag pages built in |
| [Starlight](https://starlight.astro.build) | [Node.js 22](https://docs.astro.build/en/install-and-setup/) | components, translations, a polished design | no Node.js; a blog with the same tool |
| [mdBook](https://rust-lang.github.io/mdBook/) | nothing, one binary | a book with chapters, Rust examples that run | sites that are not a book; templates, feeds, a sitemap |

## Blogs and other sites

| Generator | Needs | Choose it for | Choose ombryt for |
| --------- | ----- | ------------- | ----------------- |
| [Hugo](https://gohugo.io) | nothing, one binary | hundreds of themes, translations, image processing, very large sites | Jinja templates; a search index built in |
| [Zola](https://www.getzola.org) | nothing, one binary | translations, image processing, pagination, themes | a docs theme built in; data per directory; page queries |
| [Jekyll](https://jekyllrb.com) | [Ruby, GCC and Make](https://jekyllrb.com/docs/installation/) | GitHub Pages without a workflow, themes | no Ruby; highlighting, feeds and SEO tags without plugins |
| [Eleventy](https://www.11ty.dev) | Node.js | JavaScript in the build, many template languages | no Node.js; feeds, search index and highlighting without plugins |
| [Astro](https://astro.build) | [Node.js 22](https://docs.astro.build/en/install-and-setup/) | interactive sites with React, Vue or Svelte | pages that need no JavaScript build |

## For AI agents

ombryt writes a [markdown version of every page, `llms.txt` and `llms-full.txt`](/guide/seo-and-ai/) itself. For
[MkDocs](https://github.com/pawamoy/mkdocs-llmstxt),
[Docusaurus](https://www.npmjs.com/package/docusaurus-plugin-llms),
[VitePress](https://www.npmjs.com/package/vitepress-plugin-llms) and
[Starlight](https://www.npmjs.com/package/starlight-llms-txt) there are plugins for it.

## What ombryt does not do

Translations, versioned docs, image processing, pagination and plugins. [Gaps](/guide/migrating/#gaps-and-what-to-do-about-them) has a
way around for each. It is also young: there are [seven built-in themes](/themes/) for documentation and product sites, and one starter for
blogs, and few themes by others.

## Try it with your own site

One command copies a site from MkDocs, Docusaurus, VitePress, Jekyll or Hugo into a new directory, and leaves the old
one alone: [Migrating to ombryt](/guide/migrating/). A GitHub Action then
[builds and publishes it](/guide/migrating/#publish-with-github-actions).
