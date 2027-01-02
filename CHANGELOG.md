# Changelog

What changed in each release, and what users have to do about it. The newest first. The details of every change
are in the git history.

Before a release is tagged, "Unreleased" becomes `## <version> (<date>)`: the release workflow refuses a tag without
its section, and puts the section in the release notes.

## Unreleased

- winget: `winget install Hexagon.Ombryt`.
- The documentation has a section for [layouts](https://ombryt.56k.guru/guide/layouts/), with a new page on
  [blogs](https://ombryt.56k.guru/guide/blogs/), and one for [themes](https://ombryt.56k.guru/themes/), with a page that
  shows each built-in theme. No page has changed its address.

## 0.9.0 (2026-12-27)

- [Stability](https://ombryt.56k.guru/reference/stability/) says what will stay the same from 1.0 on, and what can still
  change.
- The GitHub action and the reusable workflow install the version of the tag that is used: `@v0` is the newest 0.x, as the
  documentation says, and stays there when 1.0 is out. Before, they installed the latest release whatever the tag.
  For that, set `version: latest`. A workflow with `@v0.5.0` or a commit now gets that version, and not the latest.
- Docs theme: a heading called "Search", "Results", "Menu" or "CTA" had the same id as a part of the theme. "Results" lay
  over the page and "Search" looked like a search field, and links to them led to the wrong place. The theme's ids now start with
  `_`: `_search`, `_results`, `_menu` and `_cta`. CSS or a script of your own for `#search` or `#results` should say
  `#_search` or `#_results`, and a link to `/#cta` is now `/#_cta`. A site with a whole copy of `base.html` works as
  before.
- Headings that would get the same id, such as "One", "One" and "One 1", get different ones, as on GitHub: `one`, `one-1`
  and `one-1-1`. Before, the last two were both `one-1`.
- `build.ignore` warns when an entry leaves out more than the file or directory it names: `ignore = ["draft"]` also leaves
  out `drafting.md`. It still does; from 1.0 it will not.
- An unknown key in `author` under `[site]`, and a `content` under `[[feeds]]` that is not `full`, `intro` or `none`, is a
  warning. From 1.0 it is an error.
- `migrate.py` was tried on eleven large sites, among them those of Vitest, Hono, Swift and Let's Encrypt, and does better
  with sites like them. The new ombryt is not needed for it, only the new script:
  - VitePress: a `README.md` no longer takes the place of the front page. `srcExclude`, `rewrites` and
    `sitemap.hostname` are read, and so are the order and the short titles in the sidebar. Included files
    (`@include`, `<<<`) are put into the pages.
  - Jekyll: the permalink under `collections.posts`, `timezone`, `future: true`, patterns in `exclude`, and
    `redirect_from` without a first `/` are followed. `include_relative` works, and so does `<div markdown="1">`, for MkDocs too.
  - Hugo: sections with the date in their permalink are taken as posts, whatever they are called. Permalinks work with
    dates in quotes, `uglyURLs` is followed, and the files in `config/_default/` are all read.
  - A site with both documentation and posts becomes documentation when that is the larger part.
  - An address that Python can not read, such as `http://[name]/`, no longer stops the script.

## 0.8.0 (2026-12-26)

- Docs theme: a site with many pages builds faster. The navigation's order is worked out once and not for every page:
  905 pages (hatch's documentation eight times) take 1 s where they took 4.4, and 1 809 pages 2.4 s where they took 23.
  The pages are the same. Templates have it as `search.tree(query, parent, key, sort, depth)`, see
  [Functions and globals](https://ombryt.56k.guru/reference/filters/#functions-and-globals).
- In a plain folder of markdown, a link to a heading that has upper case, such as `#Getting-Started`, leads to the
  heading: the link is written with the heading's id, which is in lower case. Before, it was a warning and a link that
  did nothing. A fragment that names no heading is a warning as before.
- Docs theme: the search works with the keyboard alone. `Ctrl+K` and `⌘K` go to it, as `/` does; the up and down keys
  choose a result, which a screen reader names, and Enter opens it. With more than eight results there is a "Show more"
  button, and the count says how many there are. A site with a whole copy of `docs.css` needs the rules for
  `#results a[aria-selected="true"]` and `#results button`.
- Docs theme: "On this page" also lists the headings one level down (`###`), indented, and marks the section that is
  being read. `toc_levels = [2]` under `[markdown]` keeps the list to one level. A site with a whole copy of `docs.css`
  needs the rules for `.toc li li a` and `.toc a[aria-current]`; one with its own `toc` block keeps its own list.
- `ombryt serve` shows a build that failed in the browser: the error is laid over the open pages, and over one that
  is opened while the build is broken, until a build works again. Before, it was only in the terminal, and the browser
  kept showing the old page.
- Images in markdown can get their `width` and `height` from the files, so a page does not jump when they arrive, and
  all but a page's first are loaded when the reader is near (`loading="lazy"`). `image_sizes = true` under `[markdown]`
  turns it on, and the docs theme has it on: its stylesheet got `article img { max-width: 100%; }` and
  `article img[width] { height: auto; }`, so an image wider than the text is now scaled down to fit; a site with a
  whole copy of `docs.css` needs the two rules. PNG, JPEG, GIF, WebP and SVG with a size in pixels are read; the
  files are not changed, and an image that says its size keeps it. For a layout's own images there is the `image_size`
  filter. See [Images](https://ombryt.56k.guru/guide/content/#images).
- The front page for a product, `layout: product.html`, is in the docs theme, so `book`, `slate`, `terminal`, `contrast`,
  `compact` and other themes that extend `docs` have it too, in their own colours and fonts. So are `cta`, `lead`, panels
  and cards. `theme = "product"` works as before; its `--bg-alt`, `--card` and `--on-accent` now follow the theme's other
  colours unless the site sets them. A site on another theme that already has a `lead` or a `cta` with a `title` in its data gets them shown: rename
  the field if that is not wanted. See [Product sites](https://ombryt.56k.guru/guide/product-sites/).
- `migrate.py` makes the front page of a VitePress site (`layout: home`, with its `hero` and `features`) a
  [product page](https://ombryt.56k.guru/guide/product-sites/) with the same texts, buttons and links. Before, it was a
  plain page. Such a site needs ombryt 0.8.0 for the move.
- `contrast`: the links next to headings are underlined, so they do not differ from the heading in colour only.
- The documentation is in sections, with a menu that folds. "Feeds, SEO and highlighting" is divided between the pages on
  content, templates, search engines and search, and all that publishes a site is in
  [Deploying](https://ombryt.56k.guru/guide/deploying/). The old addresses still work.

## 0.7.0 (2026-12-26)

- A new built-in theme, [`product`](https://ombryt.56k.guru/guide/product-sites/), for the site of a product or project.
  It is the docs theme with a front page that is written as data: a hero with buttons, cards, screenshots, questions and
  a last call to action. `ombryt init my-site --theme product` makes one. Other themes and sites are as before.
- A layout can have a [markdown version](https://ombryt.56k.guru/guide/seo-and-ai/#markdown-for-ai-agents): `recipe.md`
  next to `recipe.html` in `_includes/` writes what the layout shows from the front matter, for `llms-full.txt`, the
  page's `.md` and the search index. The product theme has one. Nothing changes for a site without such a file.
- `cargo install ombryt --locked` no longer warns that serde 1.0.229 is yanked: `Cargo.lock` has 1.0.230.
- The reusable docs workflow uses the current versions of GitHub's actions, so its runs no longer warn about Node.js 20.
  Sites need no change. In a workflow of your own, `actions/upload-pages-artifact` leaves out files whose names start
  with a dot from v4 on: with v5, set `include-hidden-files: true` if the site has a `.well-known`, as the example in
  [Deploying](https://ombryt.56k.guru/guide/deploying/) now does.

## 0.6.0 (2026-12-26)

- `ombryt build` gives [recommendations](https://ombryt.56k.guru/guide/seo-and-ai/#recommendations): pages without a
  title or description of their own, articles without an author, and images without `alt`. They are not warnings, and
  `--strict` does not fail on them, so a site that builds today still does. In GitHub Actions they are also notices on
  the run. `--silent` leaves them out, as does `silent: true` for the reusable workflow.
- The README, the front page of the documentation, `ombryt --help` and the descriptions of the packages say that ombryt
  is for documentation, blogs and other websites, where 0.5.0 named only the `docs/` folder. Nothing changes in what
  ombryt does.
- [`migrate.py`](https://ombryt.56k.guru/guide/migrating/) follows what ombryt has had since 0.4.0, and needs that version.
  Tabs with a code block each (MkDocs, Docusaurus, VitePress) become the docs theme's tabs. The redirects of the MkDocs
  `redirects` plugin and Docusaurus' client redirects become `aliases`, and Docusaurus' `last_update` becomes `updated`.
  It no longer writes styles for alerts in `src/_includes/head.html`, which the docs theme has itself. With several
  `docusaurus.config.*` files it reads the main one, where it could take another, and the blog's
  `routeBasePath` is no longer taken for that of the docs.
- "Getting started" has tabs for the ways to install ombryt, and for beginning with a docs folder, new documentation or a
  blog.

## 0.5.0 (2026-12-25)

- `uvx ombryt` and `npx ombryt` run ombryt without installing it first. The binaries of each release are on
  [PyPI](https://pypi.org/project/ombryt/) and [npm](https://www.npmjs.com/package/ombryt), so `pip install ombryt` and
  `npm install --save-dev ombryt` work too. [Deploying](https://ombryt.56k.guru/guide/deploying/) has the build commands
  for Netlify, Cloudflare Pages, Vercel and Read the Docs.
- The README, the front page of the documentation and the crate's description say first what ombryt is for: turning
  the `docs/` folder a repository already has into a website. Nothing changes in what ombryt does.
- `build.git_dates`: markdown pages without `updated` get it from git, as the time of the last commit that changed the
  file. It is on in the docs theme, which ends each page with "Last updated" and the date, in a block called `updated`.
  The dates are also in the sitemap, JSON-LD, feeds and the markdown versions of the pages. A page that has `updated`
  in its front matter keeps it, and now shows it in the docs theme. `git_dates = false` under `[build]` turns it off.
  A site on the docs theme that is built by a workflow of its own needs `fetch-depth: 0` for `actions/checkout`: a
  shallow clone gives a warning, and no dates. The reusable workflow has it. A site with a whole copy of `page.html`
  or `docs.css` needs the `updated` block or the rules for `.updated`.
- JSON-LD: a page with `updated` but no `date` is a `WebPage` with `dateModified`.
- Docs theme: code has other colours, Coldark-Cold in light mode and Coldark-Dark in dark mode, where OneHalfLight and
  OneHalfDark were too faint to read well (down to 2.2 to 1; all are now at least 4.5 to 1). The code background in dark
  mode is darker, `--code-bg: #1c1e22`. To keep the old ones, set `theme = "OneHalfDark"` and
  `light_theme = "OneHalfLight"` under `[highlight]` in `ombryt.toml`, and `--code-bg: #282c34` for dark mode in
  `src/theme/custom.css`. A site that sets its own `--code-bg` should look at its code blocks.
- Docs theme: works better with a keyboard. Tab goes to the Menu button on narrow screens, which only a pointer could
  open, and to code blocks and tables that scroll sideways.
- Docs theme: the navigation is a `<nav class="menu">` around `.side`, which was an `aside` and is now a `div`. CSS of
  your own for `aside.side` should say `.side`.
- Five new built-in themes for documentation: `book`, `slate`, `terminal`, `contrast` and `compact`. They are the docs
  theme with another stylesheet and highlighting, so `theme = "book"` is all that changes in a site. See them in the
  [gallery](https://ombryt.56k.guru/themes/). `ombryt init --theme` takes them too.
- Docs theme: a theme that extends it can put its styles in `assets/theme/theme.css`, without a template. It is loaded
  before the site's `theme/custom.css`. A site with a whole copy of the theme's `base.html` does not load it, and needs
  its `<link>` to use one of the new themes.
- `serde_json` 1.0.157, which fixes RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659.

## 0.4.1 (2026-12-24)

- Docs theme: the page scrolls when the finger or the pointer is over the menu, on phones and beside the text. In
  0.4.0 it stood still there.

## 0.4.0 (2026-12-24)

- `aliases: [/old/address/, /older.html]` in a page's front matter keeps its old addresses working: each gets a small
  page that sends the reader on, with a canonical link and `noindex`, on any host. They are not in the sitemap, the
  search index or `llms.txt`. An alias that is taken is a warning, and an error with `--strict`. `migrate.py` keeps
  Hugo's `aliases` and Jekyll's `redirect_from`.
- A plain folder of markdown in a clone from GitHub or GitLab needs no `build.repo_url`: links to files outside of the
  folder, such as `../SECURITY.md`, lead to the file in the repository, at the address of the `origin` remote and the
  branch that is checked out. Before, they were broken links until the setting was made. A `repo_url` that is set wins.
- A build of a plain folder that has the configuration file of MkDocs, Docusaurus, VitePress, Jekyll, Hugo or Sphinx,
  in it or in the folder above, ends with a note: what that generator adds to markdown is shown as text, and where the
  guide for moving the site is.
- The link check names the file and the line of a problem, `docs/guide/use.md:12: broken link missing.md`, where it
  named the page's address. The problems are sorted by file. In GitHub Actions they are annotations too, so a pull
  request shows them at their lines.
- A folder whose markdown is all in subfolders is built as it is: `ombryt serve handbook` works without a markdown file
  at the top of `handbook`, whatever the folder is called. Before, only a folder called `docs` was searched that deep.
  The root of a repository is still not taken for a folder of documentation, and the error says what to do.
- `ombryt build` warns when `site.url` is not set. The docs theme and the starter no longer write a canonical link of
  their own, which was to `http://localhost:8000` then; ombryt adds the link when the site has an address. A site with a
  copy of the starter's `base.html` can remove its `<link rel="canonical">` line.
- `ombryt serve` keeps highlighted code between builds, so a save no longer highlights every block of the site again.
  A folder with many examples (fastify's docs, 41 pages) rebuilds in about 100 ms instead of 760.
- Docs theme: tabs for code blocks. `<div class="tabs" data-labels="npm,pnpm,yarn">` around the blocks shows one at a
  time, with a button for each label; on GitHub the blocks are one after another. A choice applies to every group with
  that label and is remembered. See [Tabs for code](https://ombryt.56k.guru/guide/docs-sites/#tabs-for-code). A site
  with its own script for such tabs keeps it; one with a whole copy of `docs.css` needs the rules for `.tab-bar` and
  `.tabs`, and one with a whole copy of `base.html` the line for `theme/tabs.js`.
- Docs theme: code blocks have a "Copy" button. From a block that starts with `$ `, the commands are copied without the
  `$ ` and without their output. `code_copy: false` in `src/_data.yaml` turns it off. A site with a whole copy of
  `base.html` gets it with `<script src="/theme/code.js" defer></script>`, and one with a copy of `docs.css` needs the
  rules for `.copy`.
- Docs theme: with more than 30 pages in the navigation, its sections are folded. A page with pages below it has an
  arrow that opens and closes them, without script, and is open on the way to the current page. Below the first level
  the pages of a folded section are left out of the page, and the section's link leads to them: a folder of 905 pages
  makes 86 MB where it made 145. `nav_fold: true` or `false` in `src/_data.yaml` decides for the site, and
  `nav_open: true` in a page keeps its section open. Smaller sites are as before. A site with a whole copy of
  `docs.css` needs the rules for `.fold`, `.more` and `summary` in `.side`; one with its own `sidebar` block keeps its
  own navigation.
- Pages have `edit_url`, where their file can be edited, when `build.repo_url` is an address on GitHub or GitLab (set,
  or worked out for a plain folder). The docs theme ends each page with an "Edit this page" link to it, in a block
  called `edit`; `edit_link: false` in `src/_data.yaml` or in a page leaves it out. This shows on a site that has set
  `build.repo_url`. A site with a whole copy of `page.html` gets the link with
  `<a href="{{ edit_url }}">Edit this page</a>`.
- Docs theme: a navigation or an "On this page" list that is taller than the window scrolls by itself, and opens at the
  current page. Before, the links below the edge of the window could only be reached at the end of the page. A site
  with a whole copy of `docs.css` needs the rule for `.side, .toc` with `max-height`.
- Docs theme, for screen readers and keyboards: a page without `page.html`, such as a front page of its own, is in a
  `<main>`; the header's links and the previous and next links are `nav` elements with labels; and "On this page" is
  the label of its `nav` and no longer a heading out of order. Code in a link has a lighter background, so that the
  link colour can be read on it (4.6 to 1, was 4.0). A site with a whole copy of `base.html` gets the first with
  `<main>` around `{{ content }}`.
- Docs theme: a "Skip to content" link, first on pages with the navigation, for those who use the keyboard. A site with
  a whole copy of `docs.css` needs the rules for `.skip` too. A layout of your own gets the link with
  `<main id="_main">`.
- Docs theme: screen readers are told how many results a search has. The text of a result is cut between words, has no
  "…" where nothing is left out, and is the page's description when the words are only in its title, headings or
  description. Searching for words such as "mark" or "amp" no longer breaks the results.
- With a `light_theme`, the colours of the dark highlight theme no longer show in light mode for tokens that the light
  theme has no rule for (TOML table names were pale yellow on a light background). Docs theme: what a grammar calls
  invalid, such as a `<PLACEHOLDER>`, has no alarm colour.
- Templates have the path of the highlight stylesheet as `site.highlight_css`, empty when there is none. The docs theme
  and the starter link to it only then: with `[highlight] enabled = false`, or another `css`, every page had a broken
  link to `/css/highlight.css`.
- The search index has a "·" between table cells, and leaves out the lines of directory trees and diagrams.
## 0.3.1 (2026-12-23)

- With `[llms]`, pages point to `/llms.txt` with `<link rel="describedby">`, and its section with the feeds is called
  "Feeds" and no longer "Optional", as in version 2.1 of the [llms.txt](https://llmstxt.org/changes.html) format.
- `seo_title` is also the title in link previews (`og:title`, `twitter:title`), unless `metas` has another. In 0.3.0 it
  is only `<title>`, and link previews need `metas: { title: =seo_title }`, which still works.
- Homebrew: `brew tap hexagon/ombryt https://github.com/Hexagon/ombryt`, then `brew install hexagon/ombryt/ombryt`.
- The Windows binary no longer needs the Visual C++ redistributable.

## 0.3.0 (2026-12-23)

- A site can change a part of its theme and keep the rest: a `base.html` or `page.html` of its own that starts with
  `{% extends "theme/base.html" %}` replaces [blocks](https://ombryt.56k.guru/guide/docs-sites/#blocks). A block that
  the theme does not have is a warning, and an error with `--strict`. Whole copies of templates work as before.
- Themes from git repositories: `theme = "github:you/theme@v1.0.0"`, at a tag or a full commit. They are fetched once,
  with `git`, into `.ombryt/`. See [Themes](https://ombryt.56k.guru/guide/themes/).
- A theme in a directory or a repository can build on a built-in one with `extends = "docs"` in its `theme.toml`, which
  can also have a `description`.
- Docs theme: `> [!NOTE]` and GitHub's other alerts have colours and labels. This shows on sites that have such alerts
  and no style of their own for them; a site's own style still wins.
- Docs theme: `src/theme/custom.css` is loaded after the theme's stylesheets, and there are CSS variables for fonts,
  widths and corners. `seo_title` in a page's front matter is its whole `<title>`.
- An inlined stylesheet that is empty leaves no `<style>` behind. Templates are only read from the project's and the
  theme's directories, and nothing is written outside of the output directory.

## 0.2.2 (2026-12-23)

- Docs theme: the breadcrumb links to the pages above, and has all of them.

## 0.2.1 (2026-12-23)

- Docs theme: on narrow screens the header is the title and the search on one row, and `top_links` are in the menu
  (those that are not already in the navigation). Pages without the menu keep them in the header. So does a project
  with its own `page.html`, until it has the theme's `top-links` list.
- Docs theme: no "(press /)" in the search box on touch screens.

## 0.2.0 (2026-12-23)

- `build.repo_url` (`https://github.com/you/project/blob/main`) makes links out of the source directory, such as
  `../CONTRIBUTING.md`, lead to the file in the repository. Without it they are broken links, as before.
- `build.include` copies files whose names start with `.` or `_`, such as `.well-known` and `_redirects`. A build that
  skips `.well-known`, `_redirects`, `_headers` or `.nojekyll` says so; list them there or in `build.ignore`.
- Docs theme: the search reads the index that `[search] index` names, and there is no search box without one.
  Templates have it as `site.search_index`.

## 0.1.5 (2026-12-23)

- With `[llms]`, a page's markdown is also at the address the [llms.txt](https://llmstxt.org) format gives:
  `/guide/setup/index.md`, next to `/guide/setup.md`.
- Markdown pages start with the address of the page they are made from, and its dates.
- JSON-LD for pages with a date also has `publisher` (`site.author`) and `keywords` (the tags, except a feed's
  `exclude_tags`).
- `llms.txt` links to `llms-full.txt` and to the site's feeds.
- Links in HTML inside markdown get absolute addresses in the markdown pages, as links in markdown do.

## 0.1.4 (2026-12-23)

- For AI agents, `[llms] enabled = true` writes a markdown version of every markdown page (`/guide/setup.md` for
  `/guide/setup/`), `/llms.txt` and `/llms-full.txt`. On in the docs theme and in new sites. Files of your own at the
  same paths win. See [Search engines and AI](https://ombryt.56k.guru/guide/seo-and-ai/).
- `[metas] json_ld = true` adds JSON-LD (`WebSite`, `BlogPosting`, `BreadcrumbList`) to pages that have none. On in the
  docs theme and in new sites.
- Pages without a canonical link get one, and a site at the root of a domain without a `robots.txt` gets one that allows
  everything and names the sitemap. Neither is made when `site.url` is not set.
- `robots: noindex` in front matter makes the meta tag, and leaves the page out of the sitemap. `/404.html` has it.
- `og:locale` is written as Open Graph has it: `en_US` for `en` and `en-US`.
- `title` and `description` under `taxonomy:` give each term's page its own, such as `title: "Posts about {term}"`.
- `[metas] humans = true` writes a small `/humans.txt`.

## 0.1.3 (2026-12-23)

- `ombryt serve docs` works on a plain folder of markdown, without `ombryt.toml`, `src/` or front matter: README files
  are index pages, titles come from headings, the navigation follows the directories, and headings have GitHub's ids.
  `build.infer = true` does the same in other projects. `build` and `serve` take the directory as an argument.
- Sites under a path (`https://user.github.io/repo`) work: links from the root that lead to a page or file of the site
  get the path, in the docs theme, starters, templates and markdown alike. The link check accepts links with the path.
  The reusable docs workflow uses the address GitHub Pages has when neither `ombryt.toml` nor its `url` input sets one.
- Symbolic links to missing files or to directories are skipped with a warning. Before, they stopped the build.
- Docs theme: long words and inline code wrap, so pages do not get wider than a phone.
- Fixed: some JavaScript code blocks (an indented comment of several lines after `return x`) made the build hang.
- Relative links to source files work: `[x](guide/usage.md#intro)` and `![](pic.png)` in markdown, and `href`, `src`
  and `srcset` in HTML inside it, become the URL the file gets on the site. The same markdown then works on GitHub.
  Before, links to `.md` files were always broken, and links to files worked only from index pages. If a relative
  link fits both a file next to the source and one next to the page's URL, it now means the first.
- Docs: [migration guides](https://ombryt.56k.guru/guide/migrating/) for MkDocs, Docusaurus, VitePress, Jekyll and
  Hugo, with a script that moves a site, and a [comparison](https://ombryt.56k.guru/guide/alternatives/) with other
  generators.
- The GitHub Action works on Windows runners without `unzip`, which GitHub's `windows-latest` no longer has.

## 0.1.2 (2026-11-28)

Fixes; working sites build the same, except where noted.

- `search.pages()` and the other `search` methods keep their results per query and sort during a build. The docs
  theme makes the same nav queries on every page: 800 pages now build in 3 s instead of 21 s.
- Queries keep their quoting: inside `"…"` a `'` is a plain character, and so are `=`, `!` and spaces, in tag
  and field values alike. `\"` and `\\` escape inside quotes. A docs page titled `What's new` keeps its children in
  the nav. Taxonomy pages quote their term safely, so terms with quotes find their pages.
- Taxonomy terms that make the same URL (`C++` and `c`) are a warning, and an error with `--strict`; the first
  keeps the page. Before, one overwrote the other silently.
- An empty `description` (or `intro`) counts as missing, so meta tags, feeds and the search index fall back to
  `intro` or the site's description. `ombryt new` no longer writes `description: ""`.
- Docs theme: the light-mode link colour is `#9a5d0a` (5.1:1 on the background, was 3.8:1), and code blocks have
  their own background and a border in light mode.
- `serve` refuses `\` and drive letters in paths as well as `..`.
- The build report says "1 file" and "1 warning".
- The blog starter's front page has no `title: Home`, so its `<title>` and `og:title` are the site's title.
- Docs: `build.theme`, `init --theme`, what `themes` lists, query quoting, taxonomy clashes; the search guide
  links to the theme's `search.js`; "Deploying" installs with `Hexagon/ombryt@v0`.

## 0.1.1 (2026-11-27)

- A page field named `site` or `search` (such as `search: false`) no longer hides the template global of that name;
  it is still on `page`. Before, `search: false` broke the docs theme.
- Docs theme: the search results close when a result is picked, and stay closed when you come back with the
  browser's back button.

## 0.1.0 (2026-11-27)

The first release.

- `ombryt build`, `serve` (with live reload), `init`, `new` and `themes`.
- Markdown with pulldown-cmark: tables, footnotes, task lists, alerts, heading ids and attributes, a table of
  contents, and reading time.
- MiniJinja templates, layouts with their own front matter, the `search` object (`pages`, `page`, `next`,
  `previous`, `values`, `tags`) and filters for markdown, dates and URLs.
- The data cascade (`_data.yaml`, `_data.json`, `_data.toml`), clean URLs from file names, dates from file names,
  drafts, and taxonomy pages.
- Syntax highlighting at build time with bat's grammars and themes, and a generated stylesheet with a light and a
  dark theme.
- RSS, Atom and JSON Feed; a sitemap; Open Graph and Twitter meta tags; inlined CSS and JS.
- A JSON search index for client-side search.
- A link check of every internal link and fragment, as warnings or (`--strict`) errors.
- Themes, and a built-in `docs` theme with nested navigation, search, light and dark modes, and a layout for
  phones.
- A GitHub Action (`Hexagon/ombryt@v0`) to install ombryt, and a reusable workflow to publish docs to GitHub Pages.
