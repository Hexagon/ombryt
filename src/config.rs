//! `ombryt.toml`: the site's configuration. Every field has a default, so an empty file is a valid config.

use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = "ombryt.toml";

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub site: Site,
    pub build: Build,
    pub markdown: Markdown,
    pub highlight: Highlight,
    pub feeds: Vec<Feed>,
    pub sitemap: Sitemap,
    pub metas: Metas,
    pub search: SearchIndex,
    pub llms: Llms,
    /// Directory the config was loaded from; paths in the config are relative to it.
    #[serde(skip)]
    pub root: PathBuf,
    /// The theme named by `build.theme`, if any.
    #[serde(skip)]
    pub theme: Option<crate::theme::Theme>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Site {
    /// The public URL, e.g. `https://example.com`. Used for absolute links, feeds and the sitemap.
    pub url: String,
    pub title: String,
    pub description: String,
    pub language: String,
    pub author: Option<Author>,
    /// Anything else, available to templates as `site.extra`.
    pub extra: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Author {
    pub name: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    /// Keys that mean nothing. A warning, and from 1.0 an error as for other settings.
    #[serde(flatten, skip_serializing)]
    pub unknown: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Build {
    /// Source directory.
    pub src: PathBuf,
    /// Output directory. Emptied before every build.
    pub out: PathBuf,
    /// Template directory, relative to `src`. Never copied to the output.
    pub templates: String,
    /// Glob-free path prefixes (relative to `src`) that are neither pages nor copied.
    pub ignore: Vec<String>,
    /// Files and directories (relative to `src`) to use although their names start with `.` or `_`.
    pub include: Vec<String>,
    /// Where the repository's files can be read (`https://github.com/you/project/blob/main`), for links out of `src`.
    pub repo_url: String,
    /// Pages with `draft: true` are left out unless this is set (or `--drafts` is given).
    pub drafts: bool,
    /// Fail the build on broken internal links instead of warning.
    pub strict_links: bool,
    /// Words per minute for `reading.minutes`.
    pub words_per_minute: usize,
    /// A built-in theme (`docs`), one in a git repository (`github:owner/repo@v1.0.0`), or a theme directory, relative
    /// to the project.
    pub theme: Option<String>,
    /// Work out index pages, titles and the navigation from plain markdown files. See `infer.rs`.
    pub infer: bool,
    /// Give markdown pages without `updated` the date of the last commit that changed them. See `fetch::dates`.
    pub git_dates: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Markdown {
    pub smart_punctuation: bool,
    /// Heading levels that get an entry in `toc`.
    pub toc_levels: Vec<u8>,
    /// Add a `<a class="anchor">` link to headings with an id.
    pub heading_anchors: bool,
    /// Give images in markdown that are files of the site their `width` and `height`, and load all but a page's first
    /// when they are near. See `image.rs`.
    pub image_sizes: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Highlight {
    pub enabled: bool,
    /// CSS class prefix for highlighted tokens.
    pub prefix: String,
    /// Where the generated stylesheet goes in the output, or empty for none.
    pub css: String,
    /// Theme for the default (dark) stylesheet. See `ombryt themes`.
    pub theme: String,
    /// Optional second theme, scoped under `light_selector`.
    pub light_theme: Option<String>,
    pub light_selector: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Feed {
    /// Query selecting the pages, same syntax as `search.pages()`.
    pub query: String,
    pub limit: usize,
    pub rss: Option<String>,
    pub atom: Option<String>,
    pub json: Option<String>,
    /// What goes in the item body: `full` (the rendered page body), `intro` (the `intro` field, as markdown) or `none`.
    pub content: String,
    /// Tags left out of the items' categories.
    pub exclude_tags: Vec<String>,
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sitemap {
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Metas {
    /// Inject description, Open Graph and Twitter meta tags into every HTML page's `<head>`.
    pub enabled: bool,
    /// Default share image (absolute or site-relative URL).
    pub image: Option<String>,
    pub twitter: Option<String>,
    pub generator: bool,
    /// Describe the pages to search engines as schema.org JSON-LD, unless a page has its own.
    pub json_ld: bool,
    /// Write a `/humans.txt` (humanstxt.org) that says who made the site.
    pub humans: bool,
}

/// Markdown versions of the pages, `/llms.txt` and `/llms-full.txt`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Llms {
    pub enabled: bool,
    /// Which pages, as a query. Pages with `llms: false` or `sitemap: false` are always left out.
    pub query: String,
    /// What the site is about, for `llms.txt`; the site's description if empty.
    pub description: String,
}

/// A JSON index of the pages for client-side search (MiniSearch, Fuse.js, Lunr, FlexSearch, …).
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SearchIndex {
    /// Output path, e.g. `/search.json`. Empty (the default) for no index.
    pub index: String,
    /// Which pages, as a query. Pages with `search: false` and taxonomy pages are always left out.
    pub query: String,
    /// Include the body text of markdown pages.
    pub text: bool,
    /// Cut each page's text to this many characters (0: no limit).
    pub max_text: usize,
}

impl Default for SearchIndex {
    fn default() -> Self {
        SearchIndex { index: String::new(), query: String::new(), text: true, max_text: 0 }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            site: Site::default(),
            build: Build::default(),
            markdown: Markdown::default(),
            highlight: Highlight::default(),
            feeds: Vec::new(),
            sitemap: Sitemap::default(),
            metas: Metas::default(),
            search: SearchIndex::default(),
            llms: Llms::default(),
            root: PathBuf::from("."),
            theme: None,
        }
    }
}

impl Default for Site {
    fn default() -> Self {
        Site {
            url: "http://localhost:8000".into(),
            title: String::new(),
            description: String::new(),
            language: "en".into(),
            author: None,
            extra: serde_json::Value::Object(Default::default()),
        }
    }
}

impl Default for Build {
    fn default() -> Self {
        Build {
            src: "src".into(),
            out: "_site".into(),
            templates: "_includes".into(),
            ignore: Vec::new(),
            include: Vec::new(),
            repo_url: String::new(),
            drafts: false,
            strict_links: false,
            words_per_minute: 275,
            theme: None,
            infer: false,
            git_dates: false,
        }
    }
}

impl Default for Markdown {
    fn default() -> Self {
        Markdown { smart_punctuation: false, toc_levels: vec![2, 3], heading_anchors: false, image_sizes: false }
    }
}

impl Default for Highlight {
    fn default() -> Self {
        Highlight {
            enabled: true,
            prefix: "hl-".into(),
            css: "/css/highlight.css".into(),
            theme: "base16-ocean.dark".into(),
            light_theme: None,
            light_selector: "[data-theme=light]".into(),
        }
    }
}

impl Default for Feed {
    fn default() -> Self {
        Feed {
            query: "post".into(),
            limit: 20,
            rss: Some("/feed.rss".into()),
            atom: None,
            json: Some("/feed.json".into()),
            content: "intro".into(),
            exclude_tags: Vec::new(),
            title: None,
            description: None,
        }
    }
}

impl Default for Sitemap {
    fn default() -> Self {
        Sitemap { enabled: true }
    }
}

impl Default for Metas {
    fn default() -> Self {
        Metas { enabled: true, image: None, twitter: None, generator: true, json_ld: false, humans: false }
    }
}

pub fn merge_toml(base: &mut toml::Table, over: toml::Table) {
    for (key, value) in over {
        match (base.get_mut(&key), value) {
            (Some(toml::Value::Table(b)), toml::Value::Table(o)) => merge_toml(b, o),
            (_, v) => {
                base.insert(key, v);
            }
        }
    }
}

/// Whether `dir` is a folder of markdown to build as it is: no `src/` and none configured, but markdown files, in it
/// or further down. Not the root of a repository that has its docs in `docs/` or has markdown only in subfolders,
/// where all of the repository would be published.
fn plain_folder(dir: &Path, table: &toml::Table) -> bool {
    if table.get("build").is_some_and(|b| b.get("src").is_some()) {
        return false;
    }
    let name = dir.canonicalize().ok().and_then(|d| d.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()));
    let docs = matches!(name.as_deref(), Some("docs" | "doc" | "documentation"));
    // Some docs folders have a `src/` with other things, such as scripts.
    let src = dir.join("src");
    if src.is_dir() && (!docs || has_pages(&src, 8) || src.join("_includes").is_dir()) {
        return false;
    }
    let repository = dir.join(".git").exists();
    if repository && dir.join("docs").is_dir() {
        return false;
    }
    has_pages(dir, if docs || !repository { 8 } else { 1 })
}

pub fn has_pages(dir: &Path, depth: usize) -> bool {
    let hidden = |e: &walkdir::DirEntry| {
        let name = e.file_name().to_string_lossy();
        e.depth() > 0 && (name.starts_with(['.', '_']) || name == "node_modules")
    };
    let mut files = walkdir::WalkDir::new(dir).max_depth(depth).into_iter().filter_entry(|e| !hidden(e)).flatten();
    files.any(|e| e.path().is_file() && e.path().extension().is_some_and(|x| x == "md" || x == "jinja"))
}

impl Config {
    /// Loads `ombryt.toml` from `dir`, or the defaults if there is none. For a plain folder of markdown the defaults
    /// are the folder itself as the source, the docs theme and `infer`.
    pub fn load(dir: &Path) -> Result<Config> {
        let path = dir.join(FILE_NAME);
        let mut table: toml::Table = if path.exists() {
            let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?
        } else {
            toml::Table::new()
        };
        if plain_folder(dir, &table) {
            let mut base: toml::Table = toml::from_str("[build]\nsrc = \".\"\ntheme = \"docs\"\ninfer = true")?;
            merge_toml(&mut base, table);
            table = base;
        }
        // A theme's settings go under the project's.
        let theme_name = table.get("build").and_then(|b| b.get("theme")).and_then(|t| t.as_str()).map(str::to_string);
        let theme = match theme_name {
            Some(name) => Some(crate::theme::Theme::resolve(&name, dir)?),
            None => None,
        };
        if let Some(mut base) = theme.as_ref().map(|t| t.config()) {
            merge_toml(&mut base, table);
            table = base;
        }
        let mut config: Config =
            toml::Value::Table(table).try_into().with_context(|| format!("reading {}", path.display()))?;
        config.root = dir.to_path_buf();
        config.theme = theme;
        config.site.url = config.site.url.trim_end_matches('/').to_string();
        Ok(config)
    }

    /// Mistakes in the settings that were let through before 0.9. From 1.0 they are errors.
    pub fn mistakes(&self) -> Vec<String> {
        let mut out = Vec::new();
        for key in self.site.author.iter().flat_map(|a| a.unknown.keys()) {
            out.push(format!(
                "{FILE_NAME}: site.author has no setting {key:?}, only name, url and email; this will be an error in 1.0"
            ));
        }
        for feed in self.feeds.iter().filter(|f| !matches!(f.content.as_str(), "full" | "intro" | "none")) {
            out.push(format!(
                "{FILE_NAME}: content = {:?} under [[feeds]] is not \"full\", \"intro\" or \"none\", so the items have no body; \
                 this will be an error in 1.0",
                feed.content
            ));
        }
        out
    }

    pub fn src_dir(&self) -> PathBuf {
        self.root.join(&self.build.src)
    }

    pub fn out_dir(&self) -> PathBuf {
        self.root.join(&self.build.out)
    }

    pub fn templates_dir(&self) -> PathBuf {
        self.src_dir().join(&self.build.templates)
    }

    /// The path of `site.url`: `/repo` for `https://user.github.io/repo`, empty for a site at the root of a domain.
    pub fn base(&self) -> &str {
        let rest = self.site.url.split_once("://").map(|(_, rest)| rest).unwrap_or("");
        rest.find('/').map(|i| rest[i..].trim_end_matches('/')).unwrap_or("")
    }

    /// Takes the path of `site.url` off a link that has it.
    pub fn without_base<'a>(&self, link: &'a str) -> Option<&'a str> {
        let base = self.base();
        let rest = link.strip_prefix(base).filter(|_| !base.is_empty())?;
        if rest.is_empty() { Some("/") } else { Some(rest).filter(|r| r.starts_with(['/', '?', '#'])) }
    }

    /// Whether `site.url` is this computer: not set, or `ombryt serve`.
    pub fn is_local(&self) -> bool {
        let host = self.site.url.split_once("://").map(|(_, rest)| rest).unwrap_or("");
        let host = host.split(['/', ':']).next().unwrap_or("");
        host.is_empty() || matches!(host, "localhost" | "127.0.0.1" | "0.0.0.0")
    }

    /// `/path` → `https://site/path`. Leaves absolute URLs alone.
    pub fn absolute(&self, url: &str) -> String {
        if url.contains("://") { url.to_string() } else { format!("{}/{}", self.site.url, url.trim_start_matches('/')) }
    }
}
