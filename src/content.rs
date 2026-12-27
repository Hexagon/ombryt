//! Reads the source tree: pages (markdown and templates), the data cascade (`_data.*` files, then front matter)
//! and the static files that are copied as they are.

use crate::config::Config;
use crate::util::{self, merge, normalize_tags, slugify, split_date_prefix};
use anyhow::{Context, Result, bail};
use serde_json::{Map, Value as Json};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Markdown,
    /// A MiniJinja template that is a page itself (`index.jinja`, `feed.xml.jinja`).
    Template,
}

#[derive(Debug, Clone)]
pub struct Page {
    /// Path relative to the source directory, with `/` separators.
    pub src: String,
    pub kind: Kind,
    /// The source without its front matter.
    pub body: String,
    /// Front matter merged over the data cascade, plus the fields ombryt sets (`url`, `date`, …).
    pub data: Map<String, Json>,
    /// Where the page is written, relative to the output directory.
    pub out: PathBuf,
    /// Whether the output is HTML (and so gets a layout's post-processing, metas and link checks).
    pub html: bool,
    /// An index page made for a directory without one (`build.infer`).
    pub generated: bool,
}

impl Page {
    pub fn url(&self) -> &str {
        self.data.get("url").and_then(Json::as_str).unwrap_or("/")
    }
}

#[derive(Debug, Default)]
pub struct Source {
    pub pages: Vec<Page>,
    /// Static files: (absolute source path, path relative to the output directory).
    pub assets: Vec<(PathBuf, PathBuf)>,
    /// Files that were skipped.
    pub warnings: Vec<String>,
    /// With `build.infer`: directories (relative to the source directory) and the URLs of their index pages.
    pub dirs: Vec<(String, String)>,
}

/// Splits `---` YAML or `+++` TOML front matter off a source file.
pub fn front_matter(text: &str, file: &str) -> Result<(Map<String, Json>, String)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (fence, toml) in [("---", false), ("+++", true)] {
        let Some(rest) = text.strip_prefix(fence) else { continue };
        let Some(rest) = rest.strip_prefix('\n').or_else(|| rest.strip_prefix("\r\n")) else { continue };
        // The closing fence is on a line of its own (or the front matter is empty).
        let (head, body) = if let Some(body) = rest.strip_prefix(fence) {
            ("", body)
        } else {
            let needle = format!("\n{fence}");
            let Some(end) = rest.find(&needle) else { bail!("{file}: front matter is not closed with {fence}") };
            (&rest[..end], &rest[end + needle.len()..])
        };
        // The rest of the fence line, then any blank lines.
        let body = body.trim_start_matches([' ', '\t']).trim_start_matches(['\r', '\n']);
        let data = parse_data(head, if toml { "toml" } else { "yaml" }, file)?;
        return Ok((data, body.to_string()));
    }
    Ok((Map::new(), text.to_string()))
}

pub fn parse_data(text: &str, format: &str, file: &str) -> Result<Map<String, Json>> {
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    let value: Json = match format {
        "json" => serde_json::from_str(text).with_context(|| format!("parsing {file}"))?,
        "toml" => toml::from_str(text).with_context(|| format!("parsing {file}"))?,
        _ => serde_yaml_ng::from_str(text).with_context(|| format!("parsing {file}"))?,
    };
    match value {
        Json::Object(map) => Ok(map),
        Json::Null => Ok(Map::new()),
        _ => bail!("{file}: data must be a mapping"),
    }
}

const DATA_FILES: [(&str, &str); 4] =
    [("_data.json", "json"), ("_data.yaml", "yaml"), ("_data.yml", "yaml"), ("_data.toml", "toml")];

fn dir_data(dir: &Path, rel: &str) -> Result<Map<String, Json>> {
    let mut data = Map::new();
    for (name, format) in DATA_FILES {
        let path = dir.join(name);
        if path.exists() {
            let text = std::fs::read_to_string(&path)?;
            let mut d = parse_data(&text, format, &format!("{rel}{name}"))?;
            normalize_tags(&mut d);
            merge(&mut data, &d);
        }
    }
    Ok(data)
}

fn rel_string(path: &Path) -> String {
    path.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

pub fn load(config: &Config, drafts: bool) -> Result<Source> {
    let src = config.src_dir();
    if !src.is_dir() {
        let hint = if config.root.join("docs").is_dir() {
            "; for the docs in docs/, run `ombryt serve docs`"
        } else if crate::config::has_pages(&config.root, 8) {
            "; the markdown here is in subfolders of a repository: name the folder to build, as in `ombryt serve <folder>`"
        } else {
            "; a folder with .md files works without one"
        };
        bail!("source directory {} does not exist{hint}", src.display());
    }
    let templates = config.templates_dir();
    let mut source = Source::default();
    let mut cascade: HashMap<PathBuf, Map<String, Json>> = HashMap::new();
    let mut root_data = config.theme.as_ref().map(|t| t.data()).transpose()?.unwrap_or_default();
    merge(&mut root_data, &dir_data(&src, "")?);
    cascade.insert(src.clone(), root_data);

    let plain = |p: &String| p.trim_matches('/').to_string();
    let include: Vec<String> = config.build.include.iter().map(plain).collect();
    for path in include.iter().filter(|p| !src.join(p).exists()) {
        source.warnings.push(format!("build.include: {path} does not exist"));
    }
    // Hosts look for these, so leaving them out without a word is a trap.
    for name in [".well-known", "_redirects", "_headers", ".nojekyll"] {
        let known = include
            .iter()
            .chain(&config.build.ignore.iter().map(plain).collect::<Vec<_>>())
            .any(|p| p.split('/').next() == Some(name));
        if !known && src.join(name).exists() {
            source.warnings.push(format!(
                "{name}: skipped, as its name starts with {:?}; add it to build.include to copy it, or to build.ignore",
                &name[..1]
            ));
        }
    }

    let within = |a: &str, b: &str| a == b || a.strip_prefix(b).is_some_and(|rest| rest.starts_with('/'));
    // Entries of build.ignore that match only the start of a name, each with the first path it does that for.
    let mut loose: Vec<(&String, String)> = Vec::new();
    let walker = walkdir::WalkDir::new(&src).sort_by_file_name().into_iter().filter_entry(|e| {
        let name = e.file_name().to_string_lossy();
        // When the source is the project itself, its config, theme and output are in there too.
        let own = e.path() == templates
            || e.path() == config.out_dir()
            || e.path() == config.root.join(crate::config::FILE_NAME)
            || config.theme.as_ref().and_then(|t| t.dir()).is_some_and(|d| e.path() == d)
            || config.build.infer && name == "node_modules";
        // Included: the path itself, what is in it, and the directories on the way to it.
        let included = || {
            let rel = rel_string(e.path().strip_prefix(&src).unwrap_or(e.path()));
            include.iter().any(|i| within(&rel, i) || within(i, &rel))
        };
        e.depth() == 0 || !own && (!name.starts_with(['.', '_']) || included())
    });
    for entry in walker {
        let entry = entry?;
        let path = entry.path();
        let rel = path.strip_prefix(&src).unwrap();
        let rel_str = rel_string(rel);
        if entry.depth() == 0 {
            continue;
        }
        let ignored = |i: &&String| rel_str.starts_with(i.trim_start_matches('/'));
        if let Some(first) = config.build.ignore.iter().find(ignored) {
            // Before 1.0, `draft` also leaves out `drafting.md`. Say so, as that will change.
            let whole = |i: &String| within(&rel_str, &plain(i));
            if !config.build.ignore.iter().any(whole) && !loose.iter().any(|(i, _)| *i == first) {
                loose.push((first, rel_str));
            }
            continue;
        }
        // Links to files are read as the file. Links to directories are not followed: they can go round in circles.
        if entry.file_type().is_symlink() && !path.is_file() {
            let what = if path.is_dir() { "a directory" } else { "a missing file" };
            source.warnings.push(format!("{rel_str}: skipped, a symbolic link to {what}"));
            continue;
        }
        let parent = path.parent().unwrap().to_path_buf();
        if entry.file_type().is_dir() {
            let mut data = cascade.get(&parent).cloned().unwrap_or_default();
            merge(&mut data, &dir_data(path, &format!("{rel_str}/"))?);
            cascade.insert(path.to_path_buf(), data);
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let kind = if name.ends_with(".md") {
            Kind::Markdown
        } else if name.ends_with(".jinja") {
            Kind::Template
        } else {
            source.assets.push((path.to_path_buf(), rel.to_path_buf()));
            continue;
        };
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {rel_str}"))?;
        let (mut front, body) = front_matter(&text, &rel_str)?;
        normalize_tags(&mut front);
        let mut data = cascade.get(&parent).cloned().unwrap_or_default();
        merge(&mut data, &front);
        if !drafts && data.get("draft").and_then(Json::as_bool) == Some(true) {
            continue;
        }
        // GitHub shows a directory's README; on the site it is the index page.
        let readme = config.build.infer
            && name.eq_ignore_ascii_case("readme.md")
            && !["index.md", "index.jinja", "index.html"].iter().any(|n| parent.join(n).exists());
        let named = if readme { rel.with_file_name("index.md") } else { rel.to_path_buf() };
        source.pages.push(make_page(config, &named, &rel_str, kind, body, data)?);
    }
    for (entry, path) in loose {
        source.warnings.push(format!(
            "build.ignore: {entry:?} also leaves out {path}, whose name only starts with it; from 1.0 it will not, so add \
             {path:?} to build.ignore if it is to be left out"
        ));
    }
    if config.build.infer {
        add_indexes(config, &src, &cascade, &mut source)?;
    }

    let mut seen: HashMap<PathBuf, String> = HashMap::new();
    for page in &source.pages {
        if let Some(other) = seen.insert(page.out.clone(), page.src.clone()) {
            bail!("{} and {} are both written to {}", other, page.src, page.out.display());
        }
    }
    Ok(source)
}

/// Lists the directories that have pages, and makes an index page for those without one.
fn add_indexes(
    config: &Config,
    src: &Path,
    cascade: &HashMap<PathBuf, Map<String, Json>>,
    source: &mut Source,
) -> Result<()> {
    let mut dirs = BTreeSet::new();
    for page in source.pages.iter().filter(|p| p.html) {
        dirs.extend(Path::new(&page.src).ancestors().skip(1).map(Path::to_path_buf));
    }
    let mut taken: HashSet<PathBuf> = source.pages.iter().map(|p| p.out.clone()).collect();
    taken.extend(source.assets.iter().map(|(_, to)| to.clone()));
    for dir in dirs {
        let rel = dir.join("index.md");
        let data = cascade.get(&src.join(&dir)).or_else(|| cascade.get(src)).cloned().unwrap_or_default();
        let mut page = make_page(config, &rel, &rel_string(&rel), Kind::Markdown, String::new(), data)?;
        source.dirs.push((rel_string(&dir), page.url().to_string()));
        if taken.insert(page.out.clone()) {
            page.generated = true;
            source.pages.push(page);
        }
    }
    Ok(())
}

fn make_page(
    config: &Config,
    rel: &Path,
    rel_str: &str,
    kind: Kind,
    body: String,
    mut data: Map<String, Json>,
) -> Result<Page> {
    let file = rel.file_name().unwrap().to_string_lossy();
    let stem = match kind {
        Kind::Markdown => file.trim_end_matches(".md").to_string(),
        Kind::Template => file.trim_end_matches(".jinja").to_string(),
    };
    // `feed.xml.jinja` writes `feed.xml`; `about.jinja` and `about.html.jinja` write `about/index.html`.
    let (stem, ext) = match stem.rsplit_once('.') {
        Some((s, e)) if kind == Kind::Template && e != "html" => (s.to_string(), Some(e.to_string())),
        Some((s, "html")) => (s.to_string(), None),
        _ => (stem, None),
    };
    let (file_date, stem) = split_date_prefix(&stem);

    // Dates: front matter first, then the file name. Stored as RFC 3339 UTC.
    for key in ["date", "updated"] {
        if let Some(value) = data.get(key) {
            let text = util::json_str(value);
            let ts = util::parse_date(&text).with_context(|| format!("{rel_str}: can not read {key} {text:?}"))?;
            data.insert(key.into(), Json::String(util::format_date(ts)));
        }
    }
    if !data.contains_key("date")
        && let Some(d) = file_date
    {
        data.insert("date".into(), Json::String(util::format_date(util::date_from_civil(d))));
    }

    let dirs: Vec<String> = rel
        .parent()
        .map(|p| p.components().map(|c| slugify(&c.as_os_str().to_string_lossy())).collect())
        .unwrap_or_default();
    let url = match data.get("url").and_then(Json::as_str) {
        Some(u) if u.starts_with('/') => u.to_string(),
        Some(u) => bail!("{rel_str}: url {u:?} must start with /"),
        None => {
            let mut parts = dirs.clone();
            let slug = slugify(stem);
            match &ext {
                Some(ext) => parts.push(format!("{stem}.{ext}")),
                None if slug == "index" => {}
                None => parts.push(slug),
            }
            let joined = parts.join("/");
            match ext {
                Some(_) => format!("/{joined}"),
                None if joined.is_empty() => "/".to_string(),
                None => format!("/{joined}/"),
            }
        }
    };
    let out = if url.ends_with('/') {
        PathBuf::from(url.trim_start_matches('/')).join("index.html")
    } else {
        PathBuf::from(url.trim_start_matches('/'))
    };
    let html = out.extension().is_some_and(|e| e == "html" || e == "htm");
    data.insert("url".into(), Json::String(url));
    data.insert("src".into(), Json::String(rel_str.to_string()));
    data.insert("slug".into(), Json::String(slugify(stem)));
    if kind == Kind::Markdown {
        let words = crate::markdown::word_count(&body);
        let minutes = words.div_ceil(config.build.words_per_minute.max(1));
        data.insert("reading".into(), serde_json::json!({"words": words, "minutes": minutes.max(1)}));
        data.insert("source".into(), Json::String(body.trim().to_string()));
    }
    Ok(Page { src: rel_str.to_string(), kind, body, data, out, html, generated: false })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yaml_front_matter() {
        let (data, body) = front_matter("---\ntitle: Hi\ntags: [a]\n---\n\nBody\n", "x.md").unwrap();
        assert_eq!(data["title"], "Hi");
        assert_eq!(body, "Body\n");
    }

    #[test]
    fn toml_front_matter() {
        let (data, body) = front_matter("+++\ntitle = \"Hi\"\n+++\nBody", "x.md").unwrap();
        assert_eq!(data["title"], "Hi");
        assert_eq!(body, "Body");
    }

    #[test]
    fn no_front_matter() {
        let (data, body) = front_matter("# Just text\n---\n", "x.md").unwrap();
        assert!(data.is_empty());
        assert_eq!(body, "# Just text\n---\n");
    }

    #[test]
    fn unclosed() {
        assert!(front_matter("---\ntitle: x\n", "x.md").is_err());
    }
}
