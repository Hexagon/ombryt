# Roadmap

Known problems and planned work, most important first. From a review on 2026-11-28. Keep it short: when an item is
done, delete it here and put it under "Unreleased" in `CHANGELOG.md`. Prefer backward compatibility: a change that
alters output for working sites is opt-in, or a warning for a release before it becomes an error.

The aim: the simplest way to publish the `docs/` folder a repository already has. The same markdown works on GitHub,
on the site and for AI agents, from one small binary and without rewriting files. It stays small and simple, with few
dependencies; every item is weighed against that.

## Next

- [ ] Packages for Homebrew and winget.

## Not planned

To stay small: a plugin system, image conversion, multilingual sites, and `ombryt deploy` (the "Deploying" guide can
show a short script that swaps the site atomically and can roll back).

## Documentation, alongside

- [ ] A "From scratch" guide: a site without starter or theme, from an empty `ombryt.toml` and one `base.html`.

## Theme design, smaller

- [ ] Search: `aria-live` on results; less noise in snippets (tables, tree characters, "…."); a skip
  link.
- [ ] The nav matches parents by title (same titles clash) and stops at three levels; both documented, so keep.
