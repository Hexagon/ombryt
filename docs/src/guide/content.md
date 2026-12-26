---
title: Content and data
description: Pages, front matter, the data cascade, URLs, dates and static files.
nav_order: 3
---

Everything ombryt builds comes from the source directory (`src/` by default).

## What becomes what

| File | Becomes |
| ---- | ------- |
| `*.md` | A page: markdown rendered to HTML, then put through its layout |
| `*.jinja` | A page that is a template itself, such as `index.jinja` or `feed.xml.jinja` |
| `_data.yaml`, `_data.json`, `_data.toml` | Data for every page in that directory and below |
| Anything else | Copied to the output as it is |

Files and directories whose names start with `_` or `.` are skipped, as is the template directory (`_includes/`).
To copy some anyway, such as `_redirects` or `.well-known`, list them in
[`build.include`](/reference/configuration/#build).
`build.ignore` in `ombryt.toml` skips more paths.

## Front matter

A page can start with YAML between `---` lines, or TOML between `+++` lines:

```markdown
---
title: Ownership and borrowing
description: The one big idea that makes Rust different.
tags: [rust, guide]
part: 4
---

The body, in markdown.
```

Every field is available to templates, both by name (`{{ title }}`) and on `page` (`{{ page.title }}`). Some fields
mean something to ombryt; [Page data](/reference/page-data/) lists them. A field named `site` or `search` is only
on `page`: by name, those are always the template globals.

## The data cascade

Data is merged from the outside in: `src/_data.yaml`, then the `_data.*` of each directory on the way down, then the
page's front matter. Objects merge key by key, `tags` lists are joined, and everything else is replaced by the
innermost value.

```text
src/_data.yaml              layout: base.html
src/posts/_data.yaml        layout: post.html, tags: [post]
src/posts/rust/_data.yaml   tags: [rust], series: { title: The guide to Rust }
src/posts/rust/2026-11-09_introduction.md
                            title: Introduction, part: 1
```

The introduction ends up with `layout: post.html`, `tags: [post, rust]`, the series and its own title and part.

## URLs

A page's URL comes from its path. Directory and file names are made into slugs (lower case, `_` and spaces become
`-`), a leading `YYYY-MM-DD_` or `YYYY-MM-DD-` is taken off, and pages get clean URLs:

| Source | URL | File |
| ------ | --- | ---- |
| `src/about.md` | `/about/` | `about/index.html` |
| `src/posts/2023-09-06_Getting_Started.md` | `/posts/getting-started/` | `posts/getting-started/index.html` |
| `src/posts/ssh/2023-09-21_index.md` | `/posts/ssh/` | `posts/ssh/index.html` |
| `src/index.jinja` | `/` | `index.html` |
| `src/llms.txt.jinja` | `/llms.txt` | `llms.txt` |

`url: /somewhere/` in the front matter sets the URL directly; `url: /404.html` writes that file. Two pages with the
same URL stop the build.

When a page moves, `aliases` keeps its old addresses working, also on hosts without redirects of their own, such as
GitHub Pages:

```yaml
aliases: [/old/address/, /older.html]
```

Each gets a small page that sends the reader on to the page, with a canonical link to it and `noindex`. They are not
in the sitemap, the search index or `llms.txt`. An alias where there already is a page, a file or another alias is
a warning, and an error with `--strict`.

## Links between files

Link to another page or file as you would on GitHub, by its path from the file you are writing in:

```markdown
See [installation](guide/installation.md#linux).

![The editor](images/editor.png)
```

ombryt turns a relative path to a source file into the URL it gets on the site (`/guide/installation/#linux`), so the
same markdown works in the repository, in an editor and on the site. This also covers `href`, `src` and `srcset` in
HTML inside markdown. Other links are left as they are: URLs, paths from the root (`/guide/installation/`), and
relative paths that name no source file. A path to a draft is reported by the
[link check](#link-check).

A path that leads out of the source directory, such as `../CONTRIBUTING.md` from `docs/`, has no page on the site. Say
where the repository can be read, and such links go there:

```toml
[build]
repo_url = "https://github.com/you/project/blob/main"
```

The file must exist, in the same git repository. Links to directories get `tree` and images `raw` in place of `blob`,
as GitHub and GitLab have them. Without the setting the link check reports the links.

A [folder of plain markdown](/guide/docs-sites/#a-folder-you-already-have) needs the setting only when the guess is
wrong: for a repository on GitHub or GitLab the address is worked out with `git`, from the `origin` remote and the
branch that is checked out.

## Link check

Every build checks the links in every HTML page: `href` and `src` values that point into the site, including
absolute links to `site.url`, must lead to a file of the build, and a `#fragment` into a page must name an element
id there. Problems are printed as warnings. `ombryt build --strict` or `build.strict_links = true` makes them
errors.

```
warning: docs/guide/use.md:12: broken link missing.md
```

A problem names the file it is in, and the first line that has the link. A link that a layout makes has no line. In
GitHub Actions the problems are annotations too, so a pull request shows them where they are.

`ombryt build` also gives [recommendations](/guide/seo-and-ai/#recommendations), such as a description for each page.
They are never errors.

## Dates

`date` and `updated` can be given in the front matter as `2023-09-21`, `2023-09-21 10:00:00`, or RFC 3339
(`2023-09-21T10:00:00+02:00`). Without `date`, a date at the start of the file name is used. Dates are stored as
UTC (`2023-09-21T00:00:00Z`), so they sort as text, and the [`date` filter](/reference/filters/) formats them.

### Dates from git

```toml
[build]
git_dates = true
```

Markdown pages without `updated` then get it from git: the time of the last commit that changed the file. It is on in
the docs theme, which shows it below the page; `git_dates = false` turns it off. An `updated` in the front matter wins.
A file that is not committed, or a folder outside of a git repository, gets no date. `updated` is also in the
[sitemap](/guide/seo-and-ai/#sitemap), the [JSON-LD](/guide/seo-and-ai/#json-ld) and the
[markdown versions](/guide/seo-and-ai/#markdown-for-ai-agents) of the pages, and in feeds.

This needs the history of the repository. `actions/checkout` fetches only the last commit, which would give every page
the same date, so the dates are left out then, with a warning. Fetch all of it:

```yaml
- uses: actions/checkout@v7
  with:
    fetch-depth: 0
```

The [reusable workflow](/guide/deploying/#github-pages) does that.

## Drafts

Pages with `draft: true` are left out of the build, the feeds, the sitemap and every `search`. `--drafts` (on
`build` and `serve`) or `build.drafts = true` brings them back.

## Markdown

ombryt uses [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark): CommonMark with tables, footnotes,
strikethrough, task lists, definition lists and GitHub-style alerts. Headings get ids from their text, and
`## Title {#custom-id .class}` sets them. Fenced code blocks with a language are
[highlighted](#syntax-highlighting) when the site is built. HTML in markdown is passed through.

## Images

`![The settings page](shots/settings.png)` works as it does on GitHub: the path is from the file it is written in.

With `image_sizes = true` under `[markdown]`, an image in markdown that is one of the site's files gets its `width` and
`height`, read from the file, so the text does not jump when the image arrives. Every image but the page's first also
gets `loading="lazy"` and `decoding="async"`, and is fetched when the reader is near it. The docs theme has it on.

- The files are not changed, and an image that says its `width`, `height` or `loading` keeps what it says.
- Read: PNG, JPEG, GIF, WebP, and an SVG whose `width` and `height` are in pixels. An AVIF image, a file that is not
  understood and an image from another site are left as they are.
- With the attributes, the stylesheet needs `img { max-width: 100%; height: auto; }`, or a narrow screen squeezes the
  image. The docs theme has that rule, and so have most CSS frameworks. This is why the setting is off in a site
  without a theme.

A layout's own images are not touched. There, the [`image_size` filter](/reference/filters/) gives the numbers:

```jinja
{% set size = image | image_size %}
<img src="{{ image | url }}" alt=""{% if size %} width="{{ size.width }}" height="{{ size.height }}"{% endif %}>
```

## Syntax highlighting

Fenced code blocks with a language are highlighted when the site is built, with the grammars and themes of
[bat](https://github.com/sharkdp/bat). The HTML has CSS classes, not colours, and ombryt writes the stylesheet:

```toml
[highlight]
theme = "OneHalfDark"               # ombryt themes lists them
light_theme = "OneHalfLight"        # optional
light_selector = "[data-theme=light]" # or "@media (prefers-color-scheme: light)"
css = "/css/highlight.css"
prefix = "hl-"
```

Link the stylesheet from your layout. Common short names work (`sh`, `js`, `ts`, `rs`, `yml`, …); an unknown
language gives a plain, escaped block.
