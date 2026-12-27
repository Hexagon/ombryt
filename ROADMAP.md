# Roadmap

Known problems and planned work, most important first. From a review on 2026-11-28. Keep it short: when an item is
done, delete it here and put it under "Unreleased" in `CHANGELOG.md`. Prefer backward compatibility: a change that
alters output for working sites is opt-in, or a warning for a release before it becomes an error.

The aim: the simplest way to publish the `docs/` folder a repository already has. The same markdown works on GitHub,
on the site and for AI agents, from one small binary and without rewriting files. It stays small and simple, with few
dependencies; every item is weighed against that.

What a review on 2026-12-24 found is in the [issues](https://github.com/Hexagon/ombryt/issues/58), with a priority on
each (`P0` to `P3`). This file has the rest.

## Next

- [ ] winget: the first submission (see "Releases" in `CONTRIBUTING.md`), then `winget install Hexagon.Ombryt` in the
  README and "Getting started".
- [ ] Homebrew: move the formula to homebrew-core, for `brew install ombryt`, when the project has 225 stars (what they
  ask of a project that its owner submits).

## For 1.0

[Stability](docs/src/reference/stability.md) is what 1.0 promises. It comes when 0.9 has been used for a month on other
people's sites, after the launch, and nothing on that page had to change. In 1.0 itself:

- [ ] `build.ignore` compares whole names of files and directories. 0.9 warns where that makes a difference.
- [ ] An unknown key in `site.author`, and an unknown `content` under `[[feeds]]`, are errors. 0.9 warns.
- [ ] `Hexagon/ombryt@v0` becomes `@v1` in the documentation, the starters and the reusable workflow.

## Not planned

To stay small: a plugin system, image conversion, multilingual sites, and `ombryt deploy` (the "Deploying" guide can
show a short script that swaps the site atomically and can roll back).

## Theme design, smaller

- [ ] The nav matches parents by title (same titles clash) and stops at three levels; both documented, so keep.
