---
title: Configuration
description: Every setting in ombryt.toml, with its default.
nav_order: 2
---

`ombryt.toml` is in the project's root. Every setting has a default, so the file can be empty or missing. Unknown
settings are an error, so that typos do not pass unnoticed.

In [a plain folder of markdown](/guide/docs-sites/#a-folder-you-already-have), one without `src/`, three defaults are
others: `src = "."`, `theme = "docs"` and `infer = true`.

## [site]

| Setting | Default | |
| ------- | ------- | - |
| `url` | `"http://localhost:8000"` | the public URL, for absolute links, feeds, the sitemap and meta tags |
| `title` | `""` | |
| `description` | `""` | |
| `language` | `"en"` | |
| `author` | none | `{ name, url, email }` |
| `extra` | `{}` | anything else, for templates as `site.extra` |

If `url` has a path (`https://example.com/blog`), links from the root get it in the built pages; see
[A site under a path](/guide/deploying/#a-site-under-a-path).

## [build]

| Setting | Default | |
| ------- | ------- | - |
| `src` | `"src"` | source directory |
| `out` | `"_site"` | output directory; emptied before each build, and must be inside the project |
| `theme` | none | a [theme](/guide/themes/): [built in](/themes/) (`"docs"`), a directory in the project, or a repository (`"github:you/theme@v1.0.0"`) |
| `infer` | `false` | for plain markdown: README files as index pages, titles from headings, GitHub's heading ids, and a navigation (in the docs theme) from the directories |
| `templates` | `"_includes"` | template directory, relative to `src` |
| `ignore` | `[]` | files and directories, relative to `src`, that are neither pages nor copied. Until 1.0, an entry also leaves out paths whose names only start with it (`draft` and `drafting.md`), with a warning |
| `include` | `[]` | paths relative to `src` that are used although their names start with `.` or `_`, such as `.well-known` |
| `repo_url` | `""` | where the repository's files can be read, such as `https://github.com/you/project/blob/main`, for [links out of `src`](/guide/content/#links-between-files). With `infer`, the default is worked out from the `origin` remote on GitHub or GitLab |
| `git_dates` | `false` | give markdown pages without `updated` the time of the [last commit that changed them](/guide/content/#dates-from-git); `true` in the docs theme |
| `drafts` | `false` | include `draft: true` pages |
| `strict_links` | `false` | fail on broken internal links, on taxonomy terms whose pages clash, and on blocks that the theme does not have |
| `words_per_minute` | `275` | for `reading.minutes` |

## [markdown]

| Setting | Default | |
| ------- | ------- | - |
| `smart_punctuation` | `false` | curly quotes, dashes and ellipses |
| `toc_levels` | `[2, 3]` | heading levels in `toc` |
| `heading_anchors` | `false` | add a `#` link to each heading |
| `image_sizes` | `false` | give [images](/guide/content/#images) in markdown their `width` and `height` from the files, and load all but a page's first when they are near; `true` in the docs theme |

## [highlight]

| Setting | Default | |
| ------- | ------- | - |
| `enabled` | `true` | |
| `theme` | `"base16-ocean.dark"` | see `ombryt themes` |
| `light_theme` | none | a second theme, scoped under `light_selector` |
| `light_selector` | `"[data-theme=light]"` | a selector, or an `@media` query |
| `css` | `"/css/highlight.css"` | where the stylesheet is written; `""` for none |
| `prefix` | `"hl-"` | class prefix |

## [[feeds]]

One entry per set of feeds; none by default.

| Setting | Default | |
| ------- | ------- | - |
| `query` | `"post"` | which pages, newest first |
| `limit` | `20` | |
| `rss` | `"/feed.rss"` | |
| `atom` | none | |
| `json` | `"/feed.json"` | JSON Feed 1.1 |
| `content` | `"intro"` | `full`, `intro` or `none` |
| `exclude_tags` | `[]` | |
| `title`, `description` | the site's | |

## [sitemap]

| Setting | Default |
| ------- | ------- |
| `enabled` | `true` |

## [metas]

| Setting | Default | |
| ------- | ------- | - |
| `enabled` | `true` | |
| `image` | none | default share image |
| `twitter` | none | the site's handle, for `twitter:site` |
| `generator` | `true` | add `<meta name="generator">` |
| `json_ld` | `false` | add [JSON-LD](/guide/seo-and-ai/#json-ld); `true` in the docs theme |
| `humans` | `false` | write [`/humans.txt`](/guide/seo-and-ai/#humans-txt) |

## [llms]

| Setting | Default | |
| ------- | ------- | - |
| `enabled` | `false` | write [a markdown version of each page, `/llms.txt` and `/llms-full.txt`](/guide/seo-and-ai/#markdown-for-ai-agents); `true` in the docs theme |
| `query` | `""` | which pages |
| `description` | the site's | what the site is about, at the top of `llms.txt` |

## [search]

| Setting | Default | |
| ------- | ------- | - |
| `index` | `""` | output path of the index, such as `/search.json`; empty for none |
| `query` | `""` | which pages |
| `text` | `true` | include the body text |
| `max_text` | `0` | characters per page, 0 for all |

## A full example

```toml
[site]
url = "https://hexagon.56k.guru"
title = "Hexagon's Blog"
description = "Code, servers and security."
author = { name = "Hexagon", url = "https://hexagon.56k.guru" }

[highlight]
theme = "OneHalfDark"
light_theme = "OneHalfLight"

[[feeds]]
query = "post"
rss = "/feed.rss"
json = "/feed.json"
exclude_tags = ["post", "standalone"]

[search]
index = "/search.json"
query = "post"
```
