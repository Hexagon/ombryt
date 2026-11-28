# Roadmap

Known problems and planned work, most important first. From a review on 2026-11-28. Keep it short: when an item is
done, delete it here and put it under "Unreleased" in `CHANGELOG.md`. Prefer backward compatibility: a change that
alters output for working sites is opt-in, or a warning for a release before it becomes an error.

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
