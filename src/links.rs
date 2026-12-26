//! Relative links between source files (`[usage](guide/usage.md)`, `![](pic.png)`), as GitHub and editors follow
//! them, made to work on the built site.

use crate::config::Config;
use crate::output::internal;
use crate::util::percent_decode;
use anyhow::Result;
use lol_html::{RewriteStrSettings, element, rewrite_str};
use std::collections::HashMap;
use std::path::PathBuf;

/// Source path → URL, for every page and static file (and, with `build.infer`, every directory with pages).
pub type Targets = HashMap<String, String>;

/// The URL of a static file: its path, with what would end or break a URL escaped.
pub fn asset_url(path: &str) -> String {
    let mut out = String::from("/");
    for c in path.chars() {
        match c {
            ' ' | '%' | '#' | '?' | '"' | '<' | '>' => out += &format!("%{:02X}", c as u32),
            c => out.push(c),
        }
    }
    out
}

/// The source path `link` names from the file `src`, or `None` when it leaves the source directory.
fn source_path(src: &str, link: &str) -> Option<String> {
    let mut parts: Vec<&str> = src.split('/').collect();
    parts.pop();
    for seg in link.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            s => parts.push(s),
        }
    }
    Some(parts.join("/"))
}

/// The file or directory a relative link names outside of the source directory, when it is in the same git repository:
/// its path on disk, and from the root of the repository.
pub fn outside(config: &Config, src: &str, link: &str) -> Option<(PathBuf, String)> {
    let path = percent_decode(link.split(['#', '?']).next()?);
    if path.is_empty() || path.starts_with('/') || path.contains(':') || source_path(src, &path).is_some() {
        return None;
    }
    let dir = config.src_dir().join(src).parent()?.canonicalize().ok()?;
    let file = dir.join(&path).canonicalize().ok()?;
    let root = dir.ancestors().find(|d| d.join(".git").exists())?;
    let rel = file.strip_prefix(root).ok()?.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>();
    let rel = rel.join("/");
    Some((file, rel))
}

/// The address of a file outside of the source directory, under `build.repo_url`. GitHub and GitLab have the page of a
/// file under `blob`, the file itself (which an image needs) under `raw`, and directories under `tree`.
fn repo_url(config: &Config, src: &str, path: &str) -> Option<String> {
    let base = config.build.repo_url.trim_end_matches('/');
    if base.is_empty() {
        return None;
    }
    let (file, rel) = outside(config, src, path)?;
    let ext = file.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let media = ["png", "jpg", "jpeg", "gif", "svg", "webp", "avif", "mp4", "webm"].contains(&ext.as_str());
    let kind = if file.is_dir() {
        "/tree/"
    } else if media {
        "/raw/"
    } else {
        "/blob/"
    };
    let base = base.replacen("/blob/", kind, 1);
    Some(format!("{base}{}", asset_url(&rel)).trim_end_matches('/').to_string())
}

/// Where the files of the source directory can be edited: `build.repo_url` with `edit` for `blob`, as GitHub and
/// GitLab have it, and the path of the source directory in its git repository. A page's `src` comes after it.
/// `None` when the address is of another kind, or the directory is in no repository.
pub fn edit_base(config: &Config) -> Option<String> {
    let base = config.build.repo_url.trim_end_matches('/');
    let dir = config.src_dir().canonicalize().ok()?;
    let root = dir.ancestors().find(|d| d.join(".git").exists())?;
    let rel: Vec<_> = dir.strip_prefix(root).ok()?.components().map(|c| c.as_os_str().to_string_lossy()).collect();
    // A commit, which is what a checkout without a branch gives, can not be edited.
    let (_, at) = base.split_once("/blob/")?;
    if at.len() == 40 && at.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("{}{}", base.replacen("/blob/", "/edit/", 1), asset_url(&rel.join("/"))))
}

/// The URL for a relative link to a source file (or one from the root of the repository, when `targets` has those).
/// `None` leaves the link alone: it names no source file, or already leads to the right place.
pub fn resolve(config: &Config, targets: &Targets, src: &str, page_url: &str, link: &str) -> Option<String> {
    let link = link.trim();
    let (path, rest) = link.split_at(link.find(['#', '?']).unwrap_or(link.len()));
    if path.is_empty() || path.contains(':') {
        return None;
    }
    let decoded = percent_decode(&path.replace("&amp;", "&"));
    if let Some(url) = repo_url(config, src, &path.replace("&amp;", "&")) {
        return Some(format!("{}{rest}", url.replace('&', "&amp;")));
    }
    let url =
        if decoded.starts_with('/') { targets.get(&decoded)? } else { targets.get(&source_path(src, &decoded)?)? };
    if internal(config, page_url, path).is_some_and(|now| percent_decode(&now) == percent_decode(url)) {
        return None;
    }
    Some(format!("{}{rest}", url.replace('&', "&amp;")))
}

/// Applies `url` to each link of a `srcset` (`a.png 1x, b.png 2x`). `None` when nothing changes.
pub fn map_srcset(old: &str, url: impl Fn(&str) -> Option<String>) -> Option<String> {
    // A data: URL has commas of its own.
    if old.contains("data:") {
        return None;
    }
    let mut changed = false;
    let items: Vec<String> = old
        .split(',')
        .map(|item| {
            let item = item.trim();
            let (link, size) = item.split_at(item.find(char::is_whitespace).unwrap_or(item.len()));
            let new = url(link);
            changed |= new.is_some();
            format!("{}{size}", new.unwrap_or_else(|| link.to_string()))
        })
        .collect();
    changed.then(|| items.join(", "))
}

/// The site's files that are not pages, by their path in the output: where each one is read from.
pub type Files = HashMap<String, PathBuf>;

/// Rewrites the links in a page's rendered markdown, HTML written in the markdown included. With `images`, the site's
/// files, an image that is one of them and says no size gets its `width` and `height`, and all but the first are
/// loaded when they are near.
pub fn rewrite(
    config: &Config,
    targets: &Targets,
    images: Option<&Files>,
    src: &str,
    page_url: &str,
    html: &str,
) -> Result<String> {
    let url = |link: &str| resolve(config, targets, src, page_url, link);
    let seen = std::cell::Cell::new(0);
    let image = |el: &mut lol_html::html_content::Element, files: &Files| -> lol_html::HandlerResult {
        // The first image of a page is likely in view when the page opens.
        let nth = seen.replace(seen.get() + 1);
        if nth > 0 && !el.has_attribute("loading") {
            el.set_attribute("loading", "lazy")?;
            if !el.has_attribute("decoding") {
                el.set_attribute("decoding", "async")?;
            }
        }
        if el.has_attribute("width") || el.has_attribute("height") {
            return Ok(());
        }
        let size = el.get_attribute("src").and_then(|link| {
            let path = internal(config, page_url, &link)?;
            let path = percent_decode(path.split(['?', '#']).next()?);
            crate::image::size_of(files.get(path.trim_start_matches('/'))?)
        });
        if let Some((width, height)) = size {
            el.set_attribute("width", &width.to_string())?;
            el.set_attribute("height", &height.to_string())?;
        }
        Ok(())
    };
    let attr = |el: &mut lol_html::html_content::Element, name: &str| -> lol_html::HandlerResult {
        if let Some(new) = el.get_attribute(name).and_then(|v| url(&v)) {
            el.set_attribute(name, &new)?;
        }
        Ok(())
    };
    let settings = RewriteStrSettings::new()
        .append_element_content_handler(element!("a[href]", |el| attr(el, "href")))
        .append_element_content_handler(element!("[src]", |el| attr(el, "src")))
        .append_element_content_handler(element!("img[src]", |el| match images {
            Some(files) => image(el, files),
            None => Ok(()),
        }))
        .append_element_content_handler(element!("[srcset]", |el| {
            if let Some(new) = el.get_attribute("srcset").and_then(|old| map_srcset(&old, url)) {
                el.set_attribute("srcset", &new)?;
            }
            Ok(())
        }));
    Ok(rewrite_str(html, settings)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str, page_url: &str, html: &str) -> String {
        let targets: Targets = [
            ("index.md", "/"),
            ("guide/index.md", "/guide/"),
            ("guide/2026-01-02_Set_up.md", "/guide/set-up/"),
            ("guide/pic.png", "/guide/pic.png"),
            ("guide/a b.png", "/guide/a%20b.png"),
        ]
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .into();
        rewrite(&Config::default(), &targets, None, src, page_url, html).unwrap()
    }

    #[test]
    fn pages() {
        let f = |link: &str| run("guide/2026-01-02_Set_up.md", "/guide/set-up/", &format!("<a href=\"{link}\">x</a>"));
        assert_eq!(f("index.md"), "<a href=\"/guide/\">x</a>");
        assert_eq!(f("../index.md#top"), "<a href=\"/#top\">x</a>");
        assert_eq!(f("./2026-01-02_Set_up.md?a=1&amp;b=2"), "<a href=\"/guide/set-up/?a=1&amp;b=2\">x</a>");
        for same in ["../../README.md", "gone.md", "/guide/index.md", "https://x.org/index.md", "#top", "../", ""] {
            assert_eq!(f(same), format!("<a href=\"{same}\">x</a>"));
        }
    }

    #[test]
    fn files() {
        let img = "<img src=\"pic.png\"><img src=\"a%20b.png\">";
        assert_eq!(
            run("guide/2026-01-02_Set_up.md", "/guide/set-up/", img),
            "<img src=\"/guide/pic.png\"><img src=\"/guide/a%20b.png\">"
        );
        // From an index page the link already works, also on a site under a path.
        assert_eq!(run("guide/index.md", "/guide/", img), img);
        assert_eq!(
            run("index.md", "/x/", "<source srcset=\"guide/pic.png 1x, https://x.org/b.png 2x\">"),
            "<source srcset=\"/guide/pic.png 1x, https://x.org/b.png 2x\">"
        );
    }

    #[test]
    fn asset_urls() {
        assert_eq!(asset_url("a b/50%#.png"), "/a%20b/50%25%23.png");
    }
}
