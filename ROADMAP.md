# Roadmap

Known problems and planned work, most important first. From a review on 2026-11-28. Keep it short: when an item is
done, delete it here and put it under "Unreleased" in `CHANGELOG.md`. Prefer backward compatibility: a change that
alters output for working sites is opt-in, or a warning for a release before it becomes an error.

## 0.1.2: fixes, no change for working sites

- [ ] `search.pages()` scans and sorts every page on each call; the docs theme calls it for the whole nav on every
  page. 200 pages build in 0.4 s, 800 in 17 s. Cache results per (query, sort) in `Search::find`
  (`src/render.rs`).
- [ ] The query tokenizer (`src/query.rs`) treats `'` as a quote and drops quoting, so a docs page titled
  `What's new` loses its children in the nav, and quoted values with `=` or `!` turn into operators. Keep the
  quoting; a `'` inside `"…"` is a plain character. Taxonomy queries (`src/build.rs`) must quote safely.
- [ ] Taxonomy terms that slug the same (`C++` and `c`) overwrite each other's page without a word. Warn; fail with
  `--strict`.
- [ ] An empty `description` (which `ombryt new` writes) stops the meta description from falling back to `intro`
  or the site's (`src/output.rs`, `meta_tags`). Treat empty as missing; drop `description: ""` from `new`.
- [ ] Docs theme colours: the light-mode link colour `#b4700f` is 3.8:1 on the background (WCAG AA needs 4.5:1;
  `#9a5d0a` gives 5.1:1). Light-mode code blocks (`#fafafa`) cannot be told from the page.
- [ ] Docs: `build.theme` is missing from `reference/configuration.md`; `cli.md` lacks `init --theme` and says
  `themes` lists only highlight themes; `guide/search.md` links to `docs/src/js/search.js`, which does not exist;
  `guide/deploying.md` installs with an unchecked `curl` instead of `Hexagon/ombryt@v0`.
- [ ] Small: `serve` checks `..` only with `/` (Windows `\` untested); "1 files" in the report; `let _ = config;`
  in `build.rs`; the starter's front page has `og:title` "Home".

## 0.2.0: sites under a path, SEO basics

- [ ] Sites under a path (`https://user.github.io/repo`, the usual GitHub Pages case) break: the docs theme writes
  `/theme/docs.css`, `/search.json` and nav links without `| url`, and so do the starters. The link check
  (`internal()` in `src/output.rs`) passes those and rejects correct `/repo/…` links.
  - Use `| url` everywhere in themes and starters (same output for sites at a domain root); `search.js` reads the
    index path from a `data-` attribute, so `[search] index` is honoured.
  - Link check: accept links with the base path; warn on root links without it, an error under `--strict` a
    release later.
  - Opt-in `[site] rewrite_base = true`: prefix root links in HTML (markdown links too). The docs theme turns it on.
- [ ] Files and directories starting with `.` or `_` are never copied: `.well-known/`, `_redirects`, `_headers`,
  `.nojekyll`. Add opt-in `build.include`, and a hint when such files are skipped.
- [ ] Meta tags: add `<link rel="canonical">` when the page has none; `robots.txt` with a `Sitemap:` line unless
  `src/` has one; `robots: noindex` (and noindex for `sitemap: false` pages such as 404); `og:locale` as `en_US`.

## 0.3.0: structured data and AI

- [ ] Opt-in `[llms]`: `/llms.txt` and `/llms-full.txt` from page `source`; perhaps an `index.md` next to each page.
- [ ] Opt-in JSON-LD: `BlogPosting`/`Article` for dated pages, `WebSite`, `BreadcrumbList` in the docs theme.
- [ ] The docs site: use the above, a share image, a 404 page, breadcrumbs as links.

## Documentation, alongside

- [ ] A "Themes" guide: a theme directory's layout; what wins (project over theme, for templates, data and
  assets); how `theme.toml` merges (tables merge, lists such as `[[feeds]]` are replaced); theme data is
  `_data.yaml` only; the variables a theme can rely on; sharing a theme (submodule, copy); `ombryt themes` lists
  only built-in ones.
- [ ] A "From scratch" guide: a site without starter or theme, from an empty `ombryt.toml` and one `base.html`.
- [ ] An "SEO and AI" page, and sites under a path in "Deploying".

## Theme design, smaller

- [ ] Search: no "(press /)" on touch screens; `aria-live` on results; less noise in snippets (tables, tree
  characters, "…."); a skip link.
- [ ] The nav matches parents by title (same titles clash) and stops at three levels; both documented, so keep.
