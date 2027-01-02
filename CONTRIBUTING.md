# Contributing

## Where things are

- `src/`: the generator. `build.rs` runs a build from start to end; `content.rs` reads the source tree,
  `markdown.rs` and `highlight.rs` make HTML, `links.rs` resolves relative links between source files,
  `infer.rs` does without front matter for plain folders of markdown, `render.rs` has the templates and `search`,
  `output.rs` post-processes pages and writes feeds, the sitemap, the search index and the link check. `serve.rs` is
  the dev server.
- `themes/`: built-in themes. Each directory is one, and is embedded in the binary by `build.rs`; there is no list to
  add it to. It has the files that [any theme](docs/src/guide/themes.md) has, and may also have `starter/`, which
  `ombryt init --theme <name>` copies (over that of the theme it extends), and `workflow.yml`, which it prints. `theme.rs` reads themes and `fetch.rs` gets
  those in git repositories.
- `starter/`: what `ombryt init` writes without a theme, also embedded.
- `docs/`: the documentation, on the docs theme, published to https://ombryt.56k.guru by `pages.yml`. Its theme menu
  is this site's own, not a feature of ombryt: `docs/themes.sh` makes its stylesheets, and a new built-in theme goes in
  the lists in `docs/src/_includes/theme-picker.html`, `docs/src/_includes/base.html`, and a page in `docs/src/themes/`.
  `product` is in none of them: it is the docs theme with a starter of its own. A theme is a look; a new kind of page is a
  layout in `themes/docs/_includes/`, so that every theme has it, with its CSS made from the variables that they all set.
  `docs/examples/projects` lists the projects whose documentation is built for
  [the examples](https://ombryt.56k.guru/examples/), by `scripts/examples.sh`. For a newer version of one, change its
  line there and its row in `docs/src/examples.md`; the script fails when they differ. Links to the built examples
  start with `//`, as the link check of `docs/` does not have them.
- `docs/src/migrate.py`: moves sites from other generators. It is on the documentation site, not in the binary.
- `tests/`: builds of whole sites through the binary. `tests/migrate/` has small sites for `migrate.py`,
  `tests/corpus/` a list of other projects' documentation to build as it is, and `tests/axe/` an accessibility check.

## Checks

Run these before a change is done; CI runs them on every pull request:

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- -C docs build --strict
```

CI also moves the sites in `tests/migrate/` (`tests/migrate/run.sh`), and builds the documentation folders of seven
other projects without configuration (`tests/corpus/run.sh`, which fetches them). A change that is meant to move the
pages or warnings of one of them updates the numbers in `tests/corpus/projects`.

After a change to the docs or product theme, and before a release, run `tests/axe/run.sh`. It checks every page of the
documentation, and the product theme's starter in every theme, with [axe](https://github.com/dequelabs/axe-core), light and dark, wide and narrow, and needs Node.js and
Playwright. CI does not run it.

## Rules

- Anything a user can see (a setting, a template variable, a filter, a command) is documented in `docs/` in the
  same change, and listed under "Unreleased" in `CHANGELOG.md`.
- The names of a built-in theme's blocks, CSS variables, fields and files are an interface: sites and other themes use
  them. Add, but do not rename or remove without a note on what to do in `CHANGELOG.md`.
- [Stability](docs/src/reference/stability.md) says what does not change from 1.0 on. A new feature that changes the output
  of working sites is off by default. A new check is a recommendation, not something that `--strict` fails on. A new
  field in the docs theme has a prefix (`nav_`, `hide_`), and an id in a theme starts with `_`.
- Output must not depend on the machine: sort what comes from the file system, and keep dates in UTC.
- New dependencies need a reason; the binary should stay small and build without C toolchains.
- Write plainly: short sentences, no marketing.

## Releases

1. Run `tests/axe/run.sh`.
2. Check that `docs/src/migrate.py` and the [migration guides](docs/src/guide/migrating.md) are up to date. Go through
   "Unreleased" in `CHANGELOG.md`: does ombryt now have something that the script leaves out, lists under "Left for you"
   or works around, or that the guides call missing? Does the script need a newer ombryt than it asks for? Change the
   script, its sites in `tests/migrate/` and the guides together, and run `tests/migrate/run.sh`.
3. Rename "Unreleased" in `CHANGELOG.md` to `## <version> (<date>)` and set `version` in `Cargo.toml`.
4. Commit, tag `v<version>` and push the tag. Or make the release on GitHub, which makes the tag, with an empty text:
   `https://github.com/Hexagon/ombryt/releases/new?tag=v<version>&target=main&title=v<version>&prerelease=1`. It is a
   pre-release until the workflow has added the files, and then becomes the latest.

For a new major version, change `Hexagon/ombryt@v0` to the new one in the README, `docs/src`, `themes/` and
`.github/workflows/docs.yml` in the same commit as the version. The release workflow refuses the tag otherwise.

`.github/workflows/release.yml` checks both, builds the archives for Linux, macOS and Windows, signs them
(Sigstore, keyless) with build provenance, makes the GitHub release with the changelog section, publishes the crate
to crates.io and moves the `v<major>` tag.

Last, `packages.yml` updates the packages. `scripts/packages.sh` writes them, and a pull request that changes it tests
them:

- Homebrew: `Formula/ombryt.rb`, committed to main. This repository is its own tap.
- winget: a pull request in [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs), if the repository has a
  `WINGET_TOKEN` secret: a classic token with the `public_repo` scope (winget's tool takes no other kind). The owner of
  the token signs Microsoft's contributor agreement on the first one. 0.3.0 and earlier need the Visual C++
  redistributable, so begin with a later version. While an earlier pull request is open there, a release does not
  open another: when it is merged, run the
  [packages workflow](https://github.com/Hexagon/ombryt/actions/workflows/packages.yml) to submit the latest version.
  If it says that the fork could not be synced, press "Sync fork" on the token owner's fork of winget-pkgs and run it
  again: a token without the `workflow` scope cannot bring over changes to Microsoft's workflows.

`publish.yml` puts the binaries of the release archives on PyPI and npm. `scripts/registries.py` makes the packages, and
a pull request that changes it tests them on Linux, macOS and Windows. The workflow can also be
[run by hand](https://github.com/Hexagon/ombryt/actions/workflows/publish.yml); versions that are already published are
skipped.

- PyPI: `ombryt`, a wheel per platform, with trusted publishing.
- npm: `ombryt`, a launcher, and `@ombryt/<platform>` with the binaries, with trusted publishing. A new package cannot
  have that before its first version: with an `NPM_TOKEN` secret, the workflow stages the packages instead, and the owner
  approves them under "Staged Packages" on npmjs.com. After that, add this repository and `publish.yml` as the trusted
  publisher of each package, with `npm publish` allowed, and delete the secret. npm drops a trusted publisher that is not
  used within two days, so do it just before a release.

The first crates.io publish needs a `CARGO_REGISTRY_TOKEN` secret (in the `crates-io` environment). After it, set
up trusted publishing for this repository and `release.yml` on crates.io, and delete the secret.
