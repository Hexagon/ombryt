---
title: Documentation sites
nav_title: Documentation
description: "The built-in docs theme: a folder of markdown becomes a site with navigation, search, tabs, and light and dark modes."
parent: Layouts
nav_order: 1
---

ombryt has a built-in theme for documentation. A project needs a folder of markdown; the theme brings the layout,
the navigation, search, highlighting and light and dark modes. These pages are made with it. The
[other built-in themes](/themes/) are the same theme with another look, and all of them have
[a front page for a product](/guide/product-sites/).

## A folder you already have

```sh
ombryt serve docs
```

A folder of markdown needs no configuration and no front matter. When there is no `src/` in it, ombryt uses the folder
as it is, with the docs theme:

- `README.md` is the front page, or the index page of its directory, unless there is an `index.md`. A directory
  without either gets a page that lists what is in it.
- A page's title is its first `#` heading. Without one, or when the heading is the same on several pages, it comes
  from the file name: `02-getting-started.md` is "Getting started".
- The navigation follows the directories, in the order of the file names. `nav_order`, `parent` and the other fields
  [below](#navigation) still work where you want something else.
- Links work as on GitHub: [relative paths](/guide/content/#links-between-files), directories, `/docs/usage.md` from
  the root of the repository, and `#fragments`, as headings get the ids that GitHub gives them. A fragment with
  upper case, such as `#Getting-Started`, is written as the id, which is in lower case.

The site's title is the front page's. To set it, and the address, add an `ombryt.toml` to the folder:

```toml
[site]
url = "https://docs.example.com"
title = "My Project"
```

The site is written to `_site/` in the folder; add that to `.gitignore`. All other files in the folder are copied to
the site, except those whose names start with `.` or `_`, and `node_modules`.

Links to files outside of the folder, such as `../CONTRIBUTING.md`, lead to the file in the repository. For a clone
from GitHub or GitLab the address comes from the `origin` remote and the current branch. Anywhere else, or to
name another branch, [say where the repository is](/guide/content/#links-between-files): `repo_url` under `[build]`.

When the address of the repository is known, each page ends with an "Edit this page" link to its file there.
`edit_link: false` in `_data.yaml`, or in a page, leaves it out.

In a git repository, each page also says when it was last updated: the day of the last commit that changed its file.
See [Dates from git](/guide/content/#dates-from-git), also for what your own workflow needs.

A folder that is written for another generator builds too, but what that generator adds to markdown, such as the
`!!! note` of MkDocs, is shown as text. When the folder or the one above has the configuration file of MkDocs,
Docusaurus, VitePress, Jekyll, Hugo or Sphinx, the build ends with a note that says so, with a link to the
[guide for moving the site](/guide/migrating/).

A project with a `src/` can have the same with [`build.infer`](/reference/configuration/#build).

## Start from scratch

```sh
ombryt init docs --theme docs
cd docs
ombryt serve
```

That makes:

```text
docs/
├── ombryt.toml          [build] theme = "docs"
└── src/
    ├── _data.yaml       links in the header and the navigation
    ├── index.md
    └── guide/
        ├── index.md
        ├── installation.md
        └── usage.md
```

## Navigation

In a project with a `src/`, every page with a `title` is in the sidebar. The front matter decides
where:

```markdown
---
title: Installation
parent: Guide       # the title of the page this one is under; leave out for the top level
nav_order: 1        # order among its siblings (then by title)
---
```

Pages nest up to three levels (a page, its children, their children). The previous and next links at the end of
each page follow the same order. Other fields the theme reads:

| Field | |
| ----- | - |
| `seo_title` | the whole text of `<title>`, for search engines and link previews, instead of the title and the site's name |
| `nav_title` | a shorter title for the sidebar and the pager |
| `nav_exclude: true` | leave the page out of the navigation |
| `hide_title: true` | no `<h1>` from the title (when the page has its own) |
| `hide_toc: true` | no "On this page" list |
| `edit_link: false` | no "Edit this page" link |
| `lang` | the page's language, for `<html lang>`, when it is not the site's |
| `grand_parent` | shown in the breadcrumb when the parent has no `parent` of its own |

With more than 30 pages in the navigation, sections are folded: a page that has pages below it gets an arrow that
opens and closes them, and is open when it leads to the page that is shown. Below the first level, the pages of a
folded section are not in the page at all, and the arrow is a part of the link to the section, where they are shown.
That keeps the pages of a large site small. To decide yourself, in `src/_data.yaml` (`_data.yaml` in a plain folder):

| Field | |
| ----- | - |
| `nav_fold: true` | fold the sections, however few the pages are (`false`: never) |
| `nav_open: true` | in a page's front matter: its section is open on every page |

`parent: Guide` in `src/guide/_data.yaml` saves writing it in every page of a directory. The directory's own
`index.md` then needs `parent: ""`.

## Notes and warnings

GitHub's [alerts](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax#alerts)
have a colour and a label, as on GitHub. The kinds are `NOTE`, `TIP`, `IMPORTANT`, `WARNING` and `CAUTION`:

```markdown
> [!WARNING]
> This deletes the output directory.
```

## Tabs for code

The same thing for several package managers or languages: put the code blocks in a `<div class="tabs">` with a label
for each, and leave empty lines around them:

````markdown
<div class="tabs" data-labels="npm,pnpm,yarn">

```sh
npm install croner
```

```sh
pnpm add croner
```

```sh
yarn add croner
```

</div>
````

<div class="tabs" data-labels="npm,pnpm,yarn">

```sh
npm install croner
```

```sh
pnpm add croner
```

```sh
yarn add croner
```

</div>

One block is shown at a time. A choice is made in every group on the page that has the label, and the browser
remembers it for the other pages of the site (in its `localStorage`, as `tab`). On GitHub, and where scripts are off,
the blocks are shown one after another, without the labels. The script, `theme/tabs.js`, is only on pages that have
tabs.

## A page for missing addresses

GitHub Pages and most other hosts show `/404.html` when there is no page at an address. Make one as `src/404.md`:

```markdown
---
title: Not found
url: /404.html
nav_exclude: true
search: false
---

There is no page at this address. Try the search, or [the front page](/).
```

It is left out of the sitemap, and search engines are asked not to list it.

## Links and customizing

`src/_data.yaml` has the links:

```yaml
top_links:            # in the header; in the menu on narrow screens
  - title: GitHub
    url: https://github.com/you/project
nav_links:            # below the navigation
  - title: Changelog
    url: https://github.com/you/project/blob/main/CHANGELOG.md
```

Other things to change without a template of your own:

| To change | Add |
| --------- | --- |
| colours, fonts, sizes | `src/theme/custom.css`, see [below](#colours-and-fonts) |
| the icon | `src/favicon.svg` |
| tags in `<head>` (analytics, scripts) | `src/_includes/head.html` |
| the footer | `src/_includes/footer.html` (`footer_hide_generator: true` drops the "Built with" line) |
| highlighting, search | the same settings in `ombryt.toml` |
| no "Copy" button on code blocks | `code_copy: false` |

For the rest, [replace a block](#blocks) of the theme's templates.

### Colours and fonts

`src/theme/custom.css` is loaded after the theme's stylesheets. The theme's own values are in variables:

```css
:root { --accent: #15824a; --font: Georgia, serif; }
@media (prefers-color-scheme: dark) { :root { --accent: #4cc38a; } }
```

| Variable | |
| -------- | - |
| `--accent` | links and the current page |
| `--fg`, `--bg`, `--muted`, `--line`, `--code-bg` | text, background, secondary text, borders, code blocks |
| `--font`, `--mono` | the fonts of text and code |
| `--radius`, `--radius-small` | rounded corners |
| `--page-width`, `--content-width`, `--sidebar-width` | the whole page, the text, the navigation |

The colours have other values in dark mode, so set them for both. The [highlight themes](/guide/content/#syntax-highlighting),
Coldark-Cold and Coldark-Dark, are chosen to be readable (4.5 to 1) on the theme's `--code-bg`: if you change one,
check the other. The stylesheet becomes part of each page: addresses
in `url()` have to start with `/`, and include the path if the site is [under one](/guide/deploying/#a-site-under-a-path).

### Blocks

A template in `src/_includes/` can [replace one block](/guide/themes/#replace-a-block) and keep the rest of the theme's.

| In `base.html` | |
| -------------- | - |
| `html_attrs`, `body_attrs` | empty; attributes for `<html>` and `<body>`, starting with a space |
| `title` | the text in `<title>` |
| `styles` | the stylesheets |
| `head` | `head.html` |
| `header` | the whole header, with the two below and the search box |
| `brand` | the site's title in the header |
| `header_links` | `top_links` in the header |
| `before_footer` | empty; between the page and the footer |
| `footer` | what is in the footer |

| In `page.html` | |
| -------------- | - |
| `sidebar` | the navigation, `top_links` on narrow screens, and `nav_links` |
| `breadcrumbs` | the pages above |
| `heading` | the `<h1>`, unless `hide_title` is set |
| `before_content`, `after_content` | empty; around the page's text |
| `edit` | the "Edit this page" link |
| `updated` | "Last updated" and the date |
| `pager` | the links to the previous and the next page |
| `toc` | "On this page" |

Pages with the navigation begin with a "Skip to content" link, shown when it gets the keyboard focus. A layout of your
own on `base.html` gets it with `<main id="_main">`.

The names of blocks, variables and fields stay the same between versions; [Stability](/reference/stability/) says what
else does. The theme's own ids start with `_`, so they are never the same as a heading's.

## Publishing with GitHub Actions

<span id="only-installing-ombryt"></span>A [workflow that you call from your own](/guide/deploying/#github-pages) builds
the docs and publishes them to GitHub Pages. [Deploying](/guide/deploying/) has it, with an action that only installs
ombryt, and other hosts.

## Coming from Lumocs

[Lumocs](https://github.com/Hexagon/lumocs) projects move with few changes: `title`, `nav_order` and `parent` mean
the same, and `top_links` and `nav_links` in `_data.json` work as they are (icons are ignored). Replace
`_config.ts` and `deno.json` with an `ombryt.toml`, and the Deno steps in the workflow with the reusable one.
