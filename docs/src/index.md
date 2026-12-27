---
title: ombryt
seo_title: ombryt · Static site generator for documentation and blogs
layout: product.html
nav_exclude: true
description: ombryt is a static site generator for documentation, blogs and other websites. One small binary that turns markdown into a site, with SEO and llms.txt.

hero:
  title: Documentation, blogs and websites from markdown
  text: ombryt is a static site generator in one small binary. Use the markdown you already have, or start from scratch.
  actions:
    - { title: Get started, url: /guide/getting-started/ }
    - { title: See examples, url: /examples/ }
  note: "Already have a folder of markdown? `ombryt serve docs` shows it as a site."

sections:
  - type: cards
    id: make
    title: What do you want to make?
    items:
      - title: Documentation
        icon: book
        url: /guide/docs-sites/
        text: "Navigation, search, and light and dark modes, from a folder you have or a new one: `ombryt init my-docs --theme docs`"
      - title: A product site
        icon: desktop
        url: /guide/product-sites/
        text: "A front page like this one, next to the documentation and in the same theme: `ombryt init my-app --theme product`"
      - title: A blog or website
        icon: globe
        url: /guide/getting-started/#the-blog-starter
        text: "Posts, tags, feeds and drafts, with templates that are yours to change: `ombryt init my-site`"
  - type: content
    id: docs
    title: The docs folder you have, as a site
    text: No configuration, and no changes to the markdown. It still works on GitHub.
  - type: cards
    id: features
    title: What you get
    items:
      - { title: Plain markdown, icon: page, url: /guide/content/, text: "Links between files, headings and alerts work as they do on GitHub." }
      - { title: For search engines and AI, icon: search, url: /guide/seo-and-ai/, text: "Sitemap, JSON-LD, link previews, `llms.txt` and a markdown version of every page." }
      - { title: Links checked on every build, icon: shield, text: "Every internal link and `#fragment`, with the file and line of a broken one." }
      - { title: One binary, icon: box, text: "Linux, macOS and Windows. No runtime, no node_modules, no plugins to keep up to date." }
      - { title: Fast, icon: bolt, text: "Pages are rendered in parallel. A 150-page blog builds in well under a second." }
      - { title: Templates and themes, icon: puzzle, url: /themes/, text: "Six built-in themes to use as they are, change in part or replace with Jinja templates of your own." }
  - type: faq
    id: questions
    title: Questions
    items:
      - question: Can I move a site from another generator?
        answer: "One command moves a site from [MkDocs](/guide/migrating-from-mkdocs/), [Docusaurus](/guide/migrating-from-docusaurus/), [VitePress](/guide/migrating-from-vitepress/), [Jekyll](/guide/migrating-from-jekyll/) or [Hugo](/guide/migrating-from-hugo/), and the pages keep their addresses."
      - question: How does it compare to the others?
        answer: "[Alternatives](/guide/alternatives/) says what ombryt does not have, and when another generator is the better choice."
      - question: Where can I publish the site?
        answer: "Anywhere that serves files. A reusable GitHub workflow publishes to GitHub Pages, and [Deploying](/guide/deploying/) covers other hosts."
      - question: What does the name mean?
        answer: "It is Swedish: *ombrytning* is the step in printing where text is laid out into pages. That is what ombryt does with your markdown."

software:
  applicationCategory: DeveloperApplication
  operatingSystem: Linux, macOS, Windows
  offers: { "@type": Offer, price: "0", priceCurrency: USD }
---

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="/docs-folder-dark.png">
  <img src="/docs-folder-light.png" width="2000" height="1052" loading="lazy" style="width: 100%; height: auto" alt="A docs folder on GitHub with a README and three other entries, next to the website that ombryt makes of it: the same page, with a menu and search.">
</picture>

See it done with the documentation of [fastify](//ombryt.56k.guru/examples/fastify/),
[undici](//ombryt.56k.guru/examples/undici/), [pino](//ombryt.56k.guru/examples/pino/) and
[containerd](//ombryt.56k.guru/examples/containerd/), each built with one command. [More about the examples](/examples/).
