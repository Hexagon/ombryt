# Contributing

## Where things are

- `src/`: the generator. `build.rs` runs a build from start to end; `content.rs` reads the source tree,
  `markdown.rs` and `highlight.rs` make HTML, `links.rs` resolves relative links between source files,
  `infer.rs` does without front matter for plain folders of markdown, `render.rs` has the templates and `search`,
  `output.rs` post-processes pages and writes feeds, the sitemap, the search index and the link check. `serve.rs` is
  the dev server.
- `themes/`: built-in themes. Each directory is one, and is embedded in the binary by `build.rs`; there is no list to
  add it to. It has the files that [any theme](docs/src/guide/themes.md) has, and may also have `starter/`, which
  `ombryt init --theme <name>` copies, and `workflow.yml`, which it prints. `theme.rs` reads themes and `fetch.rs` gets
  those in git repositories.
- `starter/`: what `ombryt init` writes without a theme, also embedded.
- `docs/`: the documentation, on the docs theme, published to https://ombryt.56k.guru by `pages.yml`.
- `docs/src/migrate.py`: moves sites from other generators. It is on the documentation site, not in the binary.
- `tests/`: builds of whole sites through the binary. `tests/migrate/` has small sites for `migrate.py`.

## Checks

Run these before a change is done; CI runs them on every pull request:

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- -C docs build --strict
```

## Rules

- Anything a user can see (a setting, a template variable, a filter, a command) is documented in `docs/` in the
  same change, and listed under "Unreleased" in `CHANGELOG.md`.
- The names of a built-in theme's blocks, CSS variables, fields and files are an interface: sites and other themes use
  them. Add, but do not rename or remove without a note on what to do in `CHANGELOG.md`.
- Output must not depend on the machine: sort what comes from the file system, and keep dates in UTC.
- New dependencies need a reason; the binary should stay small and build without C toolchains.
- Write plainly: short sentences, no marketing.

## Releases

1. Rename "Unreleased" in `CHANGELOG.md` to `## <version> (<date>)` and set `version` in `Cargo.toml`.
2. Commit, tag `v<version>` and push the tag. Or make the release on GitHub, which makes the tag, with an empty text:
   `https://github.com/Hexagon/ombryt/releases/new?tag=v<version>&target=main&title=v<version>&prerelease=1`. It is a
   pre-release until the workflow has added the files, and then becomes the latest.

`.github/workflows/release.yml` checks both, builds the archives for Linux, macOS and Windows, signs them
(Sigstore, keyless) with build provenance, makes the GitHub release with the changelog section, publishes the crate
to crates.io and moves the `v<major>` tag.

The first crates.io publish needs a `CARGO_REGISTRY_TOKEN` secret (in the `crates-io` environment). After it, set
up trusted publishing for this repository and `release.yml` on crates.io, and delete the secret.
