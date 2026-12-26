---
title: Installation
description: An example page for the theme gallery.
nav_exclude: true
preview: true
sitemap: false
robots: noindex
search: false
llms: false
edit_link: false
---

Install the package, make a configuration file and start the server. This is an example page, for looking at
[themes](/themes/).

## Install

```sh
npm install example   # or: pnpm add example
```

> [!NOTE]
> Version 2 needs Node.js 20 or later.

## Configure

Put the settings in `example.json`. All of them are optional.

| Setting | Default | |
| ------- | ------- | - |
| `port` | `8080` | where the server listens |
| `cache` | `true` | keep results between requests |

```js
import { serve } from "example";

// Answer every request with a greeting.
const server = await serve({ port: 8080 }, (request) => {
  const name = request.query.get("name") ?? "world";
  return `Hello, ${name}!`;
});
```

### Behind a proxy

1. Set `trustProxy`.
2. Forward the `Host` header.

> [!WARNING]
> Only do this when the proxy is your own.

## Next steps

- Read about [the configuration](/reference/configuration/).
- See the [guide](/guide/).
