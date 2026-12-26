---
title: From scratch
description: Build a small site with ombryt without a starter or a theme, from an empty ombryt.toml and one template.
parent: Getting started
nav_order: 1
---

`ombryt init` gives you a starter, and a [theme](/guide/themes/) gives you a finished design. This guide uses neither.
It begins with an empty `ombryt.toml` and ends with a small site with a menu, a stylesheet, posts and a feed, where you
have written every line of HTML. You need [ombryt installed](/guide/getting-started/#install) and some HTML and CSS.

## An empty project

Make a directory with an empty `ombryt.toml` and a `src/` directory:

```sh
mkdir my-site
cd my-site
mkdir src
touch ombryt.toml
```

An empty file is enough, since [every setting has a default](/reference/configuration/). `src/` has to be there: a
folder of markdown without it is taken for
[existing documentation](/guide/docs-sites/#a-folder-you-already-have), and gets the docs theme.

Write the first page, `src/index.md`:

```markdown
---
title: Home
---

# Hello

This is my **first page**.
```

Start the dev server, and leave it running:

```sh
ombryt serve
```

The page is at `http://127.0.0.1:8000/`. It is only the markdown as HTML, with no `<html>` or `<head>` around it, because
nothing has told ombryt what a page looks like.

## The layout

Templates live in `src/_includes/`. Make that directory, and in it `base.html`:

```jinja
<!doctype html>
<html lang="{{ site.language }}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{{ title }}</title>
</head>
<body>
  <main>{{ content }}</main>
</body>
</html>
```

`title` comes from the page's front matter, and `content` is the page's HTML. A page uses the template when its `layout`
says so. Set that once for all pages, in `src/_data.yaml`:

```yaml
layout: base.html
```

The page is now a complete HTML document. ombryt has also added [meta tags](/guide/seo-and-ai/#meta-tags) to its `<head>`.

## A stylesheet

A file that is not a page, a template or data is copied to the site as it is. Save this as `src/css/style.css`:

```css
body {
  max-width: 40rem;
  margin: 0 auto;
  padding: 1rem;
  font: 1.1rem/1.6 system-ui, sans-serif;
}
nav a { margin-right: 1rem; }
nav a[aria-current] { font-weight: bold; }
pre { padding: 1rem; overflow-x: auto; }
```

Link it in `base.html`, on the line after `<title>`:

```html
  <link rel="stylesheet" href="/css/style.css">
```

## More pages and a menu

Each markdown file is a page. This one, `src/about.md`, gets the URL `/about/`:

```markdown
---
title: About
---

# About

Go back to the [front page](index.md).
```

The link is a path to the file, as on GitHub, and
[ombryt turns it into the URL](/guide/content/#links-between-files).

For the menu, add a list to `src/_data.yaml`. A name that ombryt does not know, such as `menu`, is data for your
templates:

```yaml
layout: base.html
menu:
  - title: Home
    url: /
  - title: About
    url: /about/
```

Then loop over it in `base.html`, on the line after `<body>`:

```jinja
  <nav>
    {% for item in menu %}
      <a href="{{ item.url }}"{% if item.url == url %} aria-current="page"{% endif %}>{{ item.title }}</a>
    {% endfor %}
  </nav>
```

`url` is the URL of the page being built, so the stylesheet can make the current link bold.

## Posts

Posts are pages with a date and something in common to find them by. Save this as `src/posts/2026-01-15_first-post.md`:

````markdown
---
title: My first post
description: What a post looks like.
---

A post can have code:

```js
console.log("Hello");
```
````

The date in the file name becomes the post's `date`, and is not a part of the URL, `/posts/first-post/`.

Everything in `src/posts/` should have the tag `post` and a layout of its own. That goes in `src/posts/_data.yaml`:

```yaml
layout: post.html
tags: [post]
```

The layout is `src/_includes/post.html`. It has a `layout` too, so it only needs what is special about a post, and
`base.html` goes around it:

```jinja
---
layout: base.html
---
<article>
  <h1>{{ title }}</h1>
  <p><time datetime="{{ date | date }}">{{ date | date("HUMAN_DATE") }}</time></p>
  {{ content }}
</article>
```

The code in the post is already marked up for [syntax highlighting](/guide/content/#syntax-highlighting), and ombryt
writes the colours to `/css/highlight.css`. Link that file in `base.html` too:

```html
  <link rel="stylesheet" href="/css/highlight.css">
```

## A list of posts

Markdown pages are not templates, so a page that lists others is a `.jinja` file. Delete `src/index.md`, and write
`src/index.jinja` in its place:

```jinja
---
title: Home
---
<h1>Hello</h1>
<ul>
  {% for post in search.pages("post", "date=desc") %}
    <li><a href="{{ post.url }}">{{ post.title }}</a>, {{ post.date | date("HUMAN_DATE") }}</li>
  {% endfor %}
</ul>
```

`search.pages` finds the pages with the tag `post`, newest first. The layout and the menu still come from
`src/_data.yaml`. The link in `src/about.md` names the file you deleted, so change it to `index.jinja`.

`ombryt new "My second post"` makes another post, with today's date, and it shows up in the list.

## Settings

`ombryt.toml` is still empty. Before the site is published it needs its address, for the feed, the
sitemap and the [canonical links](/guide/seo-and-ai/#canonical-links). Give it a title and a feed as well:

```toml
[site]
url = "https://example.com"
title = "My site"

[[feeds]]
query = "post"
rss = "/feed.rss"
```

Use the title in `base.html`, in place of the `<title>` line:

```jinja
  <title>{% if url != "/" %}{{ title }} · {% endif %}{{ site.title }}</title>
```

And let feed readers find the feed, with a line below it:

```jinja
  <link rel="alternate" type="application/rss+xml" title="{{ site.title }}" href="/feed.rss">
```

## Build it

Stop the server and build the site:

```sh
ombryt build --strict
```

`--strict` stops on broken links. Apart from posts you have added, this is all there is in the project:

```text
my-site/
├── ombryt.toml
├── _site/                   the finished site; do not commit it
└── src/
    ├── _data.yaml
    ├── _includes/
    │   ├── base.html
    │   └── post.html
    ├── about.md
    ├── css/style.css
    ├── index.jinja
    └── posts/
        ├── _data.yaml
        └── 2026-01-15_first-post.md
```

[Deploying](/guide/deploying/) puts `_site/` on the web. From here, [Templates and layouts](/guide/templates/) has tag
pages and links between posts, and [Content and data](/guide/content/) has the rest about pages, URLs and data.
