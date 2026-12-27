---
title: Migrating from Hugo
nav_title: From Hugo
description: "Move a Hugo blog or documentation site to ombryt: content, front matter and permalinks move, Go templates do not."
parent: Migrating to ombryt
nav_order: 5
---

Hugo is also a single fast binary, and does more. The reason to move is simplicity: Jinja templates instead of Go
templates, and fewer concepts to keep in your head.

```sh
curl -O https://ombryt.56k.guru/migrate.py
pip install pyyaml
python3 migrate.py old-site new-site
uvx ombryt -C new-site serve    # or ombryt, if it is installed
```

`old-site` is the directory with `hugo.toml` (or `config.toml`). A site with `content/posts`, `post` or `blog`,
or with a section that has `:year` in its `[permalinks]`, becomes a blog. Any other becomes documentation, and so does
one with more pages in `content/docs` than posts. `--as docs` or `--as blog` decides it yourself.

## What it does

| Hugo | ombryt |
| ---- | ------ |
| `content/posts/hello.md` | `src/posts/hello.md` |
| page bundles (`hello/index.md` and its images) | the same |
| `static/` | `src/` |
| `slug`, `url`, `[permalinks]` and `uglyURLs` | the same URL, as `url` in the front matter |
| `weight`, `linkTitle` | `nav_order`, `nav_title` |
| `lastmod`, `summary` | `updated`, `description` |
| `expiryDate` in the past, `date` in the future | `draft: true` |
| `ref`, `relref`, `figure`, `highlight` | links, images and code blocks |
| `hint`, `notice`, `alert`, `callout` | alerts, such as `> [!NOTE]` |

## Left for you

- **The theme.** Go templates do not move. Start from the layouts in `src/_includes/`.
- **Other shortcodes**: the script lists the pages.
- **The feed** is at `/feed.rss`, where Hugo has `/index.xml`. Set `rss = "/index.xml"` under `[[feeds]]` to keep
  your subscribers.
- **Tag pages** are at `/archive/<tag>/`. For Hugo's `/tags/<tag>/`, change both `url` lines in `src/archive.jinja`,
  and the links in `src/_includes/`.
- **`aliases`** that start with `/` are kept. For the others, which Hugo reads from the page's own address, the
  script lists the pages.
- **Other languages** than the main one are not copied.
- **Publishing**: replace the Hugo workflow with [the ombryt one](/guide/migrating/#publish-with-github-actions).

[Gaps](/guide/migrating/#gaps-and-what-to-do-about-them) has the rest, and what to do instead.
