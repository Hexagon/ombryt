#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["pyyaml"]
# ///
"""Copies a site from another generator into a new ombryt project.

    python3 migrate.py <old-site> <new-site>

Knows MkDocs, Docusaurus, VitePress, Jekyll and Hugo, and takes any other directory of markdown as documentation.
The old site is only read, and nothing in it is run. The new directory must be empty or missing.
Needs Python 3.11, PyYAML (`pip install pyyaml`) and `ombryt` 0.4.0 or later (0.8.0 for the front page of VitePress) on the PATH.
Guide: https://ombryt.56k.guru/guide/migrating/
"""

import argparse
import datetime
import html
import json
import os
import re
import shutil
import subprocess
import sys
import textwrap
import tomllib
import unicodedata
from collections import defaultdict
from pathlib import Path
from posixpath import dirname, join, normpath
from urllib.parse import unquote, urljoin, urlsplit
from zoneinfo import ZoneInfo

try:
    import yaml
except ImportError:
    sys.exit("PyYAML is missing: pip install pyyaml")

MARKDOWN = (".md", ".mdx", ".markdown")
INDEX = ("index", "readme", "_index")
SKIP_DIRS = {"node_modules", "vendor", "__pycache__"}
ALERTS = {
    "NOTE": "note info abstract summary tldr example quote cite seealso secondary default primary new",
    "TIP": "tip hint success check done question help faq",
    "IMPORTANT": "important highlight",
    "WARNING": "warning attention caution",
    "CAUTION": "danger error failure fail missing bug",
}
ALERT = {word: kind for kind, words in ALERTS.items() for word in words.split()}
# For the blog starter: the docs theme has its own.
ALERT_CSS = """\
[class^=markdown-alert-] { --c: #3b82c4; margin: 1.2rem 0; padding: 0.1rem 1rem; border-left: 4px solid var(--c); }
[class^=markdown-alert-]::before { display: block; margin-top: 0.6rem; font-weight: 700; color: var(--c); content: "Note"; }
.markdown-alert-tip { --c: #2e9e5b; } .markdown-alert-tip::before { content: "Tip"; }
.markdown-alert-important { --c: #8b6fd6; } .markdown-alert-important::before { content: "Important"; }
.markdown-alert-warning { --c: #c08a1e; } .markdown-alert-warning::before { content: "Warning"; }
.markdown-alert-caution { --c: #d1504b; } .markdown-alert-caution::before { content: "Caution"; }
"""
LISTING = """\
---
title: {title}
---
<h1>{{{{ title }}}}</h1>
<ul>
{{% for post in search.pages("post", "date=desc"){only} %}}
  <li><time>{{{{ post.date | date }}}}</time> <a href="{{{{ post.url }}}}">{{{{ post.title }}}}</a></li>
{{% endfor %}}
</ul>
"""

todo = defaultdict(list)


def note(what, where):
    if where not in todo[what]:
        todo[what].append(where)


class Loader(yaml.SafeLoader):
    """YAML where unknown tags (mkdocs.yml has `!!python/name:…`) are ignored."""


Loader.add_multi_constructor("", lambda loader, suffix, node: None)


class Page:
    def __init__(self, src, front, body):
        self.src, self.front, self.body = src, front, body
        self.out = self.url = self.title = self.label = self.parent = self.order = None
        self.post = self.excluded = False
        self.aliases = []


# Reading


def read(path):
    return path.read_text(encoding="utf-8-sig", errors="replace").replace("\r\n", "\n")


def split_front(text, where):
    for fence, load in (("---", lambda t: yaml.load(t, Loader)), ("+++", tomllib.loads)):
        m = re.match(rf"{re.escape(fence)}[ \t]*\n(.*?)^{re.escape(fence)}[ \t]*(?:\n|\Z)", text, re.S | re.M)
        if m:
            try:
                data = load(m[1])
            except (yaml.YAMLError, tomllib.TOMLDecodeError):
                note("Front matter that could not be read", where)
                return {}, text[m.end() :]
            return (data if isinstance(data, dict) else {}), text[m.end() :]
    return {}, text


def load_config(*paths):
    for path in paths:
        if path.is_file():
            text = read(path)
            return (tomllib.loads(text) if path.suffix == ".toml" else yaml.load(text, Loader)) or {}
    return {}


def walk(root, skip=()):
    """Files under root as sorted `/` paths, without hidden and dependency directories."""
    for base, dirs, files in os.walk(root):
        rel = Path(base).relative_to(root).as_posix()
        dirs[:] = sorted(d for d in dirs if d[0] != "." and d not in SKIP_DIRS and normpath(join(rel, d)) not in skip)
        for f in sorted(files):
            if f[0] != ".":
                yield normpath(join(rel, f))


def glob_match(path, patterns):
    """Whether a pattern such as `**/drafts/*.md` takes in the path, or a directory above it."""
    wild = {"**/": "(?:.*/)?", "**": ".*", "*": "[^/]*", "?": "[^/]"}
    for pattern in patterns:
        parts = re.split(r"(\*\*/|\*\*|\*|\?)", pattern.strip("/").removeprefix("./"))
        if re.fullmatch("".join(wild.get(p, re.escape(p)) for p in parts) + "(?:/.*)?", path):
            return True
    return False


def as_list(value):
    if isinstance(value, str):
        return [v for v in re.split(r"[,\s]+", value) if v]
    return [str(v) for v in value if v is not None] if isinstance(value, list) else []


def slugify(text):
    """The same as ombryt's."""
    text = re.sub(r"['’]", "", text.lower())
    return re.sub(r"[\W_]+", "-", text).strip("-")


def stem_of(path):
    return path.rsplit("/", 1)[-1].rsplit(".", 1)[0]


def parents(path):
    """The directories that a file is in, but not the top one."""
    parts = path.split("/")[:-1]
    return ["/".join(parts[: n + 1]) for n in range(len(parts))]


def ombryt_url(out):
    """The URL ombryt gives a file by itself."""
    parts = [slugify(p) for p in out.split("/")[:-1]]
    stem = slugify(re.sub(r"^\d{4}-\d\d-\d\d[-_](?=.)", "", stem_of(out)))
    parts += [] if stem == "index" else [stem]
    return "/" + "".join(p + "/" for p in parts)


def clean_url(url):
    url = re.sub(r"/{2,}", "/", "/" + url)
    url = re.sub(r"/index(\.html)?$", "/", url)
    return url if url.endswith("/") or re.search(r"\.\w+$", url) else url + "/"


def plain(text):
    text = re.sub(r"\s*\{[^}]*\}\s*$|\s+#+\s*$|<[^>]+>|!\[[^\]]*\]\([^)]*\)", "", text)
    text = re.sub(r"\[([^\]]*)\](\([^)]*\)|\[[^\]]*\])", r"\1", text)
    return re.sub(r"(\*\*|__|`|(?<!\w)[*_]|[*_](?!\w)|\\(?=\W))", "", text).strip()


# Markdown, block level: everything here knows about fenced code


FENCE = re.compile(r"^((?:\s|>)*)(`{3,}|~{3,})(.*)$")


def fenced(lines):
    """(line, is code) for every line; the fences themselves are code, and the opening one is "open"."""
    fence = None
    for line in lines:
        m = FENCE.match(line)
        if fence:
            yield line, True
            if m and m[2].startswith(fence) and not m[3].strip():
                fence = None
        elif m and not (m[2][0] == "`" and "`" in m[3]):
            fence = m[2]
            yield line, "open"
        else:
            yield line, False


def alert(kind, title, body, indent=""):
    kind = kind.lower()
    head = [f"**{title}**", ""] if title and title.lower() != kind else []
    lines = head + "\n".join(body).strip("\n").split("\n")
    return ["", f"{indent}> [!{ALERT.get(kind, 'NOTE')}]", *(f"{indent}> {li}".rstrip() for li in lines), ""]


def details(title, body, indent="", is_open=False):
    head = f"{indent}<details{' open' if is_open else ''}><summary>{title}</summary>"
    return ["", head, "", *(f"{indent}{li}".rstrip() for li in body), "", f"{indent}</details>", ""]


def tabs(items, indent=""):
    """The docs theme's tabs when each of the (label, lines) is one code block, or else the labels in bold."""
    items = [(label, "\n".join(body).strip("\n").split("\n")) for label, body in items]
    labels = [plain(label) for label, _ in items]
    out = []
    named = len(set(labels)) == len(items) > 1 and all(labels) and "," not in "".join(labels)
    if named and all(is_code_block(body) for _, body in items):
        out = ["", f'<div class="tabs" data-labels="{html.escape(",".join(labels))}">', ""]
        for _, body in items:
            out += [*body, ""]
        return [f"{indent}{li}".rstrip() for li in [*out, "</div>", ""]]
    for label, body in items:
        out += ["", *([f"**{label}**", ""] if label else []), *body, ""]
    return [f"{indent}{li}".rstrip() for li in out]


def is_code_block(lines):
    flags = [code for _, code in fenced(lines)]
    return flags[0] == "open" and len(flags) > 1 and all(code is True for code in flags[1:])


def mkdocs_blocks(lines):
    """`!!! note`, `??? note` and `=== "Tab"`: the content is what is indented below."""
    out, i, flags, group = [], 0, [code for _, code in fenced(lines)], None
    while i < len(lines):
        m = None if flags[i] else re.match(r"^(\s*)(!!!|\?\?\?\+?|===[!+]?)\s+(.*)$", lines[i])
        if not m or (m[2][0] == "=" and '"' not in m[3]):
            out.append(lines[i])
            i += 1
            continue
        indent, body, i = m[1], [], i + 1
        while i < len(lines) and (not lines[i].strip() or lines[i].startswith(indent + "    ")):
            body.append(lines[i][len(indent) + 4 :])
            i += 1
        body = mkdocs_blocks(body)
        title = re.search(r'"(.*)"', m[3])
        if m[2][0] == "=":
            group = group or []
            group.append((title[1] if title else "", body))
            follows = None if i == len(lines) or flags[i] else re.match(r'^(\s*)===\+?\s+.*"', lines[i])
            if not follows or follows[1] != indent:
                out += tabs(group, indent)
                group = None
            continue
        kind = (re.match(r"[\w-]+", m[3]) or [""])[0]
        title = title[1] if title else ""
        if m[2][0] == "!":
            out += alert(kind, title, body, indent)
        else:
            out += details(title or kind.capitalize(), body, indent, m[2].endswith("+"))
    return out


def colon_blocks(lines):
    """`:::note Title` … `:::`, as Docusaurus and VitePress write it."""
    out, i, flags = [], 0, [code for _, code in fenced(lines)]
    while i < len(lines):
        m = None if flags[i] else re.match(r"^(\s*)(:{3,})\s*([A-Za-z][\w-]*)\s*(.*)$", lines[i])
        if not m:
            out.append(lines[i])
            i += 1
            continue
        indent, body, depth, i = m[1], [], 1, i + 1
        while i < len(lines):
            c = None if flags[i] else re.match(r"^\s*(:{3,})\s*(\w?)", lines[i])
            if c and len(c[1]) == len(m[2]):
                depth += 1 if c[2] else -1
            i += 1
            if not depth:
                break
            body.append(lines[i - 1].removeprefix(indent))
        body, kind = colon_blocks(body), m[3].lower()
        title = re.sub(r"\s*\{[^}]*\}\s*$", "", m[4])
        title = re.sub(r"^\[(.*)\]$", r"\1", title)
        if kind == "code-group":
            out += code_group(body, indent)
        elif kind in ("raw", "v-pre", "tabs"):
            out += body
        elif kind == "details":
            out += details(title or "Details", body, indent)
        else:
            out += alert(kind, title, body, indent)
    return out


def code_group(lines, indent):
    """VitePress: code blocks, each below the label that `code_headers` made of its `[label]`."""
    items, label = [], ""
    for line, code in fenced(lines):
        if code == "open":
            items.append((label, [line]))
            label = ""
        elif code:
            items[-1][1].append(line)
        elif m := re.match(r"^\s*\*\*(.+)\*\*$", line):
            label = m[1]
        elif line.strip():
            return [f"{indent}{li}".rstrip() for li in lines]
    return tabs(items, indent)


def mdx_tabs(lines):
    """Docusaurus' `<Tabs>` and `<TabItem>`, when each tag is on a line of its own (<Tabs> can take several)."""
    out, i, flags = [], 0, [code for _, code in fenced(lines)]

    def tag(at, pattern):
        return None if at >= len(lines) or flags[at] else re.match(rf"^\s*{pattern}\s*$", lines[at])

    def group(at):
        """The tabs that begin on this line, and the line after them; None when they are written another way."""
        head, items = "", []
        while at < len(lines) and not flags[at] and not tag(at, r"<TabItem\b.*"):
            head += lines[at] + "\n"
            at += 1
        names = {}
        for entry in re.findall(r"\{[^{}]*\}", head):
            names[js_value(entry, "value")] = js_value(entry, "label")
        while m := tag(at, r"<TabItem\b([^>]*)>"):
            body, depth, at = [], 1, at + 1
            while at < len(lines):
                depth += bool(tag(at, r"<TabItem\b.*")) - bool(tag(at, r"</TabItem>"))
                at += 1
                if not depth:
                    break
                body.append(lines[at - 1])
            if depth:
                return None
            value = attribute(m[1], "value")
            body = mdx_tabs(textwrap.dedent("\n".join(body)).split("\n"))
            items.append((attribute(m[1], "label") or names.get(value) or value, body))
            while at < len(lines) and not lines[at].strip():
                at += 1
        return (items, at + 1) if items and tag(at, "</Tabs>") else None

    while i < len(lines):
        found = group(i) if tag(i, r"<Tabs\b.*") else None
        if found:
            out += tabs(found[0], re.match(r"\s*", lines[i])[0])
            i = found[1]
        else:
            out.append(lines[i])
            i += 1
    return out


def html_blocks(lines):
    """`<div markdown="1">`: here, markdown in HTML has blank lines around it instead."""
    out, inside = [], []
    for line, code in fenced(lines):
        m = None if code else re.match(r"""^(\s*<(?!p\b)(\w+)\b[^>]*?)\s+markdown(?:=["']?\w+["']?)?(\s[^>]*)?>\s*$""", line)
        if m:
            inside.append(m[2])
            out += [f"{m[1]}{m[3] or ''}>", ""]
        elif inside and not code and re.match(rf"^\s*</{inside[-1]}>\s*$", line):
            inside.pop()
            out += ["", line, ""]
        else:
            out.append(line)
    return out


def attribute(text, name):
    m = re.search(rf"""\b{name}=\{{?(["'`])(.*?)\1""", text)
    return m[2] if m else ""


def jekyll_blocks(lines):
    """kramdown attribute lines: `{: .note }` callouts and `{:toc}`; the others are dropped."""
    out, i, flags = [], 0, [code for _, code in fenced(lines)]
    while i < len(lines):
        m = None if flags[i] else re.match(r"^\s*\{:\s*([^}]*)\}\s*$", lines[i])
        i += 1
        if not m:
            out.append(lines[i - 1])
            continue
        if m[1].strip() == "toc":
            while out and re.match(r"^\s*([-*+]|\d+\.)\s", out[-1]):
                out.pop()
            continue
        custom_id = re.search(r"#([\w-]+)", m[1])
        if custom_id and out and out[-1].startswith("#"):
            out[-1] += f" {{#{custom_id[1]}}}"
        elif custom_id and out and out[-1].strip() and not flags[i - 2] and not out[-1].endswith("|"):
            out[-1] += f' <a id="{custom_id[1]}"></a>'  # of a paragraph or a list item
        name = re.search(r"\.([\w-]+)", m[1])
        kind = name[1].removesuffix("-title") if name else ""
        if kind in ALERT and i < len(lines) and lines[i].strip() and not lines[i].startswith("#"):
            body = []
            while i < len(lines) and lines[i].strip():
                body.append(re.sub(r"^\s*> ?", "", lines[i]))
                i += 1
            title = body.pop(0) if name[1].endswith("-title") else ""
            out += alert(kind, title, body)
    return out


def code_headers(lines, where):
    """Fence lines: `{ .python title="x" }` and `js [label]` become a language, and a label above the block."""
    out = []
    for line, code in fenced(lines):
        if code == "open":
            m = FENCE.match(line)
            info = m[3].strip()
            label = re.search(r'title="([^"]*)"|title=(\S+)|\[([^\]]+)\]\s*$', info)
            lang = re.match(r"\{?\s*\.?([\w+#-]*)", info)[1]
            if lang == "mermaid":
                note("Mermaid diagrams: add mermaid.js in src/_includes/head.html", where)
            if out and out[-1].rstrip().endswith(">") and "<" in out[-1]:
                out.append("")  # or the code would be part of the HTML block
            if label:
                out += [f"{m[1]}**{label[1] or label[2] or label[3]}**".rstrip(), m[1].rstrip()]
            line = f"{m[1]}{m[2]}{lang}"
        out.append(line)
    return out


# Markdown, inline: code is put aside first


def outside_code(text, change):
    kept = []

    def keep(s):
        kept.append(s)
        return f"\0{len(kept) - 1}\0"

    out, block = [], []
    for line, code in [*fenced(text.split("\n")), ("", False)]:
        if block and code is not True:
            out.append(keep("\n".join(block)))
            block = []
        (block if code else out).append(line)
    text = re.sub(r"(?<!`)(`+)(?!`)(.+?)(?<!`)\1(?!`)", lambda m: keep(m[0]), "\n".join(out[:-1]))
    text = change(text)
    while "\0" in text:
        text = re.sub(r"\0(\d+)\0", lambda m: kept[int(m[1])], text)
    return text


class Site:
    kind = "markdown"
    blog = False
    prefix = ""  # a directory in the new site for all pages
    needs = (0, 4)  # the oldest ombryt for the result: 0.4 for the tabs and the aliases, 0.8 for the product page

    def __init__(self, root):
        self.root = root
        self.content = root
        self.static = []  # directories copied to the root of the site
        self.skip = set()
        self.config = {}
        self.url = self.title = self.description = ""
        self.pages, self.assets, self.links, self.tags = [], {}, [], {}
        self.redirects = []  # (old address, new address) from the configuration
        self.setup()

    # What differs between generators

    def setup(self):
        self.title = self.root.resolve().name

    def page_url(self, page):
        stem = stem_of(page.src)
        base = page.src[: page.src.rfind("/") + 1]
        return clean_url(base + ("" if stem.lower() in INDEX else stem))

    def blocks(self, lines):
        return lines

    def inline(self, text, page):
        return text

    # Reading the pages

    def load(self):
        for rel in walk(self.content, self.skip):
            path = self.content / rel
            if path.suffix.lower() in MARKDOWN:
                self.add_page(rel, path)
            else:
                self.assets[rel] = path
        for directory in self.static:
            for rel in walk(directory):
                self.assets.setdefault(rel, directory / rel)

    def add_page(self, rel, path, out=None):
        front, body = split_front(read(path), rel)
        page = Page(rel, front, body)
        page.out = out or self.prefix + re.sub(r"\.\w+$", ".md", rel)
        page.out = re.sub(r"(^|/)(_index|readme)\.md$", r"\1index.md", page.out, flags=re.I)
        page.out = "/".join(p.lstrip("_.") or "page" for p in page.out.split("/"))
        self.pages.append(page)
        return page

    def prepare(self):
        """URLs, titles and the lookup tables for links. Two files can not share a URL: the first keeps it."""
        self.by_src, self.by_url = {}, {}
        for page in sorted(self.pages, key=lambda p: stem_of(p.src).lower() == "readme"):  # an index goes first
            page.url = self.page_url(page)
            if page.url in self.by_url:
                note("Left out, because another page has the same URL", page.src)
                continue
            self.by_src[page.src], self.by_url[page.url] = page, page
            page.headings, page.ids, seen = {}, set(), defaultdict(int)
            h1 = None
            page.body = re.sub(r"\A\s*(\S[^\n]*)\n=+[ \t]*\n", r"# \1\n", page.body)
            for line, code in fenced(page.body.split("\n")):
                page.ids.update(
                    a or b for a, b in re.findall(r"""\bid=["']([^"']+)["']|\{:?\s*(?:/\*\s*)?#([\w.-]+)""", line)
                )
                m = None if code else re.match(r"^(#{1,6})\s+(.+)$", line)
                if m:
                    text = plain(m[2])
                    h1 = h1 or (text if m[1] == "#" else None)
                    n = seen[slugify(text)]
                    seen[slugify(text)] += 1
                    own = re.search(r"\{:?\s*(?:/\*\s*)?#([\w.-]+)[^}]*\}\s*$", m[2])
                    new = own[1] if own else slugify(text) + (f"-{n}" if n else "")
                    page.headings.setdefault(squash(text) + (str(n) if n else ""), new)
            page.h1 = h1
            title = page.front.get("title")
            page.title = str(title) if title else h1 or page.label or name_title(page)
        self.pages = [p for p in self.pages if self.by_src.get(p.src) is p]

    def redirect(self):
        """The redirects in the configuration become `aliases` of the pages they lead to."""
        for old, new in self.redirects:
            page = None if re.match(r"\w+:|//", new) else self.by_url.get(clean_url(re.sub(r"[?#].*", "", new)))
            if not page:
                note("Redirects to something that is not a page here", f"{old} -> {new}")
            elif clean_url(old) in self.by_url:
                note("Redirects left out, because there is a page at the address", old)
            else:
                page.aliases.append(clean_url(old))

    def hide_unpublished(self, page):
        """Hugo and Jekyll leave out pages with a date in the future, and Hugo those that have expired."""
        day = {k: str(fix_date(page.front.get(k)) or "")[:10] for k in ("date", "publishDate", "expiryDate")}
        today = datetime.date.today().isoformat()
        far = isinstance(page.front.get("date"), datetime.date) and page.front["date"].year == 9999
        if far or max(day["date"], day["publishDate"]) > today or "" < day["expiryDate"] <= today:
            page.front["draft"] = True
            note("Made a draft: it has expired, or its date is in the future", page.src)

    # Links

    def resolve(self, target, page):
        """The new address of a link, or None to leave it as it is."""
        target = target.strip()
        try:
            parts = urlsplit(target) if not target.startswith("{") else None
        except ValueError:  # such as http://[name]
            return None
        if not parts or parts.scheme or parts.netloc:
            return None
        path, frag = unquote(parts.path), parts.fragment
        found = page if not path else self.find(path, page)
        if found is None:
            return None
        if isinstance(found, str):
            return quote_path(found) + (f"#{frag}" if frag else "")
        if frag and frag not in found.ids:
            frag = found.headings.get(squash(unquote(frag)), frag)
        return (found.url if path else "") + (f"#{frag}" if frag else "")

    def find(self, path, page):
        options = [path.lstrip("/")] if path[0] == "/" else [join(dirname(page.src), path), path]
        for option in options:
            option = normpath(option)
            base = re.sub(r"\.(html|mdx?|markdown)$", "", option)
            for src in (
                option,
                *(base + e for e in MARKDOWN),
                *(join(option, i + e) for i in ("index", "README", "_index") for e in MARKDOWN),
            ):
                if src in self.by_src:
                    return self.by_src[src]
            if option in self.assets:
                return "/" + self.asset_out(option)
        url = clean_url(urljoin(page.url, path))
        for option in (url, url.rstrip("/") + ".html", re.sub(r"\.html$", "/", url)):
            if option in self.by_url:
                return self.by_url[option]
        return "/" + self.asset_out(url.strip("/")) if url.strip("/") in self.assets else None

    def asset_out(self, rel):
        return "/".join(p.lstrip("_") if p.startswith("_") else p for p in rel.split("/"))

    def fix_links(self, text, page):
        def markdown(m):
            new = self.resolve(m[2].strip("<>"), page)
            return m[0] if new is None else f"{m[1]}{new}{m[3]}"

        text = re.sub(r"(\]\(\s*)(<[^>\n]+>|(?:[^()\s]|\([^()\s]*\))+)([^)\n]*\))", markdown, text)
        text = re.sub(r"(?m)(^[> \t]*\[[^\]^][^\]]*\]:\s+)(\S+)(.*)$", markdown, text)
        return re.sub(r"""(<[a-zA-Z][^<>]*?\s(?:src|href)=["'])([^"'{}]+)(["'])""", markdown, text)

    def convert(self, page):
        lines = self.blocks(code_headers(page.body.split("\n"), page.src))

        def change(text):
            text = self.fix_links(self.inline(text, page), page)
            for left in re.findall(r"\{\{[<%]\s*/?([\w./-]+)|\{%-?\s*(\w+)|\{\{\s*([\w.]+)|<([A-Z]\w*)[\s/>]", text):
                name = next(x for x in left if x)
                note("Template code or components in markdown: replace with markdown or HTML", f"{page.src} ({name})")
            return text

        body = outside_code("\n".join(lines), change)
        body = re.sub(r"\n{4,}", "\n\n\n", body).strip("\n") + "\n"
        if self.blog and page.post and page.h1 and not page.front.get("title"):
            body = re.sub(r"(?m)^# .*\n+", "", body, count=1)  # the layout writes the title
        elif self.blog and not page.post and not page.h1:
            body = f"# {page.title}\n\n{body}"
        return body

    # Navigation

    def navigate(self):
        """The navigation follows the directories, as in Docusaurus."""
        sections = {}

        def section(directory):
            if directory in ("", "."):
                return None
            if directory not in sections:
                names = [f"{directory}/{i}{e}" for i in ("index", "README", "readme", "_index") for e in MARKDOWN]
                names += [f"{directory}/{directory.rsplit('/', 1)[-1]}{e}" for e in MARKDOWN]
                names += [f"{directory}{e}" for e in MARKDOWN]
                page = next((self.by_src[n] for n in names if n in self.by_src), None)
                page = page or self.by_url.get(ombryt_url(f"{self.prefix}{directory}/index.md"))
                sections[directory] = page or self.new_section(directory, name_title(directory))
                self.section_data(directory, sections[directory])
                if sections[directory].parent is None:
                    sections[directory].parent = section(dirname(directory))
            return sections[directory]

        for page in list(self.pages):
            parent = section(dirname(page.src))
            if parent is not page:
                page.parent = parent
            order = page.front.get("sidebar_position", page.front.get("weight", page.order))
            page.order = order if order not in (None, 0) else page.order
            page.label = page.front.get("sidebar_label") or page.front.get("linkTitle") or page.label

    def section_data(self, directory, page):
        pass

    def new_section(self, directory, title):
        """A page for a section that has none: the docs theme groups pages under a page."""
        page = Page(f"{directory}/index.md", {}, "")
        page.out, page.generated, page.title, page.h1 = f"{self.prefix}{directory}/index.md", True, title, None
        page.headings, page.ids = {}, set()
        page.url = ombryt_url(page.out)
        n = 2
        while page.url in self.by_url or page.src in self.by_src:
            page.src = f"{directory}-{n}/index.md"
            page.out = self.prefix + page.src
            page.url, n = ombryt_url(page.out), n + 1
        self.pages.append(page)
        self.by_src[page.src] = self.by_url[page.url] = page
        return page

    def finish_navigation(self):
        home = self.by_url.get("/")
        if not home:
            home = self.new_section("", self.title or "Home")
            home.out, home.url = "index.md", "/"
            self.by_url["/"] = home
        home.parent, home.order = None, -1
        # The theme has three levels: deeper pages move up to the third.
        for page in self.pages:
            chain, p = [], page.parent
            while p and p not in chain:
                chain.append(p)
                p = p.parent
            page.chain = chain[::-1]
        for page in self.pages:
            if len(page.chain) > 2:
                note("Deeper than the three levels of the docs theme: moved up to the third", page.src)
                page.parent = page.chain[1]
            if home in page.chain and page.parent is home:
                page.parent = None
        # The theme finds children by the title of their parent, so a parent's title has to be unique.
        groups = {id(p.parent): p.parent for p in self.pages if p.parent}
        count = defaultdict(int)
        for page in self.pages:
            count[page.title] += 1
        for page in sorted(groups.values(), key=lambda p: p.parent is None):  # the top ones keep their titles
            title = page.title = page.title.replace('"', "'").replace("\\", "/")
            if count[title] > 1:
                own = page.label if page.label and page.label != title else "section"
                where = (page.parent.label or page.parent.title) if page.parent else own
                page.label = page.label or title
                new, n = f"{title} ({where})", 2
                while count[new]:
                    new, n = f"{title} ({where} {n})", n + 1
                count[title] -= 1
                count[new] += 1
                page.title = new
        for page in self.pages:
            if getattr(page, "generated", False):
                kids = [p for p in self.pages if p.parent is (None if page is home else page) and p is not page]
                kids.sort(
                    key=lambda p: (
                        not isinstance(p.order, (int, float)),
                        p.order if isinstance(p.order, (int, float)) else 0,
                        p.title.lower(),
                    )
                )
                page.body = "".join(f"- [{p.label or p.title}]({p.url})\n" for p in kids if not p.excluded)

    # Front matter

    def front(self, page):
        old, new = page.front, {"title": page.title}
        if page.url != ombryt_url(page.out):
            new["url"] = page.url
        description = old.get("description") or old.get("summary") or old.get("excerpt")
        if isinstance(description, str):
            new["description"] = description.strip()
        for key, names in (("date", ("date", "publishDate")), ("updated", ("lastmod", "last_modified_at", "updated"))):
            value = fix_date(next((old[n] for n in names if old.get(n)), None))
            if key == "updated" and isinstance(old.get("last_update"), dict):  # Docusaurus
                value = value or fix_date(old["last_update"].get("date"))
            if value:
                new[key] = value
        tags = as_list(old["tags"]) if isinstance(old.get("tags"), str) else [str(t) for t in old.get("tags") or []]
        tags += [
            str(t)
            for t in (
                old.get("categories")
                if isinstance(old.get("categories"), list)
                else as_list(old.get("categories") or old.get("category") or "")
            )
        ]
        if tags:  # `HTML` and `html` are one tag page in ombryt: the first spelling is used for all
            new["tags"] = list(dict.fromkeys(self.tags.setdefault(slugify(t), t) for t in tags))
        if old.get("draft") is True or old.get("published") is False:
            new["draft"] = True
        if isinstance(old.get("search"), dict) and old["search"].get("exclude"):
            new["search"] = False
        image = old.get("image") or old.get("cover")
        image = image.get("path") or image.get("image") if isinstance(image, dict) else image
        if isinstance(image, str):
            new["metas"] = {"image": self.resolve(image, page) or image}
        moved = as_list(old.get("aliases")) + as_list(old.get("redirect_from"))
        if moved or page.aliases:  # ombryt's aliases are from the root of the site
            new["aliases"] = list(dict.fromkeys([m for m in moved if m.startswith("/")] + page.aliases))
            if any(not m.startswith("/") for m in moved):
                note("Redirects that do not start with / (aliases, redirect_from): write them from the root", page.src)
            if not new["aliases"]:
                del new["aliases"]
        if not self.blog:
            if page.label and page.label != page.title:
                new["nav_title"] = str(page.label)
            if page.parent:
                new["parent"] = page.parent.title
            if page.order is not None:
                new["nav_order"] = page.order
            if page.excluded:
                new["nav_exclude"] = True
            if page.h1:
                new["hide_title"] = True
            if "toc" in as_list(old.get("hide")) or old.get("hide_table_of_contents"):
                new["hide_toc"] = True
        used = {
            "slug",
            "permalink",
            "layout",
            "type",
            "id",
            "sidebar_position",
            "sidebar_label",
            "weight",
            "linkTitle",
            "hide",
            "template",
            "summary",
            "excerpt",
            "published",
            "publishDate",
            "lastmod",
            "last_modified_at",
            "last_update",
            "categories",
            "category",
            "image",
            "cover",
            "aliases",
            "redirect_from",
            "toc",
            "src",
            "content",
            "source",
            "reading",
            "url",
            "date",
            "updated",
            "tags",
            "draft",
            "search",
            "taxonomy",
            "metas",
            "sitemap",
            "expiryDate",
            "hide_table_of_contents",
            "outline",
            "has_children",
            "has_toc",
            "sidebar",
            "hero",
        }
        for key, value in old.items():
            if key not in used and key not in new:
                new[str(key)] = value
        return new

    # Writing

    def write(self, dest):
        src = dest / "src"
        for url in ("/", "/archive/") if self.blog else ():  # the starter has its own
            if url in self.by_url:
                self.pages.remove(self.by_url[url])
                note("Left out, because the blog starter has its own", self.by_url[url].src)
        if "/404.html" in self.by_url:
            (src / "404.md").unlink(missing_ok=True)
        for page in self.pages:
            path = src / page.out
            path.parent.mkdir(parents=True, exist_ok=True)
            front = yaml.safe_dump(self.front(page), sort_keys=False, allow_unicode=True, width=1000)
            path.write_text(f"---\n{front}---\n\n{self.convert(page)}", encoding="utf-8")
        for rel, path in self.assets.items():
            out = src / self.asset_out(rel)
            if not out.exists() and path.is_file():
                out.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, out)
        toml = dest / "ombryt.toml"
        text = toml.read_text(encoding="utf-8")
        if not re.match(r"https?://", self.url):
            self.url = ""
            note("Not found in the old configuration: set it in ombryt.toml", "[site] url")
        for key in ("url", "title", "description"):
            value = str(getattr(self, key) or "").strip()
            if value or key == "description":
                value = json.dumps(value, ensure_ascii=False)
                text = re.sub(rf"(?m)^{key} = .*$", lambda m: f"{key} = {value}", text, count=1)
        text = text.replace("strict_links = true", "strict_links = false # true when the links are fixed")
        toml.write_text(text, encoding="utf-8")
        if self.blog:
            with open(src / "css/style.css", "a", encoding="utf-8") as f:
                f.write("\n" + ALERT_CSS)
        else:
            data = {"top_links": [], "nav_links": self.links}
            repo = self.config.get("repo_url") if isinstance(self.config, dict) else None
            if repo:
                data["top_links"] = [{"title": "Repository", "url": repo}]
            (src / "_data.yaml").write_text(yaml.safe_dump(data, sort_keys=False, allow_unicode=True), encoding="utf-8")


def squash(text):
    text = unicodedata.normalize("NFKD", text)  # accents can be written in two ways
    return re.sub(r"[\W_]", "", text.lower())


def quote_path(path):
    return path.replace(" ", "%20").replace("(", "%28").replace(")", "%29")


def name_title(what):
    path = what if isinstance(what, str) else what.src
    name = path.rsplit("/", 1)[-1] if isinstance(what, str) else stem_of(path)
    if name.lower() in INDEX:
        name = dirname(path).rsplit("/", 1)[-1] or "Home"
    name = re.sub(r"^\d+[-_. ]+(?=\D)", "", name)
    name = re.sub(r"[-_]+", " ", name).strip()
    return name[:1].upper() + name[1:]


def fix_date(value):
    if value is None or isinstance(value, datetime.date) and value.year == 9999:
        return None
    if isinstance(value, datetime.date) and not isinstance(value, datetime.datetime):
        return value
    if isinstance(value, datetime.datetime):
        return value.isoformat()
    text = re.sub(r"\s+([+-]\d\d):?(\d\d)$", r"\1:\2", str(value).strip()).replace(" UTC", "Z")
    try:
        return datetime.datetime.fromisoformat(text).isoformat()
    except ValueError:
        return None


# The generators


class MkDocs(Site):
    kind = "MkDocs"

    def setup(self):
        c = self.config = load_config(self.root / "mkdocs.yml", self.root / "mkdocs.yaml")
        self.content = self.root / (c.get("docs_dir") or "docs")
        self.url, self.title, self.description = (c.get(k) or "" for k in ("site_url", "site_name", "site_description"))
        theme = c.get("theme")
        custom = theme.get("custom_dir") if isinstance(theme, dict) else None
        if custom:
            self.skip.add(os.path.relpath(self.root / custom, self.content).replace(os.sep, "/"))
            note("Theme overrides: redo them in src/_includes/", custom)
        plugins = c.get("plugins") or []
        names = (
            [next(iter(p)) if isinstance(p, dict) else str(p) for p in plugins]
            if isinstance(plugins, list)
            else plugins
        )
        built_in = ("search", "tags", "meta", "offline", "minify", "autorefs", "redirects")
        built_in += ("git-revision-date", "git-revision-date-localized")
        for name in names:
            if name.split("/")[-1] not in built_in:
                note("MkDocs plugins: what they made is not here", name)
        for css in [*(c.get("extra_css") or []), *(c.get("extra_javascript") or [])]:
            note("Extra CSS and JavaScript: link it in src/_includes/head.html if you still need it", str(css))

    def redirect(self):
        plugins = self.config.get("plugins") or []
        for plugin in [plugins] if isinstance(plugins, dict) else plugins:
            options = plugin.get("redirects") if isinstance(plugin, dict) else None
            for old, new in ((options or {}).get("redirect_maps") or {}).items():
                page = self.by_src.get(normpath(re.sub(r"#.*", "", str(new))))
                self.redirects.append((self.page_url(Page(str(old), {}, "")), page.url if page else str(new)))
        super().redirect()

    def page_url(self, page):
        url = super().page_url(page)
        return (
            url
            if self.config.get("use_directory_urls", True) or url.endswith("/") and stem_of(page.src).lower() in INDEX
            else url.rstrip("/") + ".html"
        )

    def navigate(self):
        nav = self.config.get("nav")
        if not nav:
            return super().navigate()
        placed, counter = set(), [0]

        def add(items, parent, directory):
            for item in items:
                label, value = next(iter(item.items())) if isinstance(item, dict) else (None, item)
                counter[0] += 1
                if isinstance(value, list):
                    first = value[0] if value and isinstance(value[0], str) else ""
                    index = self.by_src.get(normpath(first)) if stem_of(first).lower() in INDEX else None
                    if index and index.src not in placed and index.url != "/":
                        page, value = index, value[1:]
                        placed.add(page.src)
                    else:
                        page = self.new_section(join(directory, slugify(str(label)) or "section"), str(label))
                    page.label, page.parent, page.order = str(label), parent, counter[0]
                    add(value, page, join(directory, slugify(str(label)) or "section"))
                    continue
                value = str(value or "")
                page = self.by_src.get(normpath(value))
                if page and page.src not in placed:
                    placed.add(page.src)
                    page.label, page.parent, page.order = label, parent, counter[0]
                    if label and not page.h1 and not page.front.get("title"):
                        page.title = str(label)
                elif re.match(r"https?:", value):
                    self.links.append({"title": str(label or value), "url": value})
                elif not page:
                    note("Navigation entries without a page", value)

        add(nav, None, "")
        for page in self.pages:
            if page.src not in placed and not getattr(page, "generated", False):
                page.excluded = True
                note("Not in the navigation of mkdocs.yml, nor in the new one (nav_exclude)", page.src)

    def blocks(self, lines):
        return mkdocs_blocks(html_blocks(lines))

    def inline(self, text, page):
        text = re.sub(r"(?m)^\[TOC\]\s*$", "", text)
        text = re.sub(r"(?<=[)\0\]*])\{:?\s*[.#:\w][^}\n]*\}", "", text)
        text = re.sub(r":(material|fontawesome|octicons|simple)-[\w-]+:\s?", "", text)
        for what, pattern in (
            ("Snippets (--8<--): paste the text in", r"--8<--"),
            ("API pages from mkdocstrings: generate them another way", r"(?m)^\s*::: \S"),
        ):
            if re.search(pattern, text):
                note(what, page.src)
        return text


class Docusaurus(Site):
    kind = "Docusaurus"

    def setup(self):
        found = sorted(self.root.glob("docusaurus.config.*"), key=lambda p: (p.name.count("."), p.suffix == ".json"))
        text = read(found[0])  # there can be others, such as docusaurus.config.localized.json
        text = re.sub(r"(?m)^\s*//.*$", "", text)
        self.url, self.title, self.description = (js_string(text, k) for k in ("url", "title", "tagline"))
        self.url = self.url.rstrip("/") + (js_string(text, "baseUrl") or "/")
        self.content = self.root / "docs"
        if not self.content.is_dir() and (self.root.parent / "docs").is_dir():
            self.content = self.root.parent / "docs"
        docs = js_objects(text, "docs")  # the blog, and other instances of the docs plugin, have a routeBasePath too
        base = next(filter(None, (js_value(d, "routeBasePath") for d in docs or [text])), "")
        self.base = "docs" if not base else base.strip("/")
        self.prefix = f"{self.base}/" if self.base else ""
        self.static = [self.root / "static"]
        for name, what in (
            ("blog", "the blog"),
            ("src/pages", "React pages"),
            ("versioned_docs", "old versions"),
            ("i18n", "translations"),
        ):
            if (self.root / name).is_dir():
                note("Only docs/ was copied, not", what)
        if "client-redirects" in text:
            for entry in re.findall(r"\{[^{}]*\}", text):
                old = re.search(r"\bfrom[\"']?\s*:\s*(\[[^\]]*\]|([\"'`]).*?\2)", entry)
                if old and js_value(entry, "to"):
                    self.redirects += [(o, js_value(entry, "to")) for _, o in re.findall(r"([\"'`])(.*?)\1", old[1])]
            if "createRedirects" in text or not self.redirects:
                note("Redirects that are made by code: write them as aliases in the pages", "docusaurus.config")
        if list(self.root.glob("sidebars.*")):
            note("The sidebar follows the directories: check nav_order against", "sidebars.js")

    def load(self):
        super().load()
        self.pages = [p for p in self.pages if not re.search(r"(^|/)_", p.src)]  # partials, for imports
        for page in self.pages:  # a code block that is really MDX
            page.body = re.sub(r"(?ms)^(`{3,})mdx-code-block\n(.*?)^\1[ \t]*$", r"\2", page.body)

    def page_url(self, page):
        strip = lambda s: re.sub(r"^\d+\s*[-_.]+\s*(?=[^\d\s])", "", s)
        parts = [strip(p) for p in dirname(page.src).split("/") if p]
        number = re.match(r"^(\d+)\s*[-_.]+\s*(?=[^\d\s])", stem_of(page.src))
        page.order = int(number[1]) if number else None
        stem = strip(stem_of(page.src))
        slug = page.front.get("slug")
        if slug:
            path = slug if slug[0] == "/" else "/".join([*parts, slug])
        elif stem.lower() in INDEX or parts and stem.lower() == parts[-1].lower():
            path = "/".join(parts)
        else:
            path = "/".join([*parts, str(page.front.get("id") or stem)])
        return re.sub("/{2,}", "/", f"/{self.base}/{path}/")

    def section_data(self, directory, page):
        for name in ("_category_.json", "_category_.yml", "_category_.yaml"):
            path = self.content / directory / name
            if path.is_file():
                data = yaml.load(read(path), Loader) or {}
                self.assets.pop(f"{directory}/{name}", None)
                if data.get("label"):
                    page.label = data["label"]
                    if getattr(page, "generated", False):
                        page.title = data["label"]
                page.order = data.get("position", page.order)
                link = data.get("link") or {}
                if link.get("type") == "generated-index" and getattr(page, "generated", False):
                    slug = link.get("slug") or "/category/" + re.sub(r"[^\w -]", "", page.title.lower()).replace(
                        " ", "-"
                    )
                    del self.by_url[page.url]
                    page.url = clean_url(f"{self.base}/{slug}")
                    self.by_url[page.url] = page
        if page.order is None and (m := re.match(r"(\d+)[-_. ]", directory.rsplit("/", 1)[-1])):
            page.order = int(m[1])

    def blocks(self, lines):
        return colon_blocks(mdx_tabs(lines))

    def find(self, path, page):
        if path.startswith("@site/"):
            path = re.sub(r"^@site/(static|docs)?", "", path)
        elif path.startswith("pathname://"):
            path = path[11:]
        return super().find(path, page)

    def inline(self, text, page):
        text = re.sub(r"\{/\*\s*#([\w-]+)\s*\*/\}", r"{#\1}", text)
        text = re.sub(r"\{/\*.*?\*/\}", "", text, flags=re.S)
        text = re.sub(r"(?m)^import\s[^;]*?(['\"])[^'\"\n]+\1;?[ \t]*$", "", text)
        text = re.sub(
            r"(?m)^([> \t]*)</?(?:Tabs|TabItem|DocCardList)\b[^>]*?(?:label=\"([^\"]*)\"[^>]*)?/?>[ \t]*$",
            lambda m: f"{m[1]}\n{m[1]}**{m[2]}**\n{m[1]}" if m[2] else m[1],
            text,
        )
        return text


class VitePress(Site):
    kind = "VitePress"

    def setup(self):
        config = next(iter(sorted((self.root / ".vitepress").glob("config*"))), None)
        if config and config.is_dir():
            config = next(iter(sorted(config.glob("index.*"))), None)
        self.code = self.read_code(config) if config else []
        text = "\n".join(self.code)
        self.title, self.description = js_setting(text, "title"), js_setting(text, "description")
        self.url = js_setting(text, "hostname")  # of the sitemap
        source = js_string(text, "srcDir")
        self.content = self.root / source if source else self.root
        self.clean = bool(re.search(r"cleanUrls:\s*true", text))
        self.static = [self.content / "public"]
        self.skip = {"public"}
        excluded = re.search(r"\bsrcExclude\s*:\s*\[(.*?)\]", text, re.S)
        self.exclude = [m[1] for m in re.findall(JS_TEXT, excluded[1])] if excluded else []
        self.rewrites = []
        for rules in js_objects(text, "rewrites"):
            for m in re.finditer(rf"{JS_TEXT}\s*:\s*{JS_TEXT}", rules):
                self.rewrites.append(rewrite(m[2], m[4]))

    def read_code(self, config):
        """The configuration, and the files of the site that it imports."""
        root, seen, texts = self.root.resolve(), set(), []
        queue = [config.resolve(), *(p for g in ("config.*", "*/config.*") for p in sorted(root.glob(g)) if p.suffix in CODE)]
        while queue:
            path = queue.pop(0)
            if path in seen or not path.is_file() or not path.is_relative_to(root):
                continue
            seen.add(path)
            texts.append(read(path))
            for name in re.findall(r"""\bfrom\s*["'](\.{1,2}/[^"']+)["']""", texts[-1]):
                near = path.parent / name
                queue += [near, *(near.with_name(near.name + e) for e in CODE)]
        return texts

    def load(self):
        super().load()
        keep = {".js", ".ts", ".mjs", ".mts", ".json", ".yaml", ".vue"}
        self.assets = {r: p for r, p in self.assets.items() if self.static[0] in p.parents or p.suffix not in keep}
        self.pages = [p for p in self.pages if not glob_match(p.src, self.exclude)]
        self.moved, self.origin = {}, {}
        for page in self.pages:
            page.body = self.include(page.body, self.content / page.src, page.src)
            new = next(filter(None, (rule(page.src) for rule in self.rewrites)), page.src)
            if new != page.src:
                self.moved[page.src], self.origin[new] = new, page.src
                page.src = page.out = new
            if stem_of(page.src).lower() == "readme":  # a page as any other
                page.out = page.src

    def include(self, text, path, where, depth=0):
        """`<!--@include: ./part.md-->` and `<<< ./code.js` become what is in the files."""

        def target(name):
            file = self.content / name[2:] if name.startswith("@/") else path.parent / name
            return file if file.is_file() and depth < 9 else None

        def part(m):
            file = target(m[1].strip())
            if not file:
                note("Included files that were not found", f"{where} ({m[1].strip()})")
                return m[0]
            lines = split_front(read(file), str(file))[1].split("\n")
            if m[2]:
                lines = region(lines, m[2][1:])
            if m[3]:
                first, _, last = m[3].partition(",")
                lines = lines[int(first or 1) - 1 : int(last or 0) or (None if "," in m[3] else int(first))]
            return self.include("\n".join(lines).strip("\n"), file, where, depth + 1)

        text = re.sub(r"<!--\s*@include:\s*(.*?)(#[^\s{]+)?(?:\{(\d*,?\d*)\})?\s*-->", part, text)
        out = []
        for line, code in fenced(text.split("\n")):
            m = None if code else re.match(r"^(\s*)<<<\s*(\S+?)(#[\w-]+)?\s*(?:\{([^}]*)\})?\s*(\[.+\])?\s*$", line)
            file = target(m[2]) if m else None
            if not file:
                if m:
                    note("Included files that were not found", f"{where} ({m[2]})")
                out.append(line)
                continue
            lines = re.sub(r"\x1b\[[\d;]*m", "", read(file)).strip("\n").split("\n")
            lines = textwrap.dedent("\n".join(region(lines, m[3][1:]) if m[3] else lines)).strip("\n").split("\n")
            language = re.sub(r"^[\d,\s-]+(?=\D|$)|:.*", "", m[4] or "").strip().split(" ")[0]
            fence = "`" * max(3, *(len(f) + 1 for f in re.findall(r"`{3,}", "\n".join(lines))), 3)
            head = f"{fence}{language or file.suffix[1:]} {m[5] or ''}".rstrip()
            out += [m[1] + li if li else li for li in (head, *lines, fence)]
        return "\n".join(out)

    def find(self, path, page):
        found = super().find(path, page)
        if found is None and self.moved:  # the link can also be written from and to where the files were
            old = normpath(join(dirname(self.origin.get(page.src, page.src)), path))
            for name in (old, *(re.sub(r"\.(html|md)$", "", old) + e for e in (".md", "/index.md"))):
                if name in self.moved:
                    return self.by_src.get(self.moved[name])
            if old in self.assets:
                return "/" + self.asset_out(old)
        return found

    def navigate(self):
        """The groups follow the directories, and the order and the short titles the sidebar in the configuration."""
        labels, link, text = defaultdict(set), rf"\blink\s*:\s*{JS_TEXT}", rf"\btext\s*:\s*{JS_TEXT}"
        entries = []  # with the `base` that the file has: each language can have a file
        for code in self.code:
            bases = ["", *(m[1] for m in re.findall(rf"\bbase\s*:\s*{JS_TEXT}", code))]
            entries += [(entry, bases) for entry in re.findall(r"\{[^{}]*\}", code)]
        for entry, bases in entries:
            to, title = re.search(link, entry), re.search(text, entry)
            if not to or not title or re.match(r"\w+:|//", to[2]):
                continue
            path = re.sub(r"[?#].*|\.(html|md)$", "", to[2])
            urls = [clean_url(base + "/" + path) for base in bases]
            page = next((self.by_url[u] for url in urls for u in (url, url.rstrip("/") + ".html") if u in self.by_url), None)
            if page and page.url != "/" and "#" not in to[2]:
                page.order = len(labels) if page.order is None else page.order
                labels[page.url].add(title[2].replace("\\", ""))
        above = {d for p in self.pages for d in parents(p.src) if d != dirname(p.src) or stem_of(p.src) != "index"}
        for page in self.pages:
            directory = dirname(page.src)
            if stem_of(page.src) == "index" and directory in above:
                # It is the group, and the sidebar has it as "Overview" or so.
                language = re.search(rf"""\b{re.escape(directory)}["']?\s*:\s*\{{\s*label\s*:\s*{JS_TEXT}""", "\n".join(self.code))
                name = name_title(directory)
                page.label = language[2] if language else page.title if squash(page.title) == squash(name) else name
            elif len(labels[page.url]) == 1:  # with more, one is from the menu at the top
                page.label = plain(html.unescape(min(labels[page.url])))
            elif stem_of(page.src).lower() == "readme" and not labels[page.url]:
                page.excluded = True  # for the repository
        super().navigate()
        # A section is where the first of its pages is.
        for page in [p for p in self.pages if p.order is not None]:
            above, seen = page.parent, []
            while above and above not in seen:
                if getattr(above, "generated", False) and (above.order is None or above.order > page.order):
                    above.order = page.order
                seen.append(above)
                above = above.parent
        what = "The groups in the sidebar follow the directories" if any(labels.values()) else "The sidebar follows the directories"
        note(f"{what}: check nav_order against", ".vitepress/config")

    def page_url(self, page):
        base, stem = dirname(page.src), stem_of(page.src)
        if stem == "index":
            return clean_url(base)
        return clean_url(join(base, stem)) if self.clean else f"/{join(base, stem)}.html"

    def prepare(self):
        super().prepare()
        for page in self.pages:
            if page.front.get("layout") == "home" and (page.front.get("hero") or page.front.get("features")):
                hero = page.front.get("hero") or {}
                page.title = page.h1 or plain(str(hero.get("name") or "")) or self.title or "Home"
                page.front.pop("markdownStyles", None)
                page.home = True
                page.excluded = page.url == "/"
                self.needs = (0, 8)
                if hero.get("image"):
                    note("The picture on the front page (hero.image) is left out: add it to the text, or see https://ombryt.56k.guru/guide/product-sites/#images", page.src)

    def front(self, page):
        """`layout: home` becomes the front page of ombryt's `product.html`, which has the same parts."""
        new = super().front(page)
        if not getattr(page, "home", False):
            return new
        old = page.front.get("hero") or {}

        def link(item):
            url = str(item.get("link") or "")
            return self.resolve(url, page) or url

        # The name and the text are the two lines of the heading, and the tagline is the text below them.
        lines = [plain(str(old[k])) for k in ("name", "text") if old.get(k)]
        hero = dict(zip(("title", "tagline"), lines))
        if old.get("tagline"):
            hero["text"] = str(old["tagline"]).strip()
        actions = [{"title": str(a.get("text") or ""), "url": link(a)} for a in old.get("actions") or []]
        if actions:
            hero["actions"] = actions
        items = []
        for feature in new.pop("features", None) or []:
            item = {"title": plain(str(feature.get("title") or ""))}
            if feature.get("details"):
                item["text"] = str(feature["details"]).strip()
            if feature.get("link"):
                item["url"] = link(feature)
            icon = feature.get("icon")
            if isinstance(icon, str) and len(icon) <= 8 and not re.search(r"[\w./<]", icon):  # an emoji
                item["label"] = icon
            elif icon:
                note("Icons that are pictures are left out: choose from https://ombryt.56k.guru/guide/product-sites/#sections", page.src)
            items.append(item)
        new.pop("hide_title", None)
        new["layout"] = "product.html"
        if hero:
            new["hero"] = hero
        if items:
            cards = {"type": "cards", "items": items}
            if len(items) in (2, 4):
                cards["columns"] = len(items)
            new["sections"] = [cards]
        return new

    def blocks(self, lines):
        return colon_blocks(lines)

    def inline(self, text, page):
        text = re.sub(r"(?m)^\[\[toc\]\]\s*$", "", text, flags=re.I)
        return re.sub(r"(?ms)^<(script|style)\b[^>]*>.*?</\1>\s*$", "", text)


def permalink(template, page, date, title, extra):
    named = {
        "date": "/:categories/:year/:month/:day/:title:output_ext",
        "none": "/:categories/:title:output_ext",
        "pretty": "/:categories/:year/:month/:day/:title/",
        "ordinal": "/:categories/:year/:y_day/:title:output_ext",
    }
    values = {
        "title": title,
        "slug": title,
        "slugorcontentbasename": title,
        "contentbasename": title,
        "filename": title,
        "name": title,
        "output_ext": ".html",
        **extra,
    }
    if date:
        values |= {
            "year": f"{date:%Y}",
            "month": f"{date:%m}",
            "day": f"{date:%d}",
            "i_month": str(date.month),
            "i_day": str(date.day),
            "short_year": f"{date:%y}",
            "y_day": f"{date:%j}",
            "monthname": f"{date:%B}",
        }
    template = named.get(template, template)
    return clean_url(re.sub(r":(\w+?)(?=:|\W|$)", lambda m: str(values.get(m[1], "")), template))


class Jekyll(Site):
    kind = "Jekyll"

    def setup(self):
        c = self.config = load_config(self.root / "_config.yml", self.root / "_config.yaml", self.root / "_config.toml")
        self.title, self.description = (
            c.get("title") or c.get("name") or "",
            c.get("description") or c.get("tagline") or "",
        )
        self.url = str(c.get("url") or "").rstrip("/") + str(c.get("baseurl") or "")
        posts = sum(p.suffix in MARKDOWN for p in self.root.glob("**/_posts/**/*"))
        docs = [sum(p.suffix in MARKDOWN for p in (self.root / d).rglob("*")) for d in ("_docs", "docs", "documentation")]
        self.blog = posts > max(docs)

    def load(self):
        c = self.config
        exclude = {str(e).strip("/") for e in c.get("exclude") or []}
        exclude |= {
            "Gemfile",
            "Gemfile.lock",
            "LICENSE",
            "LICENSE.txt",
            "CNAME",
            "Rakefile",
            "package.json",
            "package-lock.json",
        }
        # Without front matter these are for the repository. A README is the front page if there is no other.
        repository = {"LICENSE.md", "CHANGELOG.md", "CODE_OF_CONDUCT.md", "CONTRIBUTING.md", "SECURITY.md"}
        if any((self.root / f"index{e}").is_file() for e in (*MARKDOWN, ".html")):
            repository.add("README.md")
        included = {str(e).strip("/") for e in c.get("include") or []}
        exclude -= included
        collections = c.get("collections") or {}
        if isinstance(collections, list):
            collections = {name: {} for name in collections}
        patterns = [e for e in exclude if "*" in e]
        for rel in walk(self.root, exclude):
            path, parts = self.root / rel, rel.split("/")
            is_md, special = path.suffix.lower() in MARKDOWN, next((p for p in parts if p[0] == "_"), None)
            if special in included:
                special = None
            if rel in exclude or path.suffix == ".gemspec" or glob_match(rel, patterns):
                continue
            if special in ("_posts", "_drafts"):
                if is_md:
                    page = self.add_page(rel, path, "posts/" + re.sub(r"\.\w+$", ".md", parts[-1]))
                    page.post = True
                    if special == "_drafts":
                        page.front["draft"] = True
            elif special and special[1:] in collections and parts[0] == special:
                if is_md:
                    self.add_page(rel, path).collection = collections[special[1:]] or {}
                else:
                    self.assets[rel] = path
            elif special:
                if special in ("_layouts", "_includes", "_sass", "_data", "_plugins"):
                    note("Theme files: redo what you need in src/_includes/ and CSS", special + "/")
            elif is_md and (rel not in repository or read(path).startswith("---")):
                self.add_page(rel, path)
            elif path.suffix in (".html", ".xml", ".scss", ".sass", ".css", ".js", ".json", ".txt") and read(
                path
            ).startswith("---\n"):
                note("Liquid pages: rewrite as .jinja templates if you still need them", rel)
            elif not is_md:
                self.assets[rel] = path
        for page in self.pages:
            moved = as_list(page.front.get("redirect_from"))
            if moved:  # they are from the root, with or without the /
                page.front["redirect_from"] = ["/" + m.lstrip("/") for m in moved]
            for default in c.get("defaults") or []:
                scope = default.get("scope") or {}
                kind = "posts" if page.post else "pages"
                if page.src.startswith(str(scope.get("path") or "")) and scope.get("type", kind) == kind:
                    page.front = {**(default.get("values") or {}), **page.front}
            page.body = self.include(page.body, self.root / page.src, page.src)
            if page.post and c.get("future") is not True:
                self.hide_unpublished(page)

    def include(self, text, path, where, depth=0):
        """`{% include_relative part.md %}` becomes what is in the file."""

        def part(m):
            file = path.parent / m[1]
            if not file.is_file() or depth > 8:
                return m[0]
            return self.include(read(file).strip("\n"), file, where, depth + 1)

        return re.sub(r"\{%-?\s*include_relative\s+([^\s{}%]+)\s*-?%\}", part, text)

    def page_url(self, page):
        own, stem = page.front.get("permalink"), stem_of(page.src)
        if own and ":" not in str(own):
            return clean_url(str(own))
        style = str(own or self.config.get("permalink") or "date")
        if page.post:
            collections = self.config.get("collections")
            posts = collections.get("posts") if isinstance(collections, dict) else None
            style = str(own or (posts or {}).get("permalink") or style)
            m = re.match(r"(\d{4})-(\d\d?)-(\d\d?)-(.+)", stem)
            date = page.front.get("date")
            if isinstance(date, str) and (text := fix_date(date)):
                date = datetime.datetime.fromisoformat(text)
            if isinstance(date, datetime.datetime) and date.tzinfo and self.config.get("timezone"):
                try:
                    date = date.astimezone(ZoneInfo(str(self.config["timezone"])))  # the day there is in the address
                except (KeyError, ValueError):
                    note("Unknown time zone", str(self.config["timezone"]))
            if not isinstance(date, datetime.date):
                date = datetime.date(*map(int, m.groups()[:3])) if m else None
            cats = page.front.get("categories") or page.front.get("category") or []
            cats = cats if isinstance(cats, list) else as_list(cats)
            title = str(page.front.get("slug") or (m[4] if m else stem))
            return permalink(style, page, date, title, {"categories": "/".join(str(x).lower() for x in cats)})
        rel = page.src.rsplit(".", 1)[0]
        collection = getattr(page, "collection", None)
        if collection is not None:
            name, path = rel[1:].split("/", 1)
            template = collection.get("permalink") or "/:collection/:path:output_ext"
            return permalink(template, page, None, stem, {"collection": name, "path": path})
        if stem.lower() in INDEX:
            return clean_url(dirname(rel))
        return clean_url(rel + ("/" if style == "pretty" or style.endswith("/") else ".html"))

    def prepare(self):
        if self.blog:
            self.pages = [p for p in self.pages if p.out != "index.md"]
        super().prepare()

    def navigate(self):
        """Just the Docs has the same nav_order, parent and nav_exclude. Other themes get the directories."""
        if not any("nav_order" in p.front or "parent" in p.front for p in self.pages):
            return super().navigate()
        by_title = {p.title: p for p in reversed(self.pages)}
        for page in self.pages:
            page.order = page.front.get("nav_order")
            page.excluded = page.front.get("nav_exclude") is True or not page.front.get("title")
            page.parent = by_title.get(str(page.front.get("parent"))) if page.front.get("parent") else None
            page.front = {k: v for k, v in page.front.items() if k not in ("parent", "nav_order", "nav_exclude")}

    def blocks(self, lines):
        text = "\n".join(lines)
        text = re.sub(
            r"\{%-?\s*highlight\s+(\w+)[^%]*%\}[ \t]*\n?(.*?)\n?[ \t]*\{%-?\s*endhighlight\s*-?%\}",
            r"```\1\n\2\n```",
            text,
            flags=re.S,
        )
        text = re.sub(r"[ \t]*\{%-?\s*(end)?raw\s*-?%\}", "", text)
        return jekyll_blocks(html_blocks(text.split("\n")))

    def inline(self, text, page):
        def link(m):
            name = m[2].strip()
            for p in self.pages:
                if (
                    p.src == name
                    or m[1] == "post_url"
                    and p.post
                    and p.src.split("_posts/")[-1].rsplit(".", 1)[0] == name
                ):
                    return p.url
            return m[0]

        text = re.sub(r"(?:\{\{\s*site\.(?:base)?url\s*\}\})*\{%-?\s*(link|post_url)\s+([^%]*?)\s*-?%\}", link, text)
        text = re.sub(
            r"""\{\{\s*["']([^"']*)["']\s*\|\s*(?:prepend:[^|}]*\|?\s*)*(?:relative_url|absolute_url)?\s*\}\}""",
            r"\1",
            text,
        )
        text = re.sub(r"\{\{\s*site\.(baseurl|url)\s*\}\}", "", text)
        return re.sub(r"\{:\s*[^}\n]*\}", "", text)


class Hugo(Site):
    kind = "Hugo"
    names = ("hugo.toml", "hugo.yaml", "hugo.yml", "config.toml", "config.yaml", "config.yml")

    def setup(self):
        c = load_config(*(self.root / d / n for d in ("", "config/_default") for n in self.names))
        c = self.config = {str(k).lower(): v for k, v in c.items()}
        for path in sorted((self.root / "config/_default").glob("*.*")):  # params.toml, languages.en.toml
            keys = path.stem.lower().split(".")
            if keys[0] in ("hugo", "config") or path.suffix not in (".toml", ".yaml", ".yml"):
                continue
            data = load_config(path)
            for key in reversed(keys):
                data = {key: data}
            have = c.get(keys[0])
            c[keys[0]] = {**have, **data[keys[0]]} if isinstance(have, dict) else data[keys[0]]
        params = c.get("params") if isinstance(c.get("params"), dict) else {}
        self.url, self.title = c.get("baseurl") or "", c.get("title") or ""
        self.description = params.get("description") or ""
        languages = c.get("languages") if isinstance(c.get("languages"), dict) else {}
        main = languages.get(c.get("defaultcontentlanguage") or "en") or next(iter(languages.values()), {})
        main = {str(k).lower(): v for k, v in main.items()} if isinstance(main, dict) else {}
        self.title = self.title or main.get("title") or ""
        self.content = self.root / (main.get("contentdir") or c.get("contentdir") or "content")
        self.main = str(c.get("defaultcontentlanguage") or "en")
        self.others = tuple(f".{code}" for code in languages if code != self.main)
        if len(languages) > 1:
            note("Only the main language was copied", self.main)
        self.static = [self.root / "static"]
        # Posts are in the usual directories, or in those with the date in the address.
        dated = [str(s) for s, rule in self.permalinks().items() if ":year" in str(rule)]
        names = dict.fromkeys(["posts", "post", "blog", *dated])
        self.sections = [s for s in names if s.strip("/.") and (self.content / s).is_dir()]
        size = lambda names: sum(len(list((self.content / n).rglob("*.md"))) for n in names)
        self.blog = size(self.sections) > size(["docs", "documentation"])
        self.lists = {}
        if (self.root / "layouts").is_dir():
            note("Theme files: redo what you need in src/_includes/ and CSS", "layouts/")

    def permalinks(self):
        rules = self.config.get("permalinks")
        rules = rules if isinstance(rules, dict) else {}
        return rules["page"] if isinstance(rules.get("page"), dict) else rules

    def load(self):
        super().load()
        self.pages = [p for p in self.pages if not (self.others and stem_of(p.src).endswith(self.others))]
        for page in self.pages:
            if stem_of(page.src).endswith("." + self.main):
                page.src = page.src.removesuffix(f".{self.main}.md") + ".md"
                page.out = page.out.removesuffix(f".{self.main}.md") + ".md"
            page.post = page.src.split("/")[0] in self.sections and stem_of(page.src) != "_index"
            self.hide_unpublished(page)
        if self.blog:
            lists = [
                p
                for p in self.pages
                if stem_of(p.src) == "_index" and p.src.split("/")[0] in ("_index.md", *self.sections)
            ]
            self.pages = [p for p in self.pages if p not in lists]
            for page in lists:
                self.lists[dirname(page.src)] = page.front.get("title")
                if page.src.count("/") > 1:
                    note("Lists of a subsection: make a .jinja page if you still need them", page.src)

    def page_url(self, page):
        own = page.front.get("url")
        if own:
            return clean_url(str(own))
        rel, stem = page.src.lower().replace(" ", "-"), stem_of(page.src).lower().replace(" ", "-")
        base = dirname(rel)
        if stem in ("index", "_index"):
            base, stem = (dirname(base), base.rsplit("/", 1)[-1]) if stem == "index" and base else (base, "")
        stem = str(page.front.get("slug") or stem)
        section = page.src.split("/")[0] if "/" in page.src else "/"
        regular = stem_of(page.src) != "_index"
        rule = self.permalinks().get(section) if regular else None
        ugly = self.config.get("uglyurls")
        ugly = regular and (ugly.get(section) if isinstance(ugly, dict) else ugly) is True
        ending = lambda url: url.rstrip("/") + ".html" if ugly and url != "/" else url
        if rule:
            date, title = page.front.get("date"), slugify(str(page.front.get("title") or stem))
            slug = str(page.front.get("slug") or title)
            if isinstance(date, str) and (text := fix_date(date)):
                date = datetime.datetime.fromisoformat(text)
            url = permalink(
                rule,
                page,
                date if isinstance(date, datetime.date) else None,
                title,
                {
                    "slug": slug,
                    "filename": stem,
                    "contentbasename": stem,
                    "section": page.src.split("/")[0],
                    "slugorcontentbasename": str(page.front.get("slug") or stem),
                    "slugorfilename": str(page.front.get("slug") or stem),
                    "sections": base,
                },
            )
            return ending(url)
        return ending(clean_url(join(base, stem)))

    def blocks(self, lines):
        text = "\n".join(lines)
        tag = r"\{\{[<%%]\s*%s\s*[>%%]\}\}"
        text = re.sub(
            tag % r"highlight\s+[\"']?(\w+)[^>%]*" + r"[ \t]*\n?(.*?)\n?[ \t]*" + tag % "/ *highlight",
            r"```\1\n\2\n```",
            text,
            flags=re.S,
        )

        def callout(m):
            args = m[2]
            title = re.search(r'title="([^"]*)"', args)
            kind = re.search(r'(?:type|color|icon)="?([\w-]+)', args) or re.match(r'\s*"?([\w-]+)"?(?!=)', args)
            return "\n".join(alert(kind[1] if kind else "note", title[1] if title else "", m[3].split("\n")))

        text = re.sub(
            tag % r"(hint|notice|alert|admonition|callout)\b([^>%]*?)" + "(.*?)" + tag % r"/\s*\1",
            callout,
            text,
            flags=re.S,
        )
        return text.split("\n")

    def inline(self, text, page):
        def shortcode(m):
            name, args = m[1], m[2]
            named = dict(re.findall(r"""(\w+)=["']([^"']*)["']""", args))
            first = re.match(r"""\s*["'`]?([^"'`\s]+)""", args)
            if name in ("ref", "relref") and first:
                path, hash_, frag = first[1].partition("#")
                named_so = [p for p in self.pages if f"/{p.src}".endswith((f"/{path}", f"/{path}.md"))]
                if path and not self.find(path, page) and len(named_so) == 1:  # Hugo finds a page by its name alone
                    path = "/" + named_so[0].src
                return self.resolve(path + hash_ + frag, page) or first[1]
            if name == "figure" and named.get("src"):
                caption = named.get("caption") or named.get("title") or ""
                return f"![{named.get('alt') or caption}]({named['src']})" + (f"\n\n*{caption}*" if caption else "")
            if name == "youtube" and first:
                video = named.get("id") or first[1]
                return f"[Video on YouTube](https://www.youtube.com/watch?v={video})"
            return m[0]

        return re.sub(r"\{\{[<%]\s*([\w-]+)([^>%]*?)/?\s*[>%]\}\}", shortcode, text)

    def write(self, dest):
        super().write(dest)
        for section in self.sections if self.blog else []:
            directory = dest / "src" / section
            directory.mkdir(exist_ok=True)
            (directory / "_data.yaml").write_text("layout: post.html\ntags: [post]\n", encoding="utf-8")
            if f"/{section}/" not in self.by_url:
                title = json.dumps(str(self.lists.get(section) or name_title(section)), ensure_ascii=False)
                only = f' if post.src is startingwith("{section}/")' if len(self.sections) > 1 else ""
                (dest / "src" / f"{section}.jinja").write_text(
                    LISTING.format(title=title, only=only), encoding="utf-8"
                )


CODE = (".ts", ".mts", ".js", ".mjs")
JS_TEXT = r"""(["'`])((?:\\.|(?!\1).)*)\1"""


def js_setting(text, key):
    """A string, or a constant that is one, in the configuration."""
    if value := js_string(text, key):
        return re.sub(r"\$\{[^}]*\}", "", value).strip()
    for name in re.findall(rf"(?m)^\s*{key}\s*:\s*(\w+)\s*,?\s*$", text):
        if m := re.search(rf"""\bconst\s+{name}\b[^=\n]*=\s*(["'`])([^"'`$\n]*)\1""", text):
            return m[2]
    return ""


def rewrite(old, new):
    """A rule in VitePress' `rewrites`: `en/:rest*` to `:rest*`."""
    wild = lambda m: rf"(?P<{m[1]}>{m[2] or ('.*' if m[3] == '*' else '.+' if m[3] == '+' else '[^/]+')})"
    parts = re.split(r"(:\w+(?:\([^)]*\))?[*+?]?)", old.strip("/"))
    one = r":(\w+)(?:\(([^)]*)\))?([*+?]?)"
    try:
        rule = re.compile("".join(re.sub(one, wild, p) if p[:1] == ":" else re.escape(p) for p in parts))
    except re.error:
        note("Rewrites that could not be read", old)
        return lambda path: None

    def apply(path):
        m = rule.fullmatch(path)
        return m and normpath(re.sub(one, lambda n: m.groupdict().get(n[1]) or "", new.strip("/")))

    return apply


def region(lines, name):
    """The lines between `#region name` and `#endregion`, or below the heading with that id."""
    out, depth = [], 0
    for line in lines:
        begins, ends = re.search(r"#?\bregion\b\s*([\w*-]*)", line), re.search(r"#?\bendregion\b", line)
        if ends:
            depth -= depth > 0
            if out and not depth:
                return out
        elif begins and (depth or begins[1] == name):
            depth += 1
        elif depth:
            out.append(line)
    if out:
        return out
    level = 0
    for line, code in fenced(lines):
        m = None if code else re.match(r"^(#{1,6})\s+(.+)$", line)
        if m and level and len(m[1]) <= level:
            break
        if m and not level and (f"#{name}}}" in m[2] or slugify(plain(m[2])) == slugify(name)):
            level = len(m[1])
        if level:
            out.append(line)
    return out or lines


def js_value(text, key):
    """A string in an object literal, wherever on the line it is."""
    m = re.search(rf"""\b{key}["']?\s*:\s*(["'`])(.*?)(?<!\\)\1""", text)
    return m[2] if m else ""


def js_objects(text, key):
    """The object literals that are the value of a key."""
    found = []
    for m in re.finditer(rf"\b{key}\s*:\s*\{{", text):
        depth, end = 1, m.end()
        while depth and end < len(text):
            depth += {"{": 1, "}": -1}.get(text[end], 0)
            end += 1
        found.append(text[m.end() : end])
    return found


def js_string(text, key):
    m = re.search(rf"""(?m)^\s*(?:{key}|"{key}"|'{key}')\s*:\s*(["'`])(.*?)(?<!\\)\1""", text)
    return m[2].replace("\\", "") if m else ""


def detect(root):
    if (root / "mkdocs.yml").is_file() or (root / "mkdocs.yaml").is_file():
        return MkDocs
    if list(root.glob("docusaurus.config.*")):
        return Docusaurus
    if (root / ".vitepress").is_dir():
        return VitePress
    if any((root / n).is_file() for n in ("_config.yml", "_config.yaml", "_config.toml")):
        return Jekyll
    configs = [n for n in Hugo.names if (root / n).is_file() or (root / "config/_default" / n).is_file()]
    if configs and ((root / "content").is_dir() or configs[0].startswith("hugo")):
        return Hugo
    return Site


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("old", type=Path, help="the directory with the old site's configuration file")
    parser.add_argument("new", type=Path, help="the ombryt project to make")
    parser.add_argument("--as", dest="style", choices=("docs", "blog"), help="when the guess is wrong (Jekyll, Hugo)")
    args = parser.parse_args()
    if not args.old.is_dir():
        sys.exit(f"{args.old} is not a directory")
    if args.new.exists() and (not args.new.is_dir() or any(args.new.iterdir())):
        sys.exit(f"{args.new} is not empty")
    if args.new.resolve().is_relative_to(args.old.resolve()):
        sys.exit("Put the new site outside the old one")
    if not shutil.which("ombryt"):
        sys.exit("ombryt is not on the PATH: https://ombryt.56k.guru/guide/getting-started/#install")
    version = subprocess.run(["ombryt", "--version"], check=True, capture_output=True, text=True).stdout.strip()
    number = re.search(r"(\d+)\.(\d+)", version)

    site = detect(args.old)(args.old)
    if args.style and isinstance(site, (Jekyll, Hugo)):
        site.blog = args.style == "blog"
    if not site.content.is_dir():
        sys.exit(f"{site.content} is missing")
    site.load()
    if not site.pages:
        sys.exit(f"No markdown pages in {site.content}")
    site.prepare()
    if number and (int(number[1]), int(number[2])) < site.needs:
        sys.exit(f"This needs ombryt {site.needs[0]}.{site.needs[1]}.0 or later, and the one on the PATH is {version}")
    site.redirect()
    if not site.blog:
        site.navigate()
        site.finish_navigation()

    theme = [] if site.blog else ["--theme", "docs"]
    subprocess.run(["ombryt", "init", str(args.new), *theme], check=True, stdout=subprocess.DEVNULL)
    if site.blog:
        shutil.rmtree(args.new / "src/posts") if site.kind == "Hugo" else [
            p.unlink() for p in (args.new / "src/posts").glob("*.md")
        ]
    else:
        shutil.rmtree(args.new / "src/guide")
        (args.new / "src/index.md").unlink()
    site.write(args.new)

    style = "a blog" if site.blog else "documentation"
    print(f"{site.kind} site, taken as {style}: {len(site.pages)} pages and {len(site.assets)} files in {args.new}")
    if todo:
        print("\nLeft for you:")
        for what, where in todo.items():
            more = f" and {len(where) - 5} more" if len(where) > 5 else ""
            print(f"- {what}: {', '.join(where[:5])}{more}")
    print(f"\nNext: ombryt -C {args.new} serve")


if __name__ == "__main__":
    main()
