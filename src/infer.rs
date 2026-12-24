//! `build.infer`: what front matter would say, worked out from a folder of plain markdown. A README is its
//! directory's index page, titles come from headings, and the navigation follows the directories.

use crate::config::Config;
use crate::content::{Kind, Page, Source};
use crate::util::{escape_xml, json_str, strip_tags};
use serde_json::Value as Json;
use std::collections::HashMap;
use std::path::Path;

/// A title from a file or directory name: `02-getting_started` → `Getting started`.
pub fn title_from_name(name: &str) -> String {
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    let rest =
        if rest.starts_with(['-', '_', '.', ' ']) { rest.trim_start_matches(['-', '_', '.', ' ']) } else { name };
    let words = if rest.is_empty() { name } else { rest }.replace(['-', '_'], " ");
    let mut chars = words.trim().chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// For a plain folder that has another generator's configuration file, in it or in the folder above: that what the
/// generator adds to markdown is not read here, and where its migration guide is.
pub fn note(config: &Config) -> Option<String> {
    const SIGNS: &[(&str, &str, &[&str])] = &[
        ("MkDocs", "mkdocs", &["mkdocs.yml", "mkdocs.yaml"]),
        (
            "Docusaurus",
            "docusaurus",
            &["docusaurus.config.js", "docusaurus.config.ts", "docusaurus.config.mjs", "docusaurus.config.cjs"],
        ),
        ("VitePress", "vitepress", &[".vitepress"]),
        ("Jekyll", "jekyll", &["_config.yml"]),
        ("Hugo", "hugo", &["hugo.toml", "hugo.yaml", "hugo.yml", "hugo.json"]),
        ("Sphinx", "", &["conf.py"]),
    ];
    if !config.build.infer {
        return None;
    }
    let src = config.src_dir().canonicalize().ok()?;
    let has = |files: &[&str]| {
        [Some(src.as_path()), src.parent()].iter().flatten().any(|d| files.iter().any(|f| d.join(f).exists()))
    };
    let (name, guide, _) = SIGNS.iter().find(|(_, _, files)| has(files))?;
    let mut note = format!("this folder looks written for {name}: what {name} adds to markdown is shown as text here");
    if !guide.is_empty() {
        note += &format!("; `migrate.py` moves a site: https://ombryt.56k.guru/guide/migrating-from-{guide}/");
    }
    Some(note)
}

/// The site's title when nothing else gives one: the name of its directory, or of the project for `docs/`.
fn title_from_dir(root: &Path) -> String {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned());
    let own = name(&root).unwrap_or_default();
    if matches!(own.to_ascii_lowercase().as_str(), "docs" | "doc" | "documentation") {
        return root.parent().and_then(name).unwrap_or(own);
    }
    own
}

/// The text of the first `<h1>` in rendered markdown. Empty when the heading has no text (a logo).
fn first_h1(html: &str) -> Option<String> {
    let start = html.match_indices("<h1").map(|(i, _)| i).find(|i| html[i + 3..].starts_with(['>', ' ', '\n']))?;
    let inner = &html[start + html[start..].find('>')? + 1..];
    let inner = &inner[..inner.find("</h1>")?];
    Some(strip_tags(inner.split("<a class=\"anchor\"").next().unwrap_or(inner)))
}

fn text(page: &Page, key: &str) -> Option<String> {
    page.data.get(key).map(json_str).filter(|s| !s.trim().is_empty())
}

/// Fills in titles, and from them the site's. Runs when the markdown is rendered.
///
/// A heading that does not tell pages apart is no title: some projects start every page with their own name. Those
/// pages are named after their files.
fn titles(config: &mut Config, source: &mut Source) {
    let mut headings: Vec<(usize, String)> = Vec::new();
    for (i, p) in source.pages.iter_mut().enumerate().filter(|(_, p)| p.kind == Kind::Markdown) {
        let Some(h1) = p.data.get("content").and_then(Json::as_str).and_then(first_h1) else { continue };
        // The page has its own heading; the theme should not add another.
        p.data.entry("hide_title").or_insert(Json::Bool(true));
        if text(p, "title").is_none() && !h1.is_empty() {
            headings.push((i, h1));
        }
    }
    let front = headings.iter().find(|(i, _)| source.pages[*i].url() == "/").map(|(_, h)| h.clone());
    let mut uses: HashMap<(String, String), usize> = HashMap::new();
    for (i, h1) in &headings {
        *uses.entry((parent_dir(&source.pages[*i].src).to_string(), h1.clone())).or_default() += 1;
    }
    for (i, h1) in headings {
        let p = &mut source.pages[i];
        let shared = uses[&(parent_dir(&p.src).to_string(), h1.clone())] > 1 || front.as_ref() == Some(&h1);
        if p.url() == "/" || !shared {
            p.data.insert("title".into(), Json::String(h1));
        }
    }
    if config.site.title.is_empty() {
        let front = source.pages.iter().find(|p| p.url() == "/").and_then(|p| text(p, "title"));
        config.site.title = front.unwrap_or_else(|| title_from_dir(&config.root));
    }
    let dirs: HashMap<&str, &str> = source.dirs.iter().map(|(dir, url)| (url.as_str(), dir.as_str())).collect();
    for p in source.pages.iter_mut().filter(|p| p.kind == Kind::Markdown && text(p, "title").is_none()) {
        let title = match dirs.get(p.url()) {
            Some(&"") => config.site.title.clone(),
            Some(dir) => title_from_name(dir.rsplit('/').next().unwrap_or(dir)),
            None => title_from_name(p.src.rsplit('/').next().unwrap_or("").trim_end_matches(".md")),
        };
        p.data.insert("title".into(), Json::String(title));
    }
}

fn parent_dir(dir: &str) -> &str {
    dir.rsplit_once('/').map(|(up, _)| up).unwrap_or("")
}

/// Sets `parent_url` (and `parent` and `grand_parent`, for the breadcrumb) from the directories. A `parent` in the
/// front matter that names a page wins.
fn parents(source: &mut Source) {
    let dir_url: HashMap<&str, &str> = source.dirs.iter().map(|(dir, url)| (dir.as_str(), url.as_str())).collect();
    let url_dir: HashMap<&str, &str> = source.dirs.iter().map(|(dir, url)| (url.as_str(), dir.as_str())).collect();
    let mut by_title: HashMap<String, String> = HashMap::new();
    let mut title_of: HashMap<String, String> = HashMap::new();
    for p in source.pages.iter().filter(|p| p.html) {
        if let Some(title) = text(p, "title") {
            by_title.entry(title.clone()).or_insert_with(|| p.url().to_string());
            title_of.insert(p.url().to_string(), title);
        }
    }
    let from_dirs = |p: &Page| -> Option<String> {
        let mut dir = match url_dir.get(p.url()) {
            Some(&"") => return None,
            Some(dir) => parent_dir(dir),
            None => parent_dir(&p.src),
        };
        while !dir.is_empty() {
            if let Some(url) = dir_url.get(dir) {
                return Some(url.to_string());
            }
            dir = parent_dir(dir);
        }
        None
    };
    let found: HashMap<String, String> = source
        .pages
        .iter()
        .filter(|p| p.html)
        .filter_map(|p| {
            let parent = match p.data.get("parent").map(json_str) {
                Some(title) if title.is_empty() => None,
                Some(title) => by_title.get(&title).filter(|u| *u != p.url()).cloned().or_else(|| from_dirs(p)),
                None => from_dirs(p),
            };
            parent.map(|up| (p.url().to_string(), up))
        })
        .collect();
    for p in source.pages.iter_mut().filter(|p| p.html) {
        if p.url() == "/" {
            p.data.entry("nav_order").or_insert(Json::from(0));
        }
        p.data.remove("parent");
        let Some(up) = found.get(p.url()) else { continue };
        p.data.insert("parent_url".into(), Json::String(up.clone()));
        if let Some(title) = title_of.get(up) {
            p.data.insert("parent".into(), Json::String(title.clone()));
        }
        if let Some(title) = found.get(up).and_then(|u| title_of.get(u)) {
            p.data.entry("grand_parent").or_insert(Json::String(title.clone()));
        }
    }
}

/// The body of index pages made for directories without one: a list of the pages in it.
fn listings(source: &mut Source) {
    let mut children: HashMap<String, Vec<(f64, String, String, String)>> = HashMap::new();
    for p in source.pages.iter().filter(|p| p.html && p.url() != "/" && p.data.get("nav_exclude") != Some(&true.into()))
    {
        if let Some(title) = text(p, "title") {
            let up = text(p, "parent_url").unwrap_or_else(|| "/".into());
            let order = p.data.get("nav_order").and_then(Json::as_f64).unwrap_or(f64::INFINITY);
            children.entry(up).or_default().push((order, p.src.to_lowercase(), p.url().to_string(), title));
        }
    }
    for p in source.pages.iter_mut().filter(|p| p.generated) {
        let mut items = children.remove(p.url()).unwrap_or_default();
        items.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let mut html = String::from("<ul>\n");
        for (_, _, url, title) in &items {
            html += &format!("<li><a href=\"{}\">{}</a></li>\n", escape_xml(url), escape_xml(title));
        }
        p.data.insert("content".into(), Json::String(html + "</ul>\n"));
    }
}

pub fn apply(config: &mut Config, source: &mut Source) {
    titles(config, source);
    parents(source);
    listings(source);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(title_from_name("02-getting_started"), "Getting started");
        assert_eq!(title_from_name("2fa"), "2fa");
        assert_eq!(title_from_name("2024"), "2024");
        assert_eq!(title_from_name("API"), "API");
        assert_eq!(title_from_name("över-oss"), "Över oss");
    }

    #[test]
    fn headings() {
        let h = |html: &str| first_h1(html);
        assert_eq!(
            h("<p>x</p><h1 id=\"a\">A <code>b</code> <a class=\"anchor\" href=\"#a\">#</a></h1>").unwrap(),
            "A b"
        );
        assert_eq!(h("<h1 align=\"center\"><img src=\"x.png\"></h1>").unwrap(), "");
        assert_eq!(h("<h2>No</h2>"), None);
    }
}
