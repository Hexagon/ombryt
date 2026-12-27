//! A whole build: load, render markdown, expand taxonomies, render templates, post-process, write.

use crate::config::Config;
use crate::content::{self, Kind, Page};
use crate::links::{self, Targets};
use crate::markdown::Renderer;
use crate::output::{self, Extra, Processed};
use crate::query::quote;
use crate::render::{Ctx, Entry, Search, Templates, describe};
use crate::util::{json_str, slugify};
use anyhow::{Context, Result, bail};
use rayon::prelude::*;
use serde_json::{Map, Value as Json};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub drafts: bool,
    /// Add the live-reload script (for `ombryt serve`).
    pub live_reload: bool,
    /// Override the site URL (`serve` uses the local address).
    pub site_url: Option<String>,
}

#[derive(Debug, Default)]
pub struct Report {
    pub pages: usize,
    pub assets: usize,
    pub warnings: Vec<String>,
    /// What the pages could do better for search engines and screen readers. Never an error.
    pub recommendations: Vec<String>,
    pub elapsed: Duration,
}

/// Pages with `taxonomy:` in their data become one page for all terms and one page per term.
///
/// ```yaml
/// taxonomy:
///   key: tags            # the field to group by (default: tags)
///   query: post          # which pages count (default: all)
///   exclude: [post]      # values that get no page
///   url: /archive/{term}/
/// ```
///
/// Each page gets `terms` (`[{name, count, url}]`); the per-term pages also get `term` and `query`, a query for
/// the term's pages to give `search.pages()`.
///
/// Terms whose URLs clash (`C++` and `c` both slug to `c`) are reported in `warnings`, or fail the build under
/// `strict_links`; the first term keeps the page.
fn expand_taxonomies(pages: Vec<Page>, config: &Config, warnings: &mut Vec<String>) -> Result<Vec<Page>> {
    if !pages.iter().any(|p| p.data.contains_key("taxonomy")) {
        return Ok(pages);
    }
    let search = Search::new(pages.iter().map(|p| Entry::new(light(&p.data))).collect());
    let mut out = Vec::with_capacity(pages.len());
    for page in pages {
        let Some(tax) = page.data.get("taxonomy").and_then(Json::as_object).cloned() else {
            out.push(page);
            continue;
        };
        let key = tax.get("key").map(json_str).unwrap_or_else(|| "tags".into());
        let query = tax.get("query").map(json_str).unwrap_or_default();
        let exclude: Vec<String> =
            tax.get("exclude").and_then(Json::as_array).map(|a| a.iter().map(json_str).collect()).unwrap_or_default();
        let Some(pattern) = tax.get("url").and_then(Json::as_str).map(str::to_string) else {
            bail!("{}: taxonomy needs a url, such as /archive/{{term}}/", page.src);
        };
        if !pattern.contains("{term}") || !pattern.starts_with('/') {
            bail!("{}: taxonomy url {pattern:?} must start with / and contain {{term}}", page.src);
        }
        let mut terms: Vec<(String, usize, String)> = Vec::new();
        for (name, count) in search.values(&key, &query, &exclude) {
            let url = pattern.replace("{term}", &slugify(&name));
            if let Some((first, _, _)) = terms.iter().find(|(_, _, u)| *u == url) {
                let msg = format!("{}: taxonomy terms {first:?} and {name:?} both make {url}", page.src);
                if config.build.strict_links {
                    bail!("{msg}");
                }
                warnings.push(format!("{msg}; {name:?} gets no page"));
                continue;
            }
            terms.push((name, count, url));
        }
        let terms_json: Vec<Json> =
            terms.iter().map(|(n, c, u)| serde_json::json!({"name": n, "count": c, "url": u})).collect();
        for (name, _, url) in &terms {
            let mut p = page.clone();
            let q = if key == "tags" { quote(name) } else { format!("{key}={}", quote(name)) };
            let q = if query.is_empty() { q } else { format!("{query} {q}") };
            p.data.insert("term".into(), Json::String(name.clone()));
            p.data.insert("query".into(), Json::String(q));
            p.data.insert("terms".into(), Json::Array(terms_json.clone()));
            p.data.insert("url".into(), Json::String(url.clone()));
            for field in ["title", "description"] {
                if let Some(text) = tax.get(field).and_then(Json::as_str) {
                    p.data.insert(field.into(), Json::String(text.replace("{term}", name)));
                }
            }
            p.out = out_path(url);
            out.push(p);
        }
        let mut index = page;
        index.data.insert("terms".into(), Json::Array(terms_json));
        index.data.insert("query".into(), Json::String(query.clone()));
        out.push(index);
    }
    Ok(out)
}

/// Page data without the heavy fields, for searches made before rendering.
fn light(data: &Map<String, Json>) -> Map<String, Json> {
    let mut d = data.clone();
    d.remove("content");
    d.remove("source");
    d
}

fn out_path(url: &str) -> PathBuf {
    if url.ends_with('/') {
        PathBuf::from(url.trim_start_matches('/')).join("index.html")
    } else {
        PathBuf::from(url.trim_start_matches('/'))
    }
}

/// For JSON-LD and `llms.txt`, the pages above each page (title and URL, from the top), by its `parent_url` or
/// `parent` title.
fn trails(config: &Config, pages: &[Page]) -> HashMap<String, Vec<(String, String)>> {
    if !config.metas.json_ld && !config.llms.enabled {
        return HashMap::new();
    }
    let field = |p: &Page, key: &str| p.data.get(key).map(json_str).filter(|s| !s.is_empty());
    let mut by_url: HashMap<&str, &Page> = HashMap::new();
    let mut by_title: HashMap<String, &Page> = HashMap::new();
    for p in pages.iter().filter(|p| p.html) {
        by_url.entry(p.url()).or_insert(p);
        if let Some(title) = field(p, "title") {
            by_title.entry(title).or_insert(p);
        }
    }
    let up = |p: &Page| match field(p, "parent_url") {
        Some(url) => by_url.get(url.as_str()).copied(),
        None => field(p, "parent").and_then(|title| by_title.get(&title).copied()),
    };
    let mut out = HashMap::new();
    for p in pages.iter().filter(|p| p.html) {
        let mut trail = Vec::new();
        let mut at = up(p);
        // Parents in a circle are a mistake in the front matter; stop somewhere.
        while let Some(q) = at.filter(|q| trail.len() < 10 && q.url() != p.url()) {
            trail.push((field(q, "title").unwrap_or_default(), q.url().to_string()));
            at = up(q);
        }
        trail.reverse();
        out.insert(p.url().to_string(), trail);
    }
    out
}

/// Empties the output directory, refusing anything that looks like it is not one.
fn clean(config: &Config) -> Result<()> {
    let out = config.out_dir();
    let root = config.root.canonicalize().unwrap_or_else(|_| config.root.clone());
    if out.exists() {
        let canon = out.canonicalize()?;
        let src = config.src_dir().canonicalize().unwrap_or_default();
        if canon == root || canon == src || src.starts_with(&canon) || !canon.starts_with(&root) {
            bail!("refusing to empty {}: it is not an output directory inside the project", out.display());
        }
        for entry in std::fs::read_dir(&out)? {
            let path = entry?.path();
            if path.is_dir() { std::fs::remove_dir_all(&path)? } else { std::fs::remove_file(&path)? }
        }
    } else {
        std::fs::create_dir_all(&out)?;
    }
    Ok(())
}

fn render_page(tpl: &Templates, entry: &Entry, page: &Page) -> Result<String> {
    let ctx = Ctx { extra: Vec::new(), page: entry.value.clone() };
    let layout = page.data.get("layout").and_then(Json::as_str).map(str::to_string);
    let result = match page.kind {
        Kind::Markdown => {
            let content = page.data.get("content").and_then(Json::as_str).unwrap_or("").to_string();
            tpl.apply_layouts(layout, content, &ctx)
        }
        Kind::Template => tpl
            .env
            .get_template(&format!("page:{}", page.src))
            .and_then(|t| t.render(Value::from_object(Ctx { extra: Vec::new(), page: entry.value.clone() })))
            .and_then(|content| tpl.apply_layouts(layout, content, &ctx)),
    };
    result.map_err(|e| anyhow::anyhow!("{}: {}", page.src, describe(&e)))
}

use minijinja::Value;

/// The source file of a page, as a path from where ombryt runs.
fn source_path(config: &Config, page: &Page) -> String {
    let path = config.src_dir().join(&page.src);
    let path: PathBuf = path.components().filter(|c| !matches!(c, std::path::Component::CurDir)).collect();
    path.to_string_lossy().replace('\\', "/")
}

/// Recommendations for the finished pages, one for each kind however many pages it is about. Pages made for
/// directories without an index are left out: they have no file to change.
fn recommend(config: &Config, pages: &[Page], processed: &[Option<Processed>]) -> Vec<String> {
    let checked: Vec<(&Page, &output::Advice)> = pages
        .iter()
        .zip(processed)
        .filter(|(p, _)| !p.generated)
        .filter_map(|(p, x)| Some((p, &x.as_ref()?.advice)))
        .collect();
    let mut titles: HashMap<&str, HashSet<&str>> = HashMap::new();
    for (p, a) in &checked {
        if let Some(title) = a.title.as_deref().filter(|t| !t.is_empty()) {
            titles.entry(title).or_default().insert(p.url());
        }
    }
    let shared = |a: &output::Advice| a.title.as_deref().and_then(|t| titles.get(t)).is_some_and(|urls| urls.len() > 1);
    let mut out = Vec::new();
    let mut add = |has: &dyn Fn(&output::Advice) -> bool, one: &str, many: &str, fix: &str| {
        // A taxonomy makes many pages from one file.
        let files: BTreeSet<String> =
            checked.iter().filter(|(_, a)| has(a)).map(|(p, _)| source_path(config, p)).collect();
        if files.is_empty() {
            return;
        }
        let what = if files.len() == 1 { format!("1 page {one}") } else { format!("{} pages {many}", files.len()) };
        let named: Vec<&str> = files.iter().take(5).map(String::as_str).collect();
        let more = files.len() - named.len();
        let more = if more > 0 { format!(" and {more} more") } else { String::new() };
        out.push(format!("{what}: {}{more}; {fix}", named.join(", ")));
    };
    add(&|a| a.title.as_deref() == Some(""), "has no <title>", "have no <title>", "add one in the layout");
    add(&shared, "shares its <title> with another", "share a <title> with another", "give each its own title");
    add(
        &|a| a.no_description,
        "has no description of its own",
        "have no description of their own",
        "add description to the front matter",
    );
    add(
        &|a| a.no_author,
        "is an article without an author",
        "are articles without an author",
        "set author under [site] in ombryt.toml, or in the front matter",
    );
    add(
        &|a| a.no_alt,
        "has an image without alt",
        "have images without alt",
        "describe the image, or write alt=\"\" for a decoration",
    );
    out
}

/// Where a link of a page is in its source: the file, as a path from where ombryt runs, and the first line that has
/// the link or its `#fragment` (0 when none has, as for a link that a layout makes). `None` for a page without a file.
fn place(config: &Config, page: &Page, link: &str) -> Option<(String, usize)> {
    let path = config.src_dir().join(&page.src);
    let text = std::fs::read_to_string(&path).ok().filter(|_| !page.generated)?;
    let fragment = link.find('#').map(|i| &link[i..]).filter(|f| f.len() > 1);
    let line = |needle: &str| text.lines().position(|l| l.contains(needle)).map(|i| i + 1);
    let line = line(link).or_else(|| fragment.and_then(line)).unwrap_or(0);
    Some((source_path(config, page), line))
}

/// In GitHub Actions, a recommendation is also a notice on the run's page. It is about many files, so it is on none.
pub fn notice(message: &str) {
    if in_actions() {
        println!("::notice title=ombryt::{}", escape(message));
    }
}

fn in_actions() -> bool {
    std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true")
}

/// The text of a workflow command.
fn escape(s: &str) -> String {
    s.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A")
}

/// In GitHub Actions, a problem in a file of the repository is also shown at its line in the pull request.
fn annotate(level: &str, file: &str, line: usize, message: &str) {
    if in_actions()
        && let Ok(root) = Path::new(&std::env::var("GITHUB_WORKSPACE").unwrap_or_default()).canonicalize()
        && let Ok(path) = Path::new(file).canonicalize()
        && let Ok(path) = path.strip_prefix(root)
    {
        let file = escape(&path.to_string_lossy().replace('\\', "/")).replace(':', "%3A").replace(',', "%2C");
        let line = if line > 0 { format!(",line={line}") } else { String::new() };
        println!("::{level} file={file}{line}::{}", escape(message));
    }
}

pub fn build(config: &Config, opts: &Options) -> Result<Report> {
    let start = Instant::now();
    let mut config = config.clone();
    if let Some(url) = &opts.site_url {
        config.site.url = url.trim_end_matches('/').to_string();
    }
    if config.build.infer && config.build.repo_url.is_empty() {
        // Links to files outside of the folder work on GitHub, and need no setting to work here.
        config.build.repo_url = crate::fetch::repo_url(&config.src_dir()).unwrap_or_default();
    }
    let mut source = content::load(&config, opts.drafts || config.build.drafts)?;
    if let Some(base) = links::edit_base(&config) {
        for p in source.pages.iter_mut().filter(|p| !p.generated && !p.data.contains_key("edit_url")) {
            let url = format!("{}{}", base.trim_end_matches('/'), links::asset_url(&p.src));
            p.data.insert("edit_url".into(), Json::String(url));
        }
    }
    if config.build.git_dates {
        let src = config.src_dir().canonicalize()?;
        match crate::fetch::dates(&config.src_dir()) {
            Ok(dates) => {
                let undated =
                    |p: &&mut Page| p.kind == Kind::Markdown && !p.generated && !p.data.contains_key("updated");
                for p in source.pages.iter_mut().filter(undated) {
                    // The file that a symbolic link leads to is the one that changes.
                    let Ok(file) = src.join(&p.src).canonicalize() else { continue };
                    let Ok(rel) = file.strip_prefix(&src) else { continue };
                    let Some(time) = dates.get(&rel.to_string_lossy().replace('\\', "/")) else { continue };
                    let time = crate::util::format_date(*time);
                    // A page can be committed before the day it is dated.
                    if p.data.get("date").and_then(Json::as_str).is_none_or(|date| date < time.as_str()) {
                        p.data.insert("updated".into(), Json::String(time));
                    }
                }
            }
            Err(e) => source.warnings.push(format!(
                "the pages are not dated from git: {e:#}; fetch the whole history (fetch-depth: 0 for \
                 actions/checkout), or set git_dates = false under [build]"
            )),
        }
    }
    let md = Renderer::new(&config);

    // 1. Markdown bodies, in parallel. Their HTML and toc become page data, so listings and feeds can use them.
    let mut targets: Targets = source.pages.iter().map(|p| (p.src.clone(), p.url().to_string())).collect();
    targets.extend(source.assets.iter().map(|(_, to)| {
        let path = to.to_string_lossy().replace('\\', "/");
        let url = links::asset_url(&path);
        (path, url)
    }));
    targets.extend(source.dirs.iter().cloned());
    if config.build.infer
        && let Some(name) = config.src_dir().canonicalize()?.file_name()
    {
        // GitHub reads `/docs/usage.md` from the root of the repository.
        let name = name.to_string_lossy().into_owned();
        let rooted: Vec<_> = targets.iter().map(|(path, url)| (format!("/{name}/{path}"), url.clone())).collect();
        targets.extend(rooted);
    }
    let images: Option<links::Files> = config.markdown.image_sizes.then(|| {
        let name = |to: &PathBuf| to.to_string_lossy().replace('\\', "/");
        source.assets.iter().map(|(from, to)| (name(to), from.clone())).collect()
    });
    source.pages.par_iter_mut().filter(|p| p.kind == Kind::Markdown).try_for_each(|p| -> Result<()> {
        let r = md.render(&p.body);
        let html = links::rewrite(&config, &targets, images.as_ref(), &p.src, p.url(), &r.html)
            .with_context(|| format!("rewriting links in {}", p.src))?;
        p.data.insert("content".into(), Json::String(html));
        p.data.insert("toc".into(), serde_json::to_value(&r.toc).unwrap_or(Json::Null));
        Ok(())
    })?;

    if config.build.infer {
        crate::infer::apply(&mut config, &mut source);
    }
    let config = &config;
    let pages = source.pages;

    // 2. Taxonomy pages.
    let mut warnings = config.mistakes();
    warnings.append(&mut source.warnings);
    // A site that is built to be published needs its address, and the default is this computer's.
    if !opts.live_reload && opts.site_url.is_none() && config.is_local() {
        warnings.push(format!(
            "site.url is not set: the sitemap, feeds, llms.txt and link previews have addresses at {}, and pages have \
             no canonical link; set url under [site] in ombryt.toml, or build with --url",
            config.site.url
        ));
    }
    let unused = crate::render::check(config);
    if config.build.strict_links && !unused.is_empty() {
        bail!("{}", unused.join("\n  "));
    }
    warnings.extend(unused);
    let mut pages = expand_taxonomies(pages, config, &mut warnings)?;

    // 3. Templates, in parallel; every page sees every other through `search`.
    let entries: Vec<Entry> = pages.par_iter().map(|p| Entry::new(p.data.clone())).collect();
    let search = Arc::new(Search::new(entries));
    let mut tpl = Templates::new(config, md, search.clone());
    let mut added = HashSet::new();
    for p in pages.iter().filter(|p| p.kind == Kind::Template) {
        if added.insert(p.src.clone()) {
            tpl.env
                .add_template_owned(format!("page:{}", p.src), p.body.clone())
                .map_err(|e| anyhow::anyhow!("{}: {}", p.src, describe(&e)))?;
        }
    }
    let rendered: Vec<String> =
        pages.par_iter().zip(search.entries.par_iter()).map(|(p, e)| render_page(&tpl, e, p)).collect::<Result<_>>()?;
    // The markdown of pages whose layout shows more than their text, for `llms.txt` and the search index.
    let mut written: HashMap<String, String> = HashMap::new();
    for (p, e) in pages.iter_mut().zip(search.entries.iter()).filter(|(p, _)| p.kind == Kind::Markdown && p.html) {
        let Some(layout) = p.data.get("layout").and_then(Json::as_str) else { continue };
        let text = tpl.markdown(layout, &p.body, &e.value);
        if let Some(text) = text.map_err(|e| anyhow::anyhow!("{}: {}", p.src, describe(&e)))? {
            written.insert(p.url().to_string(), text.clone());
            p.body = text;
        }
    }

    // 4. Static files, then post-processing (which may inline them), then writing.
    clean(config)?;
    let out = config.out_dir();
    source.assets.par_iter().try_for_each(|(from, to)| -> Result<()> {
        let dest = out.join(to);
        if let Some(dir) = dest.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::copy(from, &dest).with_context(|| format!("copying {}", from.display()))?;
        Ok(())
    })?;
    let mut files: HashSet<String> =
        source.assets.iter().map(|(_, to)| to.to_string_lossy().replace('\\', "/")).collect();
    // Theme assets, where the project has no file of its own.
    if let Some(theme) = &config.theme {
        let pages_out: HashSet<String> = pages.iter().map(|p| p.out.to_string_lossy().replace('\\', "/")).collect();
        for (rel, bytes) in theme.assets()? {
            if !files.contains(&rel) && !pages_out.contains(&rel) {
                output::write(&out, &rel, &bytes)?;
                files.insert(rel);
            }
        }
    }

    let hl = &config.highlight;
    if hl.enabled && !hl.css.is_empty() {
        let rel = hl.css.trim_start_matches('/').to_string();
        if files.contains(&rel) {
            bail!("{} is both a source file and the generated highlight stylesheet; set highlight.css", hl.css);
        }
        let css = crate::highlight::css(&hl.prefix, &hl.theme, hl.light_theme.as_deref(), &hl.light_selector)?;
        output::write(&out, &rel, css.as_bytes())?;
        files.insert(rel);
    }

    // Every file the site will have, known before any page is processed: links are resolved against them.
    files.extend(pages.iter().map(|p| p.out.to_string_lossy().replace('\\', "/")));
    let made = config.feeds.iter().flat_map(|f| [&f.rss, &f.atom, &f.json]).flatten().chain([&config.search.index]);
    let made: Vec<String> = made.map(|p| p.trim_start_matches('/').to_string()).filter(|p| !p.is_empty()).collect();
    let own_sitemap = files.contains("sitemap.xml");
    files.extend(made);
    if config.sitemap.enabled {
        files.insert("sitemap.xml".into());
    }

    let trails = trails(config, &pages);
    let with_md = crate::llms::pages(config, &search, &pages, &files);
    let mut texts =
        if with_md.is_empty() { Vec::new() } else { crate::llms::files(config, &targets, &with_md, &pages, &trails) };
    // Crawlers read robots.txt at the root of a domain only.
    if config.base().is_empty() && !config.is_local() {
        let sitemap =
            if config.sitemap.enabled || own_sitemap { config.absolute("/sitemap.xml") } else { String::new() };
        let sitemap = if sitemap.is_empty() { sitemap } else { format!("\nSitemap: {sitemap}\n") };
        texts.push(("robots.txt".into(), format!("User-agent: *\nAllow: /\n{sitemap}")));
    }
    if config.metas.humans {
        texts.push(("humans.txt".into(), output::humans(config)));
    }
    texts.retain(|(path, _)| !files.contains(path));
    files.extend(texts.iter().map(|(path, _)| path.clone()));
    let with_md: HashSet<&str> = with_md.iter().map(|p| p.url()).collect();

    // Old addresses of pages (`aliases`): a small page at each that leads to where the page is now.
    let mut redirects: Vec<(String, String)> = Vec::new();
    for p in pages.iter().filter(|p| p.html) {
        let aliases = match p.data.get("aliases") {
            Some(Json::Array(list)) => list.iter().map(json_str).collect(),
            Some(Json::String(one)) => vec![one.clone()],
            _ => Vec::new(),
        };
        for alias in aliases {
            let last = alias.rsplit('/').next().unwrap_or("");
            let path =
                if last.contains('.') { alias.clone() } else { format!("{}/index.html", alias.trim_end_matches('/')) };
            let path = path.trim_start_matches('/').to_string();
            let problem = if !alias.starts_with('/') {
                "must start with /"
            } else if files.contains(&path) {
                "is already a page, a file or the alias of another page"
            } else {
                files.insert(path.clone());
                redirects.push((path, output::redirect(config, &p.data)));
                continue;
            };
            if config.build.strict_links {
                bail!("{}: the alias {alias} {problem}", p.src);
            }
            warnings.push(format!("{}: the alias {alias} {problem}; it is left out", p.src));
        }
    }

    let mut processed: Vec<Option<Processed>> = pages
        .par_iter()
        .zip(rendered.par_iter())
        .map(|(p, html)| -> Result<Option<Processed>> {
            if !p.html {
                return Ok(None);
            }
            let extra = Extra {
                head: if with_md.contains(p.url()) { crate::llms::alternate(config, p) } else { String::new() },
                trail: trails.get(p.url()).cloned().unwrap_or_default(),
            };
            output::process_html(config, &p.data, &files, &extra, html, opts.live_reload)
                .map(Some)
                .with_context(|| format!("post-processing {}", p.src))
        })
        .collect::<Result<_>>()?;
    if config.build.infer {
        let outs: Vec<String> = pages.iter().map(|p| p.out.to_string_lossy().replace('\\', "/")).collect();
        let places: Vec<(&str, &str)> = pages.iter().zip(&outs).map(|(p, out)| (p.url(), out.as_str())).collect();
        output::fold_fragments(config, &places, &mut processed, &files);
    }
    pages.par_iter().zip(rendered.par_iter()).zip(processed.par_iter()).try_for_each(|((p, html), proc)| {
        let body = proc.as_ref().map(|x| x.html.as_str()).unwrap_or(html);
        output::write(&out, &p.out.to_string_lossy(), body.as_bytes())
    })?;

    // 5. Site-wide files.
    for (path, text) in &texts {
        output::write(&out, path, text.as_bytes())?;
    }
    for (path, html) in &redirects {
        output::write(&out, path, html.as_bytes())?;
    }
    for feed in &config.feeds {
        for (path, text) in output::feeds(config, feed, &search) {
            output::write(&out, &path, text.as_bytes())?;
        }
    }
    if !config.search.index.is_empty() {
        let urls: HashSet<String> = pages
            .iter()
            .filter(|p| p.html)
            .filter_map(|p| p.data.get("url").and_then(Json::as_str))
            .map(String::from)
            .collect();
        let path = config.search.index.trim_start_matches('/').to_string();
        output::write(&out, &path, output::search_index(config, &search, &urls, &written).as_bytes())?;
    }
    if config.sitemap.enabled && !own_sitemap {
        let html: Vec<&Map<String, Json>> = pages.iter().filter(|p| p.html).map(|p| &p.data).collect();
        output::write(&out, "sitemap.xml", output::sitemap(config, &html).as_bytes())?;
    }

    // 6. Recommendations and links.
    let recommendations = recommend(config, &pages, &processed);
    let mut ids: HashMap<String, HashSet<String>> = HashMap::new();
    let mut page_links: Vec<(String, Vec<String>)> = Vec::new();
    for (p, proc) in pages.iter().zip(processed) {
        if let Some(proc) = proc {
            let url = p.url().to_string();
            ids.insert(p.out.to_string_lossy().replace('\\', "/"), proc.ids);
            page_links.push((url, proc.links));
        }
    }
    // Each with the file it is in, and the line where that can be found.
    let by_url: HashMap<&str, &Page> = pages.iter().map(|p| (p.url(), p)).collect();
    let mut found: Vec<(String, usize, String)> = output::check_links(config, &page_links, &files, &ids)
        .into_iter()
        .map(|b| {
            let (file, line) =
                by_url.get(b.page.as_str()).and_then(|p| place(config, p, &b.link)).unwrap_or((b.page, 0));
            (file, line, b.what)
        })
        .collect();
    found.sort();
    found.dedup();
    let count = found.len();
    let level = if config.build.strict_links { "error" } else { "warning" };
    let mut broken: Vec<String> = Vec::new();
    for (file, line, what) in &found {
        annotate(level, file, *line, what);
        broken.push(if *line > 0 { format!("{file}:{line}: {what}") } else { format!("{file}: {what}") });
    }
    if !broken.is_empty() && config.build.repo_url.is_empty() {
        let src = |url: &str| by_url.get(url).map_or("", |p| p.src.as_str());
        let leaves =
            |url: &str, link: &String| link.starts_with("..") && links::outside(config, src(url), link).is_some();
        if page_links.iter().any(|(url, links)| links.iter().any(|l| leaves(url, l))) {
            broken.push("some of these links lead to other files in the repository; set build.repo_url".into());
        }
    }
    if config.build.strict_links && !broken.is_empty() {
        bail!("{} broken links:\n  {}", count, broken.join("\n  "));
    }
    warnings.extend(broken);

    crate::highlight::sweep();
    Ok(Report { pages: pages.len(), assets: source.assets.len(), warnings, recommendations, elapsed: start.elapsed() })
}

/// The directories and files a build reads, for the watcher.
pub fn watched(config: &Config) -> Vec<PathBuf> {
    let mut paths = vec![config.src_dir()];
    let file = config.root.join(crate::config::FILE_NAME);
    if file.exists() {
        paths.push(file);
    }
    if let Some(dir) = config.theme.as_ref().and_then(|t| t.dir()) {
        paths.push(dir.to_path_buf());
    }
    paths
}
