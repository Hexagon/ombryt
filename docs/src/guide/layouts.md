---
title: Layouts
description: "The kinds of site that ombryt has layouts for: documentation, a product's front page and a blog, and how a page gets one."
nav_order: 2
nav_open: true
---

A layout is what a kind of page has on it, and a [theme](/themes/) is how it looks. Begin with the kind of site that you
want to make:

| Site | What it has | Begin with |
| ---- | ----------- | ---------- |
| [Documentation](/guide/docs-sites/) | navigation, search, "On this page", links to the previous and next page | `ombryt init my-docs --theme docs`, or `ombryt serve docs` for a folder you have |
| [Product](/guide/product-sites/) | a front page with features, screenshots and questions, and documentation | `ombryt init my-app --theme product` |
| [Blog](/guide/blogs/) | posts, tags, an archive and feeds | `ombryt init my-site` |

## More than one in a site

The layouts for documentation and products are in every [built-in theme](/themes/), and each page can have its own:

```yaml
layout: product.html   # the front page of a product
layout: page.html      # documentation; what pages have without a layout
```

The blog's layouts are not in the themes. They are files in the site that `ombryt init` makes.

## A layout of your own

A template in `src/_includes/` is a layout: a page with `layout: recipe.html` uses `src/_includes/recipe.html`.
[Templates and layouts](/guide/templates/) explains how to write one.
