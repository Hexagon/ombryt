---
title: Migrating from Jekyll
nav_title: From Jekyll
description: "Move a Jekyll blog, a GitHub Pages site or Just the Docs to ombryt: posts keep their permalinks, and Ruby is not needed."
parent: Migrating to ombryt
nav_order: 4
---

```sh
curl -O https://ombryt.56k.guru/migrate.py
pip install pyyaml
python3 migrate.py old-site new-site
uvx ombryt -C new-site serve    # or ombryt, if it is installed
```

`old-site` is the directory with `_config.yml`. A site with posts becomes a blog, any other becomes documentation, and so
does one with more pages in `_docs`, `docs` or `documentation` than posts. `--as docs` or `--as blog` decides it yourself.
[Just the Docs](https://just-the-docs.com) sites are the easiest: `nav_order`, `parent` and `nav_exclude` mean the
same in ombryt's docs theme.

## What it does

| Jekyll | ombryt |
| ------ | ------ |
| `_posts/2024-05-01-hello.md` | `src/posts/2024-05-01-hello.md` |
| `permalink`, in the configuration and in pages | the same URL, as `url` in the front matter |
| `redirect_from` | `aliases` |
| `_drafts/`, `published: false` | `draft: true` |
| `categories` and `tags` | `tags` |
| collections | directories of pages |
| `{% highlight ruby %}` | a fenced code block |
| `{% include_relative part.md %}` | the text itself |
| `<div markdown="1">` | `<div>`, with blank lines around the markdown in it |
| `{% link %}`, `{% post_url %}`, `relative_url` | the address itself |
| `{: .note }` | `> [!NOTE]` |
| `jekyll-feed`, `jekyll-sitemap`, `jekyll-seo-tag` | built in |

## Left for you

- **Layouts and includes.** Liquid and [MiniJinja](/guide/templates/) look alike, but are not the same. Start from the
  layouts in `src/_includes/` and bring over what you need.
- **Liquid in pages** (loops, `{% include %}`): the script lists the pages.
- **The feed** is at `/feed.atom`, where `jekyll-feed` has `/feed.xml`. Set `atom = "/feed.xml"` under
  `[[feeds]]` to keep your subscribers.
- **Publishing**: GitHub Pages builds Jekyll by itself, but ombryt needs
  [a workflow](/guide/migrating/#publish-with-github-actions), which is a few lines to copy.

[Gaps](/guide/migrating/#gaps-and-what-to-do-about-them) has the rest, and what to do instead.
