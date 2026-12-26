---
title: Examples
description: The documentation of fastify, undici, pino and containerd, built by ombryt from their folders of markdown, and sites that use ombryt.
nav_order: 3
---

## Folders that were there already

These projects keep their documentation as markdown on GitHub, and it was not written for ombryt. Each is built with
one command in a clone of the repository, without configuration and without changes to the markdown.

| Built site | Version and folder | Command | Pages | Time | Licence |
| ---------- | ------------------ | ------- | ----- | ---- | ------- |
| [fastify](//ombryt.56k.guru/examples/fastify/) | [v5.12.10](https://github.com/fastify/fastify/tree/v5.12.10/docs) | `ombryt build docs` | 42 | 0.7 s | MIT |
| [undici](//ombryt.56k.guru/examples/undici/) | [v8.14.1](https://github.com/nodejs/undici/tree/v8.14.1/docs/docs) | `ombryt build docs/docs` | 48 | 0.4 s | MIT |
| [pino](//ombryt.56k.guru/examples/pino/) | [v10.4.0](https://github.com/pinojs/pino/tree/v10.4.0/docs) | `ombryt build docs` | 15 | 0.4 s | MIT |
| [containerd](//ombryt.56k.guru/examples/containerd/) | [v2.4.4](https://github.com/containerd/containerd/tree/v2.4.4/docs) | `ombryt build docs` | 69 | 0.2 s | Apache-2.0 |

The time is that of the whole build, with highlighting, the search index and the link check, on a machine with four
cores. For fastify and pino most of it is highlighting: without, they build in less than 0.1 s.

What to look for:

- The navigation comes from the directories, and the titles from the headings.
- Links between the files work, and those to files outside of the folder lead to GitHub.
- The link check finds links that are broken in the markdown too: 14 in fastify, 17 in undici, 3 in pino and 6 in
  containerd.
- What another generator adds is shown as text. undici's pages have types in braces, such as `{EventEmitter}`, that its
  own site makes links of.

The projects have nothing to do with ombryt, and these are not their sites. Each page says so, links to the project's
own documentation as the canonical address, and asks search engines not to index it, which
also leaves out `llms.txt` and the markdown versions of the pages.
[A script](https://github.com/Hexagon/ombryt/blob/main/scripts/examples.sh) adds that, and builds the examples again
each time this site is published.

Try it on [a folder you already have](/guide/docs-sites/#a-folder-you-already-have).

## Sites that use ombryt

| Site | What it is | Source |
| ---- | ---------- | ------ |
| [ombryt.56k.guru](/) | this site, on the docs theme | [Hexagon/ombryt](https://github.com/Hexagon/ombryt/tree/main/docs) |
| [croner.56k.guru](https://croner.56k.guru) | documentation for Croner in five languages, on the docs theme | [Hexagon/croner-site](https://github.com/Hexagon/croner-site) |
| [kvick.56k.guru](https://kvick.56k.guru) | the site of an Android app, on the docs theme | [Hexagon/kvick-site](https://github.com/Hexagon/kvick-site) |
| [hexagon.56k.guru](https://hexagon.56k.guru) | a blog with templates of its own | [Hexagon/blog](https://github.com/Hexagon/blog) |
