---
title: Themes
description: Change a part of a theme, make your own in the site's repository, or use and publish one on GitHub.
nav_order: 10
---

A theme gives a site its templates, stylesheets and default settings. It is one line in `ombryt.toml`, wherever the
theme is. One of these:

```toml
[build]
theme = "docs"                       # built in
theme = "my-theme"                   # a directory in the project
theme = "github:you/theme@v1.0.0"    # a repository on GitHub
```

A site without a theme has its own [templates](/guide/templates/).

## The built-in themes

[See them all in the gallery](/themes/), or list them with `ombryt themes`:

| Theme | |
| ----- | - |
| `docs` | [the documentation theme](/guide/docs-sites/), which the others build on |
| `book` | like a printed manual: a serif and a narrow column |
| `slate` | the navigation in a panel along the edge, cool greys and blue |
| `terminal` | one monospaced font, green, square corners |
| `contrast` | black and white, large text and thick lines |
| `compact` | small text and tight spacing, for large references |

They differ in their stylesheet and highlighting only. Everything in
[Documentation sites](/guide/docs-sites/) is the same for all of them, such as the navigation, the fields, the
variables and the blocks, so a site can change theme without changing its pages.

### Let the reader choose

```toml
[build]
theme = "docs"
theme_picker = ["book", "slate", "contrast"]
```

This adds a menu with these themes to the header, after the site's own. The browser remembers the choice (in its
`localStorage`, as `theme`). `?theme=book` at the end of an address shows the page in that theme without changing the
choice, and `<button data-pick-theme="book">` in a page chooses one. Where scripts are off, there is no menu and the
site has its own theme.

The site's `theme/custom.css` is loaded after the reader's choice, so what it sets is the same in all of the themes.
Only built-in themes can be in the menu, and the site's own has to be one of them.

## Change a part of a theme

The project comes first. A file of yours replaces the theme's file of the same name, and everything else still comes
from the theme. From the smallest change to the largest:

| To change | Do this |
| --------- | ------- |
| settings, links, texts | set them in `ombryt.toml` and `src/_data.yaml`, which go over the theme's |
| colours, fonts, sizes | add [a stylesheet](/guide/docs-sites/#colours-and-fonts) |
| a part of a page | [replace a block](#replace-a-block) |
| a whole template or asset | add a file with the same name: `src/_includes/page.html` for a template, `src/favicon.svg` for an asset |

Prefer the first three. A copy of a whole template does not get the changes that come with new versions of the theme.

### Replace a block

A template can extend the one it replaces. In a template's name, `theme/` means the theme's own version. This
`src/_includes/base.html` puts a logo in the header of the docs theme, and leaves the rest alone:

```jinja
{% extends "theme/base.html" %}
{% block brand %}
  <a class="brand" href="/"><img src="/logo.svg" alt="My Project"></a>
{% endblock %}
```

`{{ super() }}` is what the block had, for adding to it:

```jinja
{% extends "theme/page.html" %}
{% block after_content %}
  {{ super() }}
  <p>Questions? <a href="/contact/">Ask us</a>.</p>
{% endblock %}
```

The docs theme's blocks are [listed here](/guide/docs-sites/#blocks). A block that the theme does not have is a
warning, and an error with `--strict`, so a misspelled name does not go unnoticed. The template keeps the theme's
`layout`, unless it has front matter with another.

## A theme in the site's repository

`theme = "my-theme"` is a directory next to `ombryt.toml`. This is useful when several sites in a repository share a
look, or to try out a theme before it gets a repository of its own.

```text
my-theme/
├── theme.toml      what the theme is, and default settings
├── _data.yaml      default data for every page, such as layout: page.html
├── _includes/      templates
└── assets/         files copied to the site: assets/theme/my.css becomes /theme/my.css
```

Every file is optional. `theme.toml` has two settings of its own, and otherwise those of
[`ombryt.toml`](/reference/configuration/):

```toml
description = "The docs theme in our colours"
extends = "docs"

[highlight]
theme = "Nord"
```

With `extends`, the theme builds on a built-in one and only needs the files that differ. For another look, that is one
stylesheet: `my-theme/assets/theme/theme.css` is loaded after the docs theme's own and before the site's `custom.css`.
A theme that extends another than `docs` replaces that one's `theme.css`.

Its templates replace blocks in the same way as a site's: `my-theme/_includes/base.html` can be

```jinja
{% extends "theme/base.html" %}
{% block before_footer %}<p>Made by our team.</p>{% endblock %}
```

Without `extends`, the theme has to have all of its templates. The settings, data, templates and files of the site
go over those of the theme, which go over those of the theme it extends. Tables in the settings and mappings in the
data are merged; lists are replaced.

`ombryt serve` rebuilds when a file in the directory changes.

## A theme from a repository

```toml
[build]
theme = "github:you/theme@v1.0.0"
```

Other hosts work with the whole address: `theme = "https://codeberg.org/you/theme.git@v1.0.0"`.

The version is required, and is a tag or a full commit hash, never a branch: the site does not change until you change
the version. A tag can be moved by the theme's owner; a commit can not. The first build prints the commit it got.

A theme runs no code when the site is built, but it writes the site's HTML and JavaScript. Use themes you trust, and
read what changed before you move to a new version.

ombryt fetches the theme with `git` the first time and keeps it in `.ombryt/`, which git ignores. After that, builds
work offline. To fetch it again, delete the directory. A private repository works if `git` can read it without asking
for a password.

## Publish a theme

Put the files of [a theme directory](#a-theme-in-the-sites-repository) at the root of a repository, with a
`theme.toml`, and tag it:

```sh
git tag v1.0.0
git push origin v1.0.0
```

- `theme.toml` can not have `[site]` or `[build]`: those belong to the site.
- Symbolic links do not work.
- A site to try the theme on can be in the same repository, such as `demo/` with `theme = ".."`.
- Sites depend on the names of your blocks, CSS variables and fields. Say so in the release when one changes.
