---
title: Search engines and AI
description: What ombryt writes for search engines, link previews and AI agents, from canonical links and JSON-LD to llms.txt and markdown pages.
parent: Content and data
nav_order: 2
---

Search engines, chat apps and AI agents read a site differently from people. ombryt writes what they look for, from
the same markdown and front matter.

| | On by default | |
| - | ------------- | - |
| [Description, Open Graph and Twitter tags](#meta-tags) | yes | search results and link previews |
| [`sitemap.xml`](#sitemap) | yes | which pages there are, and when they changed |
| [Canonical link](#canonical-links) | yes | which address is the page's own |
| [`robots.txt`](#robots-txt) | yes | where the sitemap is |
| [Markdown pages and `llms.txt`](#markdown-for-ai-agents) | docs theme, new sites | the content without the HTML around it |
| [JSON-LD](#json-ld) | docs theme, new sites | what a page is, for search engines |
| [`humans.txt`](#humans-txt) | no | who made the site |

A file of your own at the same path, or a tag that a template has written, always wins.

## Recommendations

`ombryt build` looks at the finished pages, and says where they do not follow common recommendations:

```
recommendation: 2 pages have no description of their own: src/install.md, src/usage.md; add description to the front matter
```

| It looks for | Recommended by |
| ------------ | -------------- |
| pages without a `<title>`, or with the same one as another page | [Google on titles](https://developers.google.com/search/docs/appearance/title-link) |
| pages without a description, or with the site's (the front page may have that) | [Google on descriptions](https://developers.google.com/search/docs/appearance/snippet) |
| articles in [JSON-LD](#json-ld) without an author | [Google on articles](https://developers.google.com/search/docs/appearance/structured-data/article) |
| images without an `alt` attribute (`alt=""` is right for a decoration) | [Google on images](https://developers.google.com/search/docs/appearance/google-images) |

Each kind is one line, with the first five files. They are advice: they do not count as warnings, and `--strict` does
not fail on them. `ombryt build --silent` leaves them out, and still shows warnings such as broken links.
`ombryt serve` does not show them. Pages with `robots: noindex` are not looked at.

In GitHub Actions each line is also a notice on the page of the workflow run, and the run still passes. To turn them off
there, add `--silent` to the build command, or `silent: true` under `with:` for the
[reusable workflow](/guide/deploying/#github-pages).

## Markdown for AI agents

```toml
[llms]
enabled = true
```

Agents get further with markdown than with HTML. This writes three things:

- **A markdown version of every markdown page**: `/guide/setup/` is also `/guide/setup.md` and, as the llms.txt format
  has it, `/guide/setup/index.md`. It starts with the page's own address, its dates, title and
  `intro`, and links and images get absolute addresses. Each page points to its markdown with
  `<link rel="alternate" type="text/markdown">`.
- **`/llms.txt`**: an index of those pages in the [llms.txt](https://llmstxt.org) format, with their descriptions, in
  the order of the navigation, and links to `llms-full.txt` and the feeds. Each page in it points to it with
  `<link rel="describedby">`.
- **`/llms-full.txt`**: all the pages in one file.

`llms: false` or `sitemap: false` leaves a page out, and `query` in `[llms]` chooses pages, such as `query = "post"`.
`description` in `[llms]` replaces the site's description at the top of both files.
Pages made by templates have no markdown and are not included. HTML inside markdown stays HTML.

A layout can show more than the page's text, such as a list in the front matter. To have that here and in the search
index too, put a template with the name of the layout next to it, with `.md` for `.html`. It gets the same variables, and
`content` is the page's markdown. For `src/_includes/recipe.html`, this is `src/_includes/recipe.md`:

```jinja
{% for item in ingredients %}- {{ item }}
{% endfor %}
{{ content }}
```

What it is good for: tools that read documentation while they work, such as coding agents.
[Mintlify measured](https://www.mintlify.com/blog/how-agents-use-documentation) that agents that read `.md` pages found
85 % of the pages they needed, against 74 % for the others. It does not help a site rank:
[Google Search ignores these files](https://searchengineland.com/google-says-llms-txt-files-wont-harm-or-help-your-search-rankings-480264).

## Meta tags

Every HTML page gets a description, Open Graph and Twitter tags in its `<head>`, unless the template has written
them already. They come from the page:

| Tag | From |
| --- | ---- |
| `description`, `og:description` | `metas.description`, `description`, `intro`, or the site description |
| `og:title` | `metas.title`, `seo_title` or `title` |
| `og:image`, `twitter:image` | `metas.image` or `[metas] image` in `ombryt.toml` |
| `og:type` | `article` for pages with a date, otherwise `website` |
| `article:published_time` | `date` and `updated` |

A value of `"=field"` in `metas` means "the page's `field`", so `metas: { description: "=intro" }` in a
`_data.yaml` works for a whole directory. `metas: false` turns them off for a page, `[metas] enabled = false` for
the site. These switches also cover the [canonical link](#canonical-links) and [JSON-LD](#json-ld).

## Sitemap

`sitemap.xml` lists every HTML page, with `lastmod` from `updated` or `date`, and `priority` if the page has one.
`sitemap: false` or `robots: noindex` leaves a page out; `[sitemap] enabled = false` turns it off. A `sitemap.xml` of your own in
`src/` wins.

## Canonical links

A page can often be reached at several addresses. `<link rel="canonical">` with the page's address under `site.url` is
added to each page that has none. It needs `site.url`, so set that first.

Without `site.url`, the addresses in the sitemap, the feeds, `llms.txt` and the link previews are
`http://localhost:8000`, and there are no canonical links. `ombryt build` warns about it. Set `url` under `[site]`, or
build with `--url https://example.com` where the address is known only when the site is built.

## robots.txt

A site at the root of a domain gets a `robots.txt` that allows everything and names the sitemap. Crawlers do not
look for it under a path (`https://user.github.io/repo/`), so there is none for such a site. To keep crawlers out, or
some of them, write your own `src/robots.txt`.

`robots: noindex` in a page's front matter asks search engines to leave that page out, and removes it from the sitemap
and `llms.txt`. `/404.html` has it already.

## JSON-LD

```toml
[metas]
json_ld = true
```

Adds [schema.org](https://schema.org) data to the pages: `WebSite` on the front page, `BlogPosting` on pages with a
`date`, `WebPage` on other pages with `updated`, and `BreadcrumbList` on pages with a `parent`. The values are those of the
[meta tags](#meta-tags). The author is the page's `author` (a name, or `{ name, url }`), or else
`site.author`, who is also the publisher. The keywords are the page's `tags`, except those in a feed's `exclude_tags`.
A page that already has JSON-LD is left as
it is.

## humans.txt

```toml
[metas]
humans = true
```

Writes a small `/humans.txt` ([humanstxt.org](https://humanstxt.org)) with the name and address in `site.author`, but
not the e-mail address. For more to say, write your own `src/humans.txt`.
