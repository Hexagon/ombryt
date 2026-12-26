---
title: Page data
description: The fields ombryt reads from front matter, and the ones it sets.
nav_order: 3
---

## Fields ombryt reads

| Field | |
| ----- | - |
| `title` | used by feeds, the sitemap's neighbours, meta tags and search |
| `layout` | the template to render the page with |
| `url` | the page's URL instead of the one from its path; must start with `/` |
| `aliases` | old addresses of the page, which [lead to it](/guide/content/#urls) |
| `date`, `updated` | see [Dates](/guide/content/#dates) |
| `tags` | a list (or a comma-separated string); queries match on it |
| `draft` | `true` leaves the page out |
| `description`, `intro` | summaries for feeds, meta tags and search |
| `author` | a name, or `{ name, url }`, for [JSON-LD](/guide/seo-and-ai/#json-ld); otherwise `site.author` |
| `seo_title` | the title in link previews (`og:title`) instead of `title`, and `<title>` in the docs theme |
| `metas` | meta tag values, or `false`; see [Meta tags](/guide/seo-and-ai/#meta-tags) |
| `priority` | written to the sitemap |
| `sitemap` | `false` leaves the page out of the sitemap and `llms.txt` |
| `robots` | for `<meta name="robots">`; `noindex` also leaves the page out of the sitemap and `llms.txt` |
| `llms` | `false` leaves the page without a markdown version, and out of `llms.txt` |
| `search` | `false` leaves the page out of the search index |
| `taxonomy` | makes a template page into [taxonomy pages](/guide/templates/#taxonomy-pages) |

## Fields ombryt sets

| Field | |
| ----- | - |
| `url` | the page's URL, such as `/posts/hello/` |
| `src` | its path in the source directory |
| `edit_url` | where the page's file can be edited, when [`build.repo_url`](/reference/configuration/#build) is an address on GitHub or GitLab with `/blob/<branch>` and the source directory is in a git repository. A value of your own is kept |
| `slug` | the last part of its URL |
| `date`, `updated` | in RFC 3339, UTC; `updated` also [from git](/guide/content/#dates-from-git) |
| `content` | the HTML of a markdown page |
| `source` | the markdown of a markdown page, without front matter |
| `toc` | `[{level, text, id, children}]` |
| `reading` | `{words, minutes}` |
| `term`, `terms`, `query` | on taxonomy pages |
| `parent_url`, `parent`, `grand_parent` | with `build.infer`: the URL and title of the page above, and the title of the one above that |

Everything else is yours: `series`, `part`, `header`, `enable_toc`… are all just data for your templates.
