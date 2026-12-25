//! Themes: templates, assets and defaults that a site gets without having them in its own source.
//!
//! A theme is a directory: one of those in `themes/`, which are embedded in the binary, one in the project, or a git
//! repository that is fetched once (`fetch.rs`). They all have the same files, and all of them are optional:
//!
//! - `theme.toml`: `description`, `extends` (the built-in theme it builds on), and default settings, under the
//!   project's `ombryt.toml`;
//! - `_data.yaml`: default data for every page, under the project's own `src/_data.*`;
//! - `_includes/`: templates, used when the project has none of the same name;
//! - `assets/`: files copied to the output, unless the project has a file at the same path.
//!
//! Built-in themes may also have `starter/`, which `ombryt init --theme` copies, and `workflow.yml`, which it prints.
//! One that extends another gets those of the other.
//!
//! A theme that extends another is two layers. Everything is looked up in the theme first and then in the one below.

use crate::config::Config;
use anyhow::{Context, Result, bail};
use serde_json::{Map, Value as Json};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Builtin {
    pub name: &'static str,
    /// (path in the theme, contents).
    pub files: &'static [(&'static str, &'static [u8])],
}

/// Made by `build.rs` from the directories in `themes/`.
pub const BUILTIN: &[Builtin] = include!(concat!(env!("OUT_DIR"), "/themes.rs"));

impl Builtin {
    pub fn find(name: &str) -> Option<&'static Builtin> {
        BUILTIN.iter().find(|b| b.name == name)
    }

    pub fn text(&self, rel: &str) -> Option<&'static str> {
        self.files.iter().find(|(p, _)| *p == rel).and_then(|(_, bytes)| std::str::from_utf8(bytes).ok())
    }

    fn setting(&self, key: &str) -> Option<String> {
        let table: toml::Table = self.text("theme.toml").and_then(|t| toml::from_str(t).ok())?;
        Some(table.get(key)?.as_str()?.to_string())
    }

    pub fn description(&self) -> String {
        self.setting("description").unwrap_or_default()
    }

    /// The theme it extends.
    pub fn base(&self) -> Option<&'static Builtin> {
        Builtin::find(&self.setting("extends")?)
    }
}

#[derive(Debug, Clone)]
enum Layer {
    Builtin(&'static Builtin),
    Dir(PathBuf),
}

impl Layer {
    fn read(&self, rel: &str) -> Option<String> {
        match self {
            Layer::Builtin(b) => b.text(rel).map(str::to_string),
            Layer::Dir(dir) => std::fs::read_to_string(dir.join(rel)).ok(),
        }
    }

    /// The files in `assets/`: (path relative to the output, contents).
    fn assets(&self) -> Result<Vec<(String, Vec<u8>)>> {
        let mut out = Vec::new();
        match self {
            Layer::Builtin(b) => {
                let assets = b.files.iter().filter_map(|(p, c)| Some((p.strip_prefix("assets/")?, c)));
                out.extend(assets.map(|(p, c)| (p.to_string(), c.to_vec())));
            }
            Layer::Dir(dir) => {
                let base = dir.join("assets");
                if base.is_dir() {
                    for entry in walkdir::WalkDir::new(&base).sort_by_file_name() {
                        let entry = entry?;
                        if entry.file_type().is_file() {
                            let rel = entry.path().strip_prefix(&base).unwrap().to_string_lossy().replace('\\', "/");
                            let bytes = std::fs::read(entry.path()).with_context(|| format!("reading {rel}"))?;
                            out.push((rel, bytes));
                        }
                    }
                }
            }
        }
        Ok(out)
    }
}

#[derive(Debug, Clone)]
pub struct Theme {
    /// The theme itself, and then the one it extends.
    layers: Vec<Layer>,
    /// The default settings of all layers.
    config: toml::Table,
    /// Whether its files are the user's own, in a directory, and not fetched.
    local: bool,
}

impl Theme {
    /// A built-in theme by name, a theme in a git repository (`github:owner/repo@v1.0.0`), or else a directory
    /// relative to the project root.
    pub fn resolve(name: &str, root: &Path) -> Result<Theme> {
        let names = || BUILTIN.iter().map(|b| b.name).collect::<Vec<_>>().join(", ");
        let mut local = false;
        let first = if let Some(b) = Builtin::find(name) {
            Layer::Builtin(b)
        } else if let Some(remote) = crate::fetch::Remote::parse(name)? {
            Layer::Dir(remote.get(root).with_context(|| format!("theme {name:?}"))?)
        } else {
            let dir = root.join(name);
            if !dir.is_dir() {
                bail!("no theme {name:?}: not a built-in one ({}) and no such directory", names());
            }
            local = true;
            Layer::Dir(dir)
        };
        let fetched = !local && matches!(first, Layer::Dir(_));
        let parse = |layer: &Layer| -> Result<toml::Table> {
            let mut table: toml::Table = toml::from_str(&layer.read("theme.toml").unwrap_or_default())
                .context("parsing the theme's theme.toml")?;
            table.remove("description");
            Ok(table)
        };
        let mut config = parse(&first)?;
        // Where a site is read from and written to, and what it is called, is not for somebody else's theme to say.
        if fetched && let Some(key) = ["build", "site"].iter().find(|k| config.contains_key(**k)) {
            bail!("theme {name:?}: [{key}] in theme.toml is for a site's own ombryt.toml");
        }
        let mut layers = vec![first];
        if let Some(value) = config.remove("extends") {
            let Some(base) = value.as_str().and_then(Builtin::find) else {
                bail!("theme {name:?} extends {value}, which is not a built-in theme ({})", names());
            };
            let base = Layer::Builtin(base);
            let mut under = parse(&base)?;
            crate::config::merge_toml(&mut under, config);
            config = under;
            layers.push(base);
        }
        Ok(Theme { layers, config, local })
    }

    pub fn config(&self) -> toml::Table {
        self.config.clone()
    }

    pub fn data(&self) -> Result<Map<String, Json>> {
        let mut data = Map::new();
        for text in self.layers.iter().rev().filter_map(|l| l.read("_data.yaml")) {
            let mut over = crate::content::parse_data(&text, "yaml", "the theme's _data.yaml")?;
            crate::util::normalize_tags(&mut over);
            crate::util::merge(&mut data, &over);
        }
        Ok(data)
    }

    /// A template, and the layer it is in, from layer `from` (0: the theme itself) and down.
    pub fn template(&self, name: &str, from: usize) -> Option<(usize, String)> {
        let rel = format!("_includes/{name}");
        self.layers.iter().enumerate().skip(from).find_map(|(i, l)| Some((i, l.read(&rel)?)))
    }

    /// (path relative to the output, contents).
    pub fn assets(&self) -> Result<Vec<(String, Vec<u8>)>> {
        let mut out: Vec<(String, Vec<u8>)> = Vec::new();
        for layer in &self.layers {
            for (path, bytes) in layer.assets()? {
                if !out.iter().any(|(p, _)| *p == path) {
                    out.push((path, bytes));
                }
            }
        }
        Ok(out)
    }

    /// The theme's directory, if it is the user's own: watched for changes, and checked for mistakes.
    pub fn dir(&self) -> Option<&Path> {
        match &self.layers[0] {
            Layer::Dir(d) if self.local => Some(d),
            _ => None,
        }
    }
}

/// The themes a reader can choose between, the site's own first. Empty without `build.theme_picker`.
pub fn picker(config: &Config) -> Vec<&str> {
    let Some(own) = config.build.theme.as_deref().filter(|_| !config.build.theme_picker.is_empty()) else {
        return Vec::new();
    };
    let mut names = vec![own];
    for name in &config.build.theme_picker {
        if !names.contains(&name.as_str()) {
            names.push(name);
        }
    }
    names
}

/// The choice changes stylesheets only, so all of the themes have to have the same templates: those of `docs`.
pub fn check_picker(config: &Config) -> Result<()> {
    let names = picker(config);
    if names.is_empty() {
        bail!("build.theme_picker needs a build.theme, the one that is shown first");
    }
    let looks = |b: &Builtin| {
        b.name == "docs"
            || b.base().is_some_and(|b| b.name == "docs") && !b.files.iter().any(|(p, _)| p.starts_with("_includes/"))
    };
    for name in names {
        if !Builtin::find(name).is_some_and(looks) {
            let known: Vec<_> = BUILTIN.iter().filter(|b| looks(b)).map(|b| b.name).collect();
            bail!("build.theme_picker can not have the theme {name:?}, only {}", known.join(", "));
        }
    }
    Ok(())
}

/// What a theme looks like, in one stylesheet: its highlighting and its `theme.css`.
pub fn picker_css(config: &Config, name: &str) -> Result<String> {
    let theme = Theme::resolve(name, &config.root)?;
    let mut css = String::new();
    if config.highlight.enabled {
        let own: Config = toml::Value::Table(theme.config()).try_into().context("reading the theme's settings")?;
        let hl = own.highlight;
        css +=
            &crate::highlight::css(&config.highlight.prefix, &hl.theme, hl.light_theme.as_deref(), &hl.light_selector)?;
    }
    if let Some((_, bytes)) = theme.assets()?.iter().find(|(p, _)| p == "theme/theme.css") {
        css += &String::from_utf8_lossy(bytes);
    }
    Ok(css)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_themes() {
        for b in BUILTIN {
            let t = Theme::resolve(b.name, Path::new(".")).unwrap();
            assert!(!b.description().is_empty(), "{} has no description", b.name);
            t.data().unwrap();
        }
        let t = Theme::resolve("docs", Path::new(".")).unwrap();
        assert!(t.template("page.html", 0).unwrap().1.contains("nav_order"));
        assert!(t.template("nope.html", 0).is_none() && t.template("page.html", 1).is_none());
        assert!(t.assets().unwrap().iter().any(|(p, _)| p == "theme/search.js"));
        assert!(t.config().contains_key("search") && !t.config().contains_key("description"));
        assert!(Theme::resolve("no-such-theme", Path::new(".")).is_err());
    }
}
