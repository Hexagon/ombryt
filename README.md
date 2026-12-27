# ombryt

ombryt is a static site generator for documentation, blogs and other websites. It turns markdown into a complete site,
and is one small binary with nothing else to install.

```sh
ombryt serve docs                 # a folder of markdown you already have, as a site
ombryt init my-docs --theme docs  # new documentation
ombryt init my-site               # a new blog or website, with templates of your own
```

- **Plain markdown.** Links between files, headings and alerts work as they do on GitHub.
- **Ready for search engines and AI agents.** A sitemap, JSON-LD and link previews, and every page also as markdown, with
  an `llms.txt` that lists them.
- **Links are checked on every build**, `#fragments` too. `--strict` makes a broken one an error.

[Install it](#install), or read the **documentation: [ombryt.56k.guru](https://ombryt.56k.guru)** (built by ombryt, from
[docs/](docs/)).

## Documentation

The docs theme brings navigation, search, and light and dark modes. A `docs/` folder that a repository already has needs
no configuration and no front matter:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Hexagon/ombryt/main/docs/src/docs-folder-dark.png">
  <img alt="A docs folder on GitHub with a README and three other entries, next to the website that ombryt makes of it: the same page, with a menu and search." src="https://raw.githubusercontent.com/Hexagon/ombryt/main/docs/src/docs-folder-light.png">
</picture>

A reusable GitHub workflow [publishes the site](https://ombryt.56k.guru/guide/deploying/#github-pages).
[Examples](https://ombryt.56k.guru/examples/): the documentation of fastify, undici, pino and containerd, built as it is.

## Blogs and other sites

`ombryt init my-site` makes a small blog to begin from: posts, tags and templates that are yours to change. ombryt
has feeds, tag pages, drafts and dates from file names, and a site without posts works the same way.
[Getting started](https://ombryt.56k.guru/guide/getting-started/) goes through it.

## What it does

- **Markdown** (CommonMark with tables, footnotes, task lists, alerts), heading ids and a table of contents.
- **Templates** with [MiniJinja](https://github.com/mitsuhiko/minijinja): layouts that wrap layouts, includes,
  macros, and `search.pages()` to list other pages.
- **A data cascade**: `_data.yaml` per directory, merged with front matter.
- **Clean URLs** from file names, with dates taken from `2026-11-27_title.md`.
- **Syntax highlighting** at build time, 200+ languages, light and dark themes, as CSS classes.
- **For AI agents**: [a markdown version of every page, `llms.txt` and `llms-full.txt`](https://ombryt.56k.guru/guide/seo-and-ai/).
- **For search engines**: a sitemap, canonical links, `robots.txt`, JSON-LD, Open Graph and Twitter tags.
- **Feeds**: RSS, Atom and JSON Feed.
- **A JSON search index** for client-side search.
- **Taxonomy pages** (one page per tag), **drafts**, **inlined CSS and JS**.
- **A link check** of every internal link and `#fragment`, on every build.
- **A dev server** that rebuilds and reloads the browser in milliseconds.
- **A docs theme** with navigation, search, and light and dark modes: what a plain folder of markdown gets.
- **[Themes](https://ombryt.56k.guru/themes/)**: six looks are built in, each with a [front page for a product](https://ombryt.56k.guru/guide/product-sites/), and others can be in the site's repository or on
  GitHub. A site can change one block and keep the rest.

A 150-page blog builds in about 0.6 seconds.

The name is Swedish: *ombrytning* is the step in printing where text is laid out into pages.

## Install

With Python or Node there is nothing to install first:

```sh
uvx ombryt serve docs    # or: pipx install ombryt, pip install ombryt
npx ombryt serve docs    # or: npm install --save-dev ombryt
```

With Homebrew, on macOS and Linux:

```sh
brew tap hexagon/ombryt https://github.com/Hexagon/ombryt
brew install hexagon/ombryt/ombryt
```

With winget, on Windows:

```sh
winget install Hexagon.Ombryt
```

With a Rust toolchain:

```sh
cargo install ombryt --locked
```

Or download an archive from the [releases](https://github.com/Hexagon/ombryt/releases) (Linux, macOS, Windows).

Release archives are signed with Sigstore and have build provenance attestations;
[Releases](https://ombryt.56k.guru/reference/releases/) explains how to check them.

## Coming from another generator

[A script](https://ombryt.56k.guru/guide/migrating/) moves a site from MkDocs, Docusaurus, VitePress, Jekyll or Hugo.
[Alternatives](https://ombryt.56k.guru/guide/alternatives/) says when another generator is the better choice.

## GitHub Actions

The `Hexagon/ombryt` action ([Setup ombryt](https://github.com/marketplace/actions/setup-ombryt) on the GitHub
Marketplace) installs a release and puts `ombryt` on the `PATH`:

```yaml
steps:
  - uses: actions/checkout@v7
  - uses: Hexagon/ombryt@v0
  - run: ombryt build --strict
```

It downloads the archive for the runner from the GitHub release, checks it against the release's `SHA256SUMS`, and
checks its build provenance with `gh attestation verify`.

| Input | Default | What it does |
| ----- | ------- | ------------ |
| `version` | the version of the tag you use | the version to install, such as `0.9.0`, or `latest` |
| `verify-attestation` | `true` | check the build provenance; needs `gh` on the runner |
| `token` | `github.token` | the token `gh` uses for the provenance check |

| Output | What it is |
| ------ | ---------- |
| `version` | the installed version |

It runs on Linux (x64, ARM64), macOS (ARM64, x64) and Windows (x64) runners. GitHub's hosted runners have all it
needs; a self-hosted runner needs `bash`, `curl`, `tar`, `sha256sum` or `shasum`, and `gh`
unless `verify-attestation` is `false`.

`@v0` follows the newest 0.x release. Before 1.0, a minor release can change behaviour; pin a version
(`version: 0.9.0`) for builds that must not change. [Stability](https://ombryt.56k.guru/reference/stability/) says what
will stay the same from 1.0 on.

For documentation sites there is also a reusable workflow that builds and publishes to GitHub Pages; see
[Deploying](https://ombryt.56k.guru/guide/deploying/#github-pages).

## Building from source

```sh
cargo build --release
./target/release/ombryt -C docs serve   # the documentation, with live reload
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks and how releases are made.

## License

MIT or Apache-2.0, at your option.
