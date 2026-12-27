---
title: Product sites
nav_title: Product
seo_title: "Product sites: a landing page and documentation from markdown · ombryt"
description: Make a product's landing page and its documentation as one static site, from markdown. Features, screenshots, questions and a call to action.
parent: Layouts
nav_order: 2
---

A site for an app, a library or another project usually has two parts: a front page that shows what it is, and its
guides and documentation. In ombryt they are one site with one theme, and each page says which kind it is with
`layout`:

| Page | Layout |
| ---- | ------ |
| the front page (landing page), with features, screenshots and questions | `layout: product.html` |
| documentation, with the navigation at the side | `page.html`, which pages have without a `layout` |

To begin with a whole site, which you can [see here in every theme](//ombryt.56k.guru/examples/product/):

```sh
ombryt init my-site --theme product
```

A site on [the docs theme](/guide/docs-sites/), or on [another built-in one](/themes/), already has the layout: write
[a front page](#the-front-page) as below. No setting has to change, and the page has the theme's colours and fonts.

![The front page of the same product in six themes, light and dark: docs, book, slate, terminal, contrast and compact.](../product-themes.png)

## The front page

A page with `layout: product.html` is made from its front matter. This is a whole one:

```markdown
---
title: My Project
layout: product.html
nav_exclude: true
hero:
  title: One thing, done well
  text: What it does for you, in a sentence or two.
  actions:
    - { title: Get started, url: /guide/installation/ }
    - { title: Source code, url: https://github.com/you/project }
sections:
  - type: cards
    title: What it does
    items:
      - { title: Fast, icon: bolt, text: Ready before you are. }
      - { title: Private, icon: lock, text: Nothing leaves your computer. }
  - type: content
    title: How it works
  - type: faq
    title: Questions
    items:
      - { question: Is it free?, answer: Yes. }
---

The text of the page is ordinary markdown.
```

Texts are markdown, and what you leave out is not shown. `hero` has:

| Field | |
| ----- | - |
| `title`, `tagline`, `text` | the heading (without one, the page's `title`), a second line in it, and the text below |
| `actions` | buttons: `[{ title, url }]`. The first one stands out |
| `note` | a line below the buttons, such as an install command |
| `badge` | a small link above the heading: `{ title, url }` |
| `image` | [an image](#images) behind the text, which is darkened so that the text can be read |

## Sections

`sections` are shown in the order you write them. Each has a `type`, and can have a `title`, a `text` below it and an
`id` to link to (`/#features`). The types are:

| Type | Shows | Fields |
| ---- | ----- | ------ |
| `cards` | features, audiences or links | `items`: `[{ title, text, url, icon, label }]`. `columns`: the most in a row (3). `after`: text below the cards |
| `screenshots` | one image at a time in a browser window, with a tab for each | `items`: `[{ title, image, phone }]`, two [images](#images), where `phone` is optional. `address`: in the window's address field. `image` and `phone` next to `items`: what all of them have in common, such as `width` |
| `content` | the page's own text | |
| `faq` | questions and answers | `items`: `[{ question, answer }]` |

Without a section of the type `content`, the page's text comes last.

The `icon` of a card is one of `bell`, `bolt`, `book`, `box`, `chat`, `chip`, `clock`, `code`, `cog`, `database`,
`desktop`, `download`, `globe`, `heart`, `lock`, `map`, `page`, `phone`, `plus`, `puzzle`, `refresh`, `search`, `server`,
`shield`, `star`, `terminal`, `users` and `wifi`. For another, such as `icon: boat`, add `src/_includes/icon-boat.html`
with an `<svg class="icon" viewBox="0 0 24 24" aria-hidden="true">`. Icons are drawn as lines.

### A section of your own

`type: numbers` uses the template `src/_includes/section-numbers.html`, which has the section as `s`:

```jinja
<ul>
  {% for item in s.items %}<li><strong>{{ item.value }}</strong> {{ item.title }}</li>{% endfor %}
</ul>
```

The section's title and text are above it. `src/_includes/section-numbers.md` is the same as markdown, for the search
and for AI agents; without it, they get the title and the text only. A file with the name of one of the types above, such as
`section-faq.html`, replaces that one.

### Images

An image is `{ src, alt, width, height }`. ombryt does not convert images, but it can offer smaller files that you have
made: with `formats: [avif, webp]` and `widths: [800, 1600]`, `/img/shot.png` is also offered as
`/img/shot-800.avif`, `/img/shot-1600.avif` and the same in WebP. Without `widths`, it is `/img/shot.avif`. `sizes` is
the [attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#sizes) of the same name.

## For every page

In `src/_data.yaml`:

| Field | |
| ----- | - |
| `cta` | a last call to action above the footer: `{ title, text, actions }`. `cta: false` in a page leaves it out |
| `favicon` | the address of the icon. With `theme = "product"` it is also shown next to the site's title in the header |
| `version` | the current version, such as `1.2.0`. Shown in a badge or a button that has `version: true` |
| `github` | `owner/repository`, see below |

A page of documentation can have a `lead`: a text in larger type below its title.

### The newest release from GitHub

With `github: owner/repository`, the reader's browser asks GitHub's API for the newest release and shows it in place of
`version`, so that the site does not have to be built again. Pre-releases count when `version` is one, such as
`1.0.0-rc.1`. A button with `stars: true` shows the number of stars. Without an answer, the page shows `version` and no
stars.

It is a request to another host from your readers, so say so if your site has a privacy policy. Without `github`, there
is none.

## Search engines

The questions, and `software` if the page has it, are added to the page as [JSON-LD](/guide/seo-and-ai/#json-ld).
`software` has the fields of [SoftwareApplication](https://schema.org/SoftwareApplication); the name, address, description
and `version` are filled in:

```yaml
software:
  applicationCategory: UtilitiesApplication
  operatingSystem: Linux, macOS, Windows
  offers: { "@type": Offer, price: "0", priceCurrency: USD }
```

The front page's text is also in the site's search, in `llms-full.txt` and in the
[markdown version](/guide/seo-and-ai/#markdown-for-ai-agents) of the page.

## Panels in the text

Longer alternatives, such as ways to install, can be shown one at a time, with a tab for each. The blank lines matter:

```markdown
<div class="panels">
<section data-label="Installer">

Run the installer.

</section>
<section data-label="Docker">

Run the image.

</section>
</div>
```

For code blocks alone, use [the docs theme's tabs](/guide/docs-sites/#tabs-for-code).

## Colours and templates

The [docs theme's variables](/guide/docs-sites/#colours-and-fonts) work here, in `src/theme/custom.css`, and there are
four more:

| Variable | |
| -------- | - |
| `--bg-alt` | the background of every other section |
| `--card` | the background of cards and buttons |
| `--on-accent` | the text on the button that stands out, which has the background `--accent` |
| `--product-width` | the width of the sections |

The first three are made from the theme's own colours unless you set them. The stylesheet and the script of the layout,
`theme/product.css` and `theme/product.js`, are only on pages that need them: those with the layout, `cta`, `lead`,
[panels](#panels-in-the-text) or cards. `product_styles: true` in `src/_data.yaml` has them on every page.

The cards can be used in other pages too, such as in a `.jinja` page that lists the guides. The numbers are the level of
the headings and the columns:

```jinja
{% from "blocks.html" import cards %}
{{ cards([{ "title": "Install", "url": "/guide/installation/", "text": "In a minute." }], 2, 2) }}
```

## The product theme

`theme = "product"` is the docs theme with two differences: the site's `favicon` is next to its title in the header, and
the layout's stylesheet is on every page. ombryt 0.7.0 had the layout in that theme only. Sites on it work as before,
and can change to any other theme and keep their front page.
