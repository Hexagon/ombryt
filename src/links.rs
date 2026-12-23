//! Relative links between source files (`[usage](guide/usage.md)`, `![](pic.png)`), as GitHub and editors follow
//! them, made to work on the built site.

use crate::config::Config;
use crate::output::internal;
use crate::util::percent_decode;
use anyhow::Result;
use lol_html::{RewriteStrSettings, element, rewrite_str};
use std::collections::HashMap;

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

/// The URL for a relative link to a source file (or one from the root of the repository, when `targets` has those).
/// `None` leaves the link alone: it names no source file, or already leads to the right place.
pub fn resolve(config: &Config, targets: &Targets, src: &str, page_url: &str, link: &str) -> Option<String> {
    let link = link.trim();
    let (path, rest) = link.split_at(link.find(['#', '?']).unwrap_or(link.len()));
    if path.is_empty() || path.contains(':') {
        return None;
    }
    let decoded = percent_decode(&path.replace("&amp;", "&"));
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

/// Rewrites the links in a page's rendered markdown, HTML written in the markdown included.
pub fn rewrite(config: &Config, targets: &Targets, src: &str, page_url: &str, html: &str) -> Result<String> {
    let url = |link: &str| resolve(config, targets, src, page_url, link);
    let attr = |el: &mut lol_html::html_content::Element, name: &str| -> lol_html::HandlerResult {
        if let Some(new) = el.get_attribute(name).and_then(|v| url(&v)) {
            el.set_attribute(name, &new)?;
        }
        Ok(())
    };
    let settings = RewriteStrSettings::new()
        .append_element_content_handler(element!("a[href]", |el| attr(el, "href")))
        .append_element_content_handler(element!("[src]", |el| attr(el, "src")))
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
        rewrite(&Config::default(), &targets, src, page_url, html).unwrap()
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
