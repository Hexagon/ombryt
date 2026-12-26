---
title: My Project
description: "My Project does one thing well. Say here what it is and who it is for: search engines show this text."
layout: product.html
nav_exclude: true

hero:
  badge: { title: New release, url: https://github.com/you/your-project/releases, version: true }
  title: One thing, done well
  tagline: On your own computer.
  text: Say what the product does for its user, in a sentence or two. This page is the front matter of `src/index.md`.
  actions:
    - { title: Get started, url: /guide/installation/ }
    - { title: See it, url: "#screenshots" }
  note: Linux, macOS and Windows. Or `cargo install my-project`.

sections:
  - type: cards
    id: features
    title: What it does
    text: The three or six things that matter most.
    items:
      - { title: Fast, icon: bolt, text: Say how fast and compared to what. }
      - { title: Private, icon: lock, text: "What is stored, and where." }
      - { title: Easy to begin with, icon: terminal, url: /guide/installation/, text: "A card with a `url` is a link, such as this one to the installation." }
  - type: screenshots
    id: screenshots
    title: See it
    text: On a computer and on a phone. Replace the drawings in `src/img/` with your own images.
    address: my-project.example
    image: { width: 1600, height: 900 }
    phone: { width: 390, height: 844 }
    items:
      - title: Overview
        image: { src: /img/overview.svg, alt: "The overview, with a list and a chart" }
        phone: { src: /img/phone.svg, alt: The overview on a phone }
      - title: Details
        image: { src: /img/details.svg, alt: "The details of one item, with a table" }
  - type: content
    id: how
    title: How it works
  - type: faq
    id: faq
    title: Questions
    items:
      - question: Is it free?
        answer: Yes, and the source code is open. The questions here are also in the page's data for search engines.
      - question: What do I need?
        answer: "Say what it runs on. Answers are markdown: see [Installation](/guide/installation/)."

# For search engines: https://schema.org/SoftwareApplication, as it is.
software:
  applicationCategory: UtilitiesApplication
  operatingSystem: Linux, macOS, Windows
  offers: { "@type": Offer, price: "0", priceCurrency: USD }
---

What is below the front matter is ordinary markdown, and is shown where the section of the type `content` is.

```sh
my-project init
my-project run
```

Leave out the sections that you do not need, and put the others in any order.
