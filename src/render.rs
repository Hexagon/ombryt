//! Templates: a MiniJinja environment with ombryt's filters, the `search` object and layout chaining.
//!
//! Templates live in `_includes/`. A template may start with front matter naming its own `layout`, so layouts can
//! wrap each other (as in Lume or Eleventy); `{% extends %}` works too.

use crate::config::Config;
use crate::markdown::Renderer;
use crate::query::{Query, Sort};
use crate::theme::Theme;
use crate::util;
use minijinja::value::{Enumerator, Kwargs, Object, ObjectRepr, Serde, from_args};
use minijinja::{AutoEscape, Environment, Error, ErrorKind, State, UndefinedBehavior, Value};
use serde_json::{Map, Value as Json};
use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

/// A page as templates and queries see it.
#[derive(Debug)]
pub struct Entry {
    pub data: Map<String, Json>,
    pub value: Value,
}

impl Entry {
    pub fn new(data: Map<String, Json>) -> Entry {
        let value = Value::from(Serde(&data));
        Entry { data, value }
    }
}

/// Matches of a (query, sort) pair, as indexes into `Search::entries`.
type Found = Arc<Vec<usize>>;

/// `search` in templates: queries over every page's data (and, for markdown pages, `content`).
#[derive(Debug)]
pub struct Search {
    pub entries: Arc<Vec<Entry>>,
    /// Results by (query, sort). Pages do not change while templates render, and a theme's nav makes the same
    /// queries on every page.
    cache: Mutex<HashMap<(String, String), Found>>,
    /// `search.tree()` by its arguments: a navigation is the same on every page.
    trees: Mutex<HashMap<String, Value>>,
}

impl Search {
    pub fn new(entries: Vec<Entry>) -> Search {
        Search { entries: Arc::new(entries), cache: Mutex::default(), trees: Mutex::default() }
    }

    fn found(&self, query: &str, sort: &str) -> Found {
        let sort = if sort.is_empty() { "date=desc" } else { sort };
        let key = (query.to_string(), sort.to_string());
        let cached = self.cache.lock().unwrap().get(&key).cloned();
        match cached {
            Some(found) => found,
            None => {
                // Computed outside the lock, so other threads are not held up; two may compute the same result.
                let q = Query::parse(query);
                let mut found: Vec<usize> =
                    (0..self.entries.len()).filter(|&i| q.matches(&self.entries[i].data)).collect();
                let s = Sort::parse(sort);
                found.sort_by(|&a, &b| s.compare(&self.entries[a].data, &self.entries[b].data));
                let found = Arc::new(found);
                self.cache.lock().unwrap().insert(key, found.clone());
                found
            }
        }
    }

    pub fn find(&self, query: &str, sort: &str, limit: usize) -> Vec<&Entry> {
        let found = self.found(query, sort);
        let n = if limit > 0 { limit.min(found.len()) } else { found.len() };
        found[..n].iter().map(|&i| &self.entries[i]).collect()
    }

    /// The pages matching `query` as a tree, flattened: those with no `parent` field, each followed by the pages
    /// whose `parent` is its `key` field, and so on for `depth` levels. Pages without a title are left out, with
    /// what is below them. Made once: the docs theme asks for it on every page.
    fn tree(&self, query: &str, parent: &str, key: &str, sort: &str, depth: usize) -> Value {
        let id = format!("{query}\n{parent}\n{key}\n{sort}\n{depth}");
        if let Some(tree) = self.trees.lock().unwrap().get(&id) {
            return tree.clone();
        }
        let mut order = Vec::new();
        self.branch(&format!("{query} {parent}="), (query, parent, key, sort), depth, &mut order);
        let urls = order
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(n, &i)| Some((self.entries[i].data.get("url")?.as_str()?.to_string(), n)));
        let tree = Value::from_object(Tree { urls: urls.collect(), order, entries: self.entries.clone() });
        self.trees.lock().unwrap().insert(id, tree.clone());
        tree
    }

    fn branch(&self, query: &str, args: (&str, &str, &str, &str), depth: usize, order: &mut Vec<usize>) {
        let (base, parent, key, sort) = args;
        for &i in self.found(query, sort).iter() {
            let data = &self.entries[i].data;
            if data.get("title").map(util::json_str).unwrap_or_default().is_empty() || order.contains(&i) {
                continue;
            }
            order.push(i);
            if depth > 1 {
                let value = data.get(key).map(util::json_str).unwrap_or_default();
                self.branch(&format!("{base} {parent}=\"{value}\""), args, depth - 1, order);
            }
        }
    }

    /// Distinct values of `key` (a list field like `tags`, or a plain one) over the pages matching `query`, in the
    /// order they first appear (newest pages first), with how many pages have each.
    pub fn values(&self, key: &str, query: &str, exclude: &[String]) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        let path: Vec<String> = key.split('.').map(str::to_string).collect();
        for e in self.find(query, "date=desc", 0) {
            let vals: Vec<String> = match crate::query::lookup(&e.data, &path) {
                Some(Json::Array(items)) => items.iter().map(util::json_str).collect(),
                Some(v) => vec![util::json_str(v)],
                None => vec![],
            };
            for v in vals {
                if v.is_empty() || exclude.contains(&v) {
                    continue;
                }
                match out.iter_mut().find(|(name, _)| *name == v) {
                    Some((_, n)) => *n += 1,
                    None => out.push((v, 1)),
                }
            }
        }
        out
    }

    fn neighbour(&self, url: &str, query: &str, sort: &str, step: isize) -> Value {
        let list = self.find(query, sort, 0);
        let Some(i) = list.iter().position(|e| e.data.get("url").and_then(Json::as_str) == Some(url)) else {
            return Value::UNDEFINED;
        };
        let j = i as isize + step;
        if j < 0 {
            return Value::UNDEFINED;
        }
        list.get(j as usize).map(|e| e.value.clone()).unwrap_or(Value::UNDEFINED)
    }
}

impl Object for Search {
    fn call_method(self: &Arc<Self>, _: &mut State, method: &str, args: &[Value]) -> Result<Value, Error> {
        let arg = |v: Option<Value>| v.filter(|v| !v.is_undefined() && !v.is_none()).map(|v| v.to_string());
        match method {
            // search.pages(query="", sort="date=desc", limit=0)
            "pages" => {
                let (q, s, l): (Option<Value>, Option<Value>, Option<usize>) = from_args(args)?;
                let found = self.find(&arg(q).unwrap_or_default(), &arg(s).unwrap_or_default(), l.unwrap_or(0));
                Ok(Value::from_iter(found.into_iter().map(|e| e.value.clone())))
            }
            // search.tree(query, parent, key, sort, depth=3): the pages of a navigation, in its order.
            "tree" => {
                let (q, parent, key, s, depth): (String, String, String, Option<Value>, Option<usize>) =
                    from_args(args)?;
                Ok(self.tree(&q, &parent, &key, &arg(s).unwrap_or_default(), depth.unwrap_or(3)))
            }
            // search.page(query, sort="date=desc"): the first match.
            "page" => {
                let (q, s): (Option<Value>, Option<Value>) = from_args(args)?;
                let found = self.find(&arg(q).unwrap_or_default(), &arg(s).unwrap_or_default(), 1);
                Ok(found.first().map(|e| e.value.clone()).unwrap_or(Value::UNDEFINED))
            }
            // search.next(url, query, sort) / search.previous(url, query, sort): neighbours in that order.
            // Lume's names (nextPage, previousPage) are accepted too.
            "next" | "nextPage" | "previous" | "previousPage" => {
                let (u, q, s): (String, Option<Value>, Option<Value>) = from_args(args)?;
                let step = if method.starts_with("next") { 1 } else { -1 };
                Ok(self.neighbour(&u, &arg(q).unwrap_or_default(), &arg(s).unwrap_or_default(), step))
            }
            // search.values(key="tags", query="", exclude=[]): [{name, count}]
            "values" | "tags" => {
                let (a, b, exclude): (Option<Value>, Option<Value>, Option<Vec<String>>) = from_args(args)?;
                let (key, query) = if method == "tags" {
                    ("tags".to_string(), arg(a).unwrap_or_default())
                } else {
                    (arg(a).unwrap_or_else(|| "tags".into()), arg(b.clone()).unwrap_or_default())
                };
                let exclude = if method == "tags" {
                    b.and_then(|b| b.try_iter().ok().map(|i| i.map(|v| v.to_string()).collect())).unwrap_or_default()
                } else {
                    exclude.unwrap_or_default()
                };
                let vals = self.values(&key, &query, &exclude);
                Ok(Value::from_iter(vals.into_iter().map(|(name, count)| {
                    Value::from_iter([("name", Value::from(name)), ("count", Value::from(count))])
                })))
            }
            _ => Err(Error::new(ErrorKind::UnknownMethod, format!("search has no method {method}"))),
        }
    }
}

/// What `search.tree()` returns: a list of pages that also knows where each one is.
#[derive(Debug)]
struct Tree {
    entries: Arc<Vec<Entry>>,
    order: Vec<usize>,
    /// The place in `order` of each address.
    urls: HashMap<String, usize>,
}

impl Object for Tree {
    fn repr(self: &Arc<Self>) -> ObjectRepr {
        ObjectRepr::Seq
    }

    fn get_value(self: &Arc<Self>, key: &Value) -> Option<Value> {
        Some(self.entries[*self.order.get(key.as_usize()?)?].value.clone())
    }

    fn enumerate(self: &Arc<Self>) -> Enumerator {
        Enumerator::Seq(self.order.len())
    }

    fn call_method(self: &Arc<Self>, _: &mut State, method: &str, args: &[Value]) -> Result<Value, Error> {
        let page = |n: Option<usize>| match n.and_then(|n| self.order.get(n)) {
            Some(&i) => self.entries[i].value.clone(),
            None => Value::UNDEFINED,
        };
        match method {
            // tree.next(url) / tree.previous(url): the page after or before the one at `url`.
            "next" | "previous" => {
                let (url,): (String,) = from_args(args)?;
                let at = self.urls.get(&url);
                Ok(page(at.and_then(|&n| if method == "next" { n.checked_add(1) } else { n.checked_sub(1) })))
            }
            // tree.find(field, value): the first page whose `field` is `value`.
            "find" => {
                let (field, value): (String, Value) = from_args(args)?;
                let value = value.to_string();
                let has = |&&i: &&usize| match self.entries[i].data.get(&field) {
                    Some(Json::String(text)) => *text == value,
                    Some(other) => util::json_str(other) == value,
                    None => false,
                };
                Ok(self.order.iter().find(has).map(|&i| self.entries[i].value.clone()).unwrap_or(Value::UNDEFINED))
            }
            _ => Err(Error::new(ErrorKind::UnknownMethod, format!("a tree has no method {method}"))),
        }
    }
}

/// A page's template context: a few variables ombryt sets, then the page's own data.
#[derive(Debug)]
pub struct Ctx {
    pub extra: Vec<(&'static str, Value)>,
    pub page: Value,
}

impl Object for Ctx {
    fn get_value(self: &Arc<Self>, key: &Value) -> Option<Value> {
        let key = key.as_str()?;
        if let Some((_, v)) = self.extra.iter().find(|(k, _)| *k == key) {
            return Some(v.clone());
        }
        match key {
            "page" => return Some(self.page.clone()),
            // Globals win over page fields of the same name (`search: false` keeps a page out of the index).
            "site" | "search" => return None,
            _ => {}
        }
        self.page.get_attr(key).ok().filter(|v| !v.is_undefined())
    }

    fn enumerate(self: &Arc<Self>) -> Enumerator {
        Enumerator::NonEnumerable
    }
}

/// The tags (`{% name arg … %}`) of a template: the name and the first word after it.
fn tags(text: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("{%").into_iter().chain(rest.find("{#")).min() {
        let (open, after) = rest[i..].split_at(2);
        let Some((inner, next)) = after.split_once(if open == "{#" { "#}" } else { "%}" }) else { break };
        rest = next;
        if open == "{%" {
            let mut words = inner.trim_matches(['-', '+']).split_whitespace();
            let name = words.next().unwrap_or("");
            out.push((name, words.next().unwrap_or("")));
            if name == "raw" {
                rest = rest.find("endraw").map(|i| &rest[i..]).unwrap_or("");
            }
        }
    }
    out
}

/// The template that `text` extends, if it is named outright and not by an expression.
fn extends(text: &str) -> Option<&str> {
    tags(text).into_iter().find(|(name, _)| *name == "extends").and_then(|(_, arg)| quoted(arg))
}

fn quoted(arg: &str) -> Option<&str> {
    let quote = arg.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    arg.strip_prefix(quote)?.strip_suffix(quote)
}

/// The blocks in `text`, and whether each is at the top, not inside another block.
fn blocks(text: &str) -> Vec<(&str, bool)> {
    let mut depth = 0usize;
    let mut out = Vec::new();
    for (name, arg) in tags(text) {
        match name {
            "block" => {
                out.push((arg, depth == 0));
                depth += 1;
            }
            "endblock" => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    out
}

/// Finds templates in the project (layer 0), the theme (1) and the theme that one extends (2).
///
/// `base.html` is the first there is. `theme/base.html` is the one below the template that asks for it, so that a
/// template can extend the one it replaces. That is `theme/theme/base.html` when the theme's own `base.html` does it.
#[derive(Debug)]
struct Lookup {
    dir: PathBuf,
    theme: Option<Theme>,
}

/// What `theme/` means at the start of a template's name, unless there is a directory called that.
const BELOW: &str = "theme/";

/// A template without its front matter.
struct Source {
    layout: Option<String>,
    body: String,
}

impl Lookup {
    /// A template by its path as given.
    fn literal(&self, name: &str) -> Option<(usize, String)> {
        // Only what is in the directories: a theme may be somebody else's.
        if !Path::new(name).components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
            return None;
        }
        if let Ok(text) = std::fs::read_to_string(self.dir.join(name)) {
            return Some((0, text));
        }
        self.theme.as_ref()?.template(name, 0).map(|(i, text)| (i + 1, text))
    }

    fn find(&self, name: &str) -> Option<(usize, String)> {
        if let Some(found) = self.literal(name) {
            return Some(found);
        }
        let mut rest = name;
        let mut skip = 0;
        while let Some(r) = rest.strip_prefix(BELOW) {
            rest = r;
            skip += 1;
        }
        if skip == 0 || rest.contains("..") {
            return None;
        }
        self.theme.as_ref()?.template(rest, skip - 1).map(|(i, text)| (i + 1, text))
    }

    /// The full name of the template that one in `layer` calls `name`.
    fn full_name(&self, name: &str, layer: usize) -> String {
        match name.strip_prefix(BELOW) {
            Some(rest) if self.literal(name).is_none() => format!("{}{rest}", BELOW.repeat(layer + 1)),
            _ => name.to_string(),
        }
    }

    /// A theme's template with full names in its `extends`, `include`, `import` and `from`. MiniJinja's own callback for
    /// this knows only the first template of a chain, not the one that asks.
    fn with_full_names(&self, body: &str, layer: usize) -> String {
        let mut out = String::with_capacity(body.len());
        let mut done = 0;
        let names = tags(body).into_iter().filter(|(tag, _)| matches!(*tag, "extends" | "include" | "import" | "from"));
        for name in names.filter_map(|(_, arg)| quoted(arg)) {
            let at = name.as_ptr() as usize - body.as_ptr() as usize;
            out += &body[done..at];
            out += &self.full_name(name, layer);
            done = at + name.len();
        }
        out + &body[done..]
    }

    /// The full name of the template below that `body`, in `layer`, extends.
    fn below(&self, body: &str, layer: usize) -> Option<String> {
        let name = extends(body).filter(|n| n.starts_with(BELOW) && self.literal(n).is_none())?;
        Some(self.full_name(name, layer))
    }

    fn load(&self, name: &str) -> Result<Option<Source>, Error> {
        let Some((layer, text)) = self.find(name) else { return Ok(None) };
        let (data, body) = crate::content::front_matter(&text, name)
            .map_err(|e| Error::new(ErrorKind::SyntaxError, format!("{e:#}")))?;
        let layout = match data.get("layout").and_then(Json::as_str) {
            Some(layout) => Some(self.full_name(layout, layer)),
            // A template that extends the one it replaces has the same layout, unless it says otherwise.
            None => match self.below(&body, layer) {
                Some(below) => self.load(&below)?.and_then(|s| s.layout),
                None => None,
            },
        };
        Ok(Some(Source { layout, body: self.with_full_names(&body, layer) }))
    }

    /// The blocks of a template and those it extends, down through the themes.
    fn all_blocks(&self, name: &str) -> Option<Vec<String>> {
        let (layer, text) = self.find(name)?;
        let mut out: Vec<String> = blocks(&text).into_iter().map(|(b, _)| b.to_string()).collect();
        if let Some(below) = self.below(&text, layer) {
            out.extend(self.all_blocks(&below)?);
        }
        Some(out)
    }

    /// Blocks that templates in `dir` define for the theme's template below, but that it does not have. They would be
    /// left out without a word.
    fn unknown_blocks(&self, dir: &Path, layer: usize) -> Vec<String> {
        let mut out = Vec::new();
        for entry in walkdir::WalkDir::new(dir).sort_by_file_name().into_iter().flatten() {
            let Ok(text) = std::fs::read_to_string(entry.path()) else { continue };
            let Some(below) = self.below(&text, layer) else { continue };
            let Some(known) = self.all_blocks(&below) else { continue };
            let file = entry.path().strip_prefix(dir).unwrap_or(entry.path()).display();
            for (name, _) in blocks(&text).into_iter().filter(|(b, top)| *top && !known.iter().any(|k| k == b)) {
                let theirs = below.trim_start_matches(BELOW);
                out.push(format!(
                    "{file}: the theme's {theirs} has no block {name:?}, so it is not used; it has {}",
                    known.join(", ")
                ));
            }
        }
        out
    }
}

/// Mistakes in the project's templates, and in a theme of its own, that rendering does not find.
pub fn check(config: &Config) -> Vec<String> {
    let lookup = Lookup { dir: config.templates_dir(), theme: config.theme.clone() };
    let mut out = lookup.unknown_blocks(&lookup.dir, 0);
    if let Some(dir) = config.theme.as_ref().and_then(|t| t.dir()) {
        out.extend(lookup.unknown_blocks(&dir.join("_includes"), 1));
    }
    out
}

/// The layouts of the templates loaded so far, by name.
type Loaded = Arc<Mutex<HashMap<String, Option<String>>>>;

pub struct Templates {
    pub env: Environment<'static>,
    loaded: Loaded,
}

fn auto_escape(name: &str) -> AutoEscape {
    let name = name.trim_end_matches(".jinja");
    match name.rsplit_once('.').map(|(_, e)| e) {
        Some("html" | "htm" | "njk" | "xml" | "svg") | None => AutoEscape::Html,
        Some("json") => AutoEscape::Json,
        _ => AutoEscape::None,
    }
}

fn error(msg: impl Into<std::borrow::Cow<'static, str>>) -> Error {
    Error::new(ErrorKind::InvalidOperation, msg)
}

/// Date formats: `DATE` (2023-09-21), `HUMAN_DATE` (September 21, 2023), `DATETIME`, `ISO`/`RFC3339`, `RFC2822`,
/// `YEAR`, or any strftime pattern (`%d %b %Y`).
pub fn format_date(value: &str, format: &str) -> Option<String> {
    let ts = util::parse_date(value)?;
    let pattern = match format {
        "DATE" | "" => "%Y-%m-%d",
        "HUMAN_DATE" => "%B %-d, %Y",
        "DATETIME" => "%Y-%m-%d %H:%M",
        "ISO" | "RFC3339" => "%Y-%m-%dT%H:%M:%SZ",
        "RFC2822" => "%a, %d %b %Y %H:%M:%S +0000",
        "YEAR" => "%Y",
        other => other,
    };
    let zoned = ts.to_zoned_datetime(jiff::tz::TimeZone::UTC);
    jiff::fmt::strtime::format(pattern, &zoned).ok()
}

impl Templates {
    pub fn new(config: &Config, markdown: Renderer, search: Arc<Search>) -> Templates {
        let mut env = Environment::new();
        env.set_undefined_behavior(UndefinedBehavior::Chainable);
        env.set_auto_escape_callback(auto_escape);
        env.set_debug(true);
        // Escape only what HTML needs (MiniJinja's default also escapes `/`), and print `none` as nothing.
        env.set_formatter(|out, state, value| {
            if value.is_none() || value.is_undefined() {
                return Ok(());
            }
            if matches!(state.auto_escape(), AutoEscape::Html) && !value.is_safe() {
                out.write_str(&util::escape_xml(&value.to_string())).map_err(Error::from)?;
                return Ok(());
            }
            minijinja::escape_formatter(out, state, value)
        });

        let lookup = Lookup { dir: config.templates_dir(), theme: config.theme.clone() };
        let loaded = Loaded::default();
        let seen = loaded.clone();
        env.set_loader(move |name| {
            let Some(source) = lookup.load(name)? else { return Ok(None) };
            seen.lock().unwrap().insert(name.to_string(), source.layout);
            Ok(Some(source.body))
        });

        let md = markdown.clone();
        env.add_filter("md", move |v: Value| -> Value {
            if v.is_undefined() || v.is_none() {
                return Value::from_safe_string(String::new());
            }
            Value::from_safe_string(md.render_inline(&v.to_string()))
        });
        let md = markdown;
        env.add_filter("md_inline", move |v: Value| -> Value {
            if v.is_undefined() || v.is_none() {
                return Value::from_safe_string(String::new());
            }
            let html = md.render_inline(&v.to_string());
            let html = html.trim();
            let html = html.strip_prefix("<p>").and_then(|h| h.strip_suffix("</p>")).unwrap_or(html);
            Value::from_safe_string(html.to_string())
        });
        env.add_filter("date", |v: Value, format: Option<String>| -> Result<String, Error> {
            if v.is_undefined() || v.is_none() {
                return Ok(String::new());
            }
            let text = v.to_string();
            let f = format.unwrap_or_default();
            format_date(&text, &f).ok_or_else(|| error(format!("date: can not format {text:?} as {f:?}")))
        });
        let site_url = config.site.url.clone();
        let base = config.base().to_string();
        env.add_filter("url", move |v: Value, absolute: Option<bool>| -> String {
            let url = v.to_string();
            if url.contains("://") || url.starts_with("//") {
                return url;
            }
            let path = if url.starts_with('/') { format!("{base}{url}") } else { url };
            if absolute.unwrap_or(false) {
                let origin = match site_url.split_once("://") {
                    Some((scheme, rest)) => format!("{scheme}://{}", rest.split('/').next().unwrap_or("")),
                    None => site_url.clone(),
                };
                format!("{origin}{path}")
            } else {
                path
            }
        });
        // The size of an image among the site's files, for a layout's own `<img>`: `{width, height}`, or none.
        let (src, base) = (config.src_dir(), config.base().to_string());
        env.add_filter("image_size", move |v: Value| -> Value {
            let url = v.to_string();
            let path = url.strip_prefix(&base).filter(|rest| rest.starts_with('/')).unwrap_or(&url);
            let path = util::percent_decode(path.split(['?', '#']).next().unwrap_or_default());
            let Some(path) = path.strip_prefix('/').filter(|p| !p.starts_with('/') && !p.split('/').any(|s| s == ".."))
            else {
                return Value::from(());
            };
            match crate::image::size_of(&src.join(path)) {
                Some((width, height)) => Value::from(BTreeMap::from([("width", width), ("height", height)])),
                None => Value::from(()),
            }
        });
        env.add_filter("dump", |v: Value| -> Result<Value, Error> {
            let json = serde_json::to_string(&v).map_err(|e| error(e.to_string()))?;
            let json = json.replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026");
            Ok(Value::from_safe_string(json))
        });
        env.add_filter("slugify", |v: String| util::slugify(&v));
        env.add_filter("plaintext", |v: Value| util::strip_tags(&v.to_string()));
        env.add_filter("xml_escape", |v: Value| util::escape_xml(&v.to_string()));
        env.add_filter("one_line", |v: Value| util::one_line(&v.to_string()));
        env.add_filter("truncate_words", |v: Value, n: usize, kwargs: Kwargs| -> Result<String, Error> {
            let end: Option<String> = kwargs.get("end")?;
            kwargs.assert_all_used()?;
            let text = v.to_string();
            let words: Vec<&str> = text.split_whitespace().collect();
            if words.len() <= n {
                return Ok(words.join(" "));
            }
            Ok(format!("{}{}", words[..n].join(" "), end.unwrap_or_else(|| "…".into())))
        });
        env.add_function("now", || util::format_date(jiff::Timestamp::now()));

        let site = serde_json::json!({
            "url": config.site.url,
            "title": config.site.title,
            "description": config.site.description,
            "language": config.site.language,
            "author": config.site.author,
            "extra": config.site.extra,
            "infer": config.build.infer,
            "search_index": config.search.index,
            "highlight_css": if config.highlight.enabled { config.highlight.css.as_str() } else { "" },
            "generator": format!("ombryt {}", env!("CARGO_PKG_VERSION")),
        });
        env.add_global("site", Value::from(Serde(site)));
        env.add_global("search", Value::from_dyn_object(search));
        Templates { env, loaded }
    }

    pub fn layout_of(&self, name: &str) -> Option<String> {
        self.loaded.lock().unwrap().get(name).cloned().flatten()
    }

    /// A page's markdown as its layout writes it, with what the layout shows from the page's data: `post.md` next to the
    /// layout `post.html`, with the page's own markdown as `content`. `None` without such a template.
    pub fn markdown(&self, layout: &str, body: &str, page: &Value) -> Result<Option<String>, Error> {
        let Some(stem) = layout.strip_suffix(".html") else { return Ok(None) };
        let template = match self.env.get_template(&format!("{stem}.md")) {
            Err(e) if e.kind() == ErrorKind::TemplateNotFound => return Ok(None),
            template => template?,
        };
        let extra = vec![("content", Value::from(body.trim()))];
        template.render(Value::from_object(Ctx { extra, page: page.clone() })).map(Some)
    }

    /// Renders `content` (already HTML or text) through `layout` and the layouts it names in turn.
    pub fn apply_layouts(&self, mut layout: Option<String>, mut content: String, ctx: &Ctx) -> Result<String, Error> {
        let mut depth = 0;
        while let Some(name) = layout {
            depth += 1;
            if depth > 16 {
                return Err(error(format!("layouts nest more than 16 deep (at {name}); is there a loop?")));
            }
            let tpl = self.env.get_template(&name)?;
            let mut extra = ctx.extra.clone();
            extra.retain(|(k, _)| *k != "content");
            extra.push(("content", Value::from_safe_string(content)));
            content = tpl.render(Value::from_object(Ctx { extra, page: ctx.page.clone() }))?;
            layout = self.layout_of(&name);
        }
        Ok(content)
    }
}

/// An error with the template's location and source excerpt, as MiniJinja's debug info gives it.
pub fn describe(err: &Error) -> String {
    let mut out = format!("{err:#}");
    let mut source = std::error::Error::source(err);
    while let Some(e) = source {
        out += &format!("\ncaused by: {e:#}");
        source = e.source();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_of_a_template() {
        let text = "{# {% extends 'no' %} #}{%- extends \"theme/a.html\" -%}\n{% block a %}{{ x }}{% block b %}{% endblock %}\
                    {%endblock%}{% raw %}{% block no %}{% endraw %}{%block c%}{% endblock c %}";
        assert_eq!(extends(text), Some("theme/a.html"));
        assert_eq!(blocks(text), [("a", true), ("b", false), ("c", true)]);
        assert_eq!(extends("{% extends name %}"), None);
        assert_eq!(extends("{% block"), None);
    }

    #[test]
    fn a_tree_of_pages() {
        let page = |title: &str, parent: &str, order: i64| {
            let url = format!("/{}/", title.to_lowercase());
            let data = serde_json::json!({"title": title, "parent": parent, "nav_order": order, "url": url});
            Entry::new(data.as_object().unwrap().clone())
        };
        let mut pages = vec![page("B", "", 2), page("A2", "A", 2), page("A", "", 1), page("A1", "A", 1)];
        pages.extend([page("Deep", "A1", 1), page("Deeper", "Deep", 1), page("", "", 0), page("Lost", "Nowhere", 1)]);
        let mut hidden = page("Hidden", "", 0);
        hidden.data.insert("nav_exclude".into(), true.into());
        pages.push(Entry::new(hidden.data));
        let mut env = Environment::new();
        env.set_undefined_behavior(UndefinedBehavior::Chainable);
        env.add_global("search", Value::from_dyn_object(Arc::new(Search::new(pages))));
        let render = |text: &str| {
            let tree = "{% set tree = search.tree('nav_exclude!=true', 'parent', 'title', 'nav_order title', 3) %}";
            env.render_str(&format!("{tree}{text}"), ()).unwrap()
        };
        // Each page is followed by those below it, for three levels. A page without a title is not in it.
        assert_eq!(render("{{ tree | map(attribute='title') | join(' ') }}"), "A A1 Deep A2 B");
        assert_eq!(render("{{ tree | length }} {{ tree[1].url }}"), "5 /a1/");
        assert_eq!(render("{{ tree.next('/deep/').title }} {{ tree.previous('/deep/').title }}"), "A2 A1");
        assert_eq!(render("{{ tree.previous('/a/').title }}|{{ tree.next('/b/').title }}"), "|");
        assert_eq!(render("{{ tree.next('/deeper/').title }}"), "");
        assert_eq!(render("{{ tree.find('title', 'A1').url }} {{ tree.find('title', 'Lost').url }}|"), "/a1/ |");
    }
}
