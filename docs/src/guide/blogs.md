---
title: Blogs
nav_title: Blog
description: "Make a blog from markdown with ombryt: posts with dates and tags, an archive, drafts, RSS, Atom and JSON feeds, and templates of your own."
parent: Layouts
nav_order: 3
---

```sh
ombryt init my-site
cd my-site
ombryt serve
```

This makes a small blog, which you can [see here](//ombryt.56k.guru/examples/blog/). Unlike
[documentation](/guide/docs-sites/) and [product sites](/guide/product-sites/), a blog does not get its look from a
[theme](/themes/): the starter puts a few short templates and a stylesheet in your site, and they are yours to change.

## What is in it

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

## Write a post

```sh
ombryt new "What I learned this week"
```

This makes `src/posts/<today>_what-i-learned-this-week.md` with some front matter. The date in the file name is
the post's date, and the URL is `/posts/what-i-learned-this-week/`.

```markdown
---
title: What I learned this week
description: A sentence for the front page, the feeds and search engines.
tags: [rust]
---

The post, in markdown.
```

`src/posts/_data.yaml` gives every file in the directory the layout `post.html` and the tag `post`, which is how the
templates and the feeds find the posts. That is the [data cascade](/guide/content/#the-data-cascade).

## Drafts

`ombryt new "Not yet" --draft` keeps the post out of the site until you remove `draft: true` from it.
`ombryt serve --drafts` shows drafts. See [Drafts](/guide/content/#drafts).

## Tags

Each tag gets a page, such as `/archive/rust/`, and `/archive/` lists all posts. `src/archive.jinja` makes them; see
[Taxonomy pages](/guide/templates/#taxonomy-pages).

## Feeds

The starter has RSS, Atom and JSON Feed with the 20 latest posts. The settings are in `ombryt.toml`; see
[Feeds](/guide/search/#feeds).

## Change how it looks

- Colours, fonts and sizes: `src/css/style.css`.
- A post, with its date, reading time, tags and links to the posts before and after: `src/_includes/post.html`.
- The front page, with the ten latest posts: `src/index.jinja`.
- The header and the footer: `src/_includes/base.html`.

[Templates and layouts](/guide/templates/) explains how they work, and [From scratch](/guide/from-scratch/) builds a site
like this one a step at a time.

## A blog from another generator

[One command](/guide/migrating/) moves a blog from [Jekyll](/guide/migrating-from-jekyll/) or
[Hugo](/guide/migrating-from-hugo/), and the posts keep their addresses. [hexagon.56k.guru](https://hexagon.56k.guru) is a
blog made with ombryt, with [templates of its own](https://github.com/Hexagon/blog).
