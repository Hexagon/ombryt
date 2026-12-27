---
title: Book theme
nav_title: Book
layout: theme.html
theme: book
intro: "Set like a printed manual, with a serif and a narrow column. For guides that are read from start to end."
description: "Set like a printed manual, with a serif and a narrow column. For guides that are read from start to end. One of ombryt's built-in themes, shown live."
parent: Themes
nav_order: 2
hide_toc: true
---

```toml
[build]
theme = "book"
```

For a new site: `ombryt init my-docs --theme book`.

It uses the serif that the reader's system has, such as Iowan Old Style or Palatino, so there is no font to load.

The [colours and fonts](/guide/docs-sites/#colours-and-fonts) are variables that you can set, and
[every part of a page](/guide/themes/) can be replaced.
