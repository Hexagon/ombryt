//! Markdown for language models and agents (`[llms]`): a `.md` version of every markdown page, `/llms.txt` (an index
//! of them, see llmstxt.org) and `/llms-full.txt` (all of them in one file).

use crate::config::Config;
use crate::content::{Kind, Page};
use crate::links::{Targets, resolve};
use crate::output::{description, internal, noindex};
use crate::render::Search;
use crate::util::{json_str, one_line};
use pulldown_cmark::{Event, LinkType, Options, Parser, Tag};
use serde_json::Value as Json;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

/// Where a page's markdown goes: `/guide/setup/` → `/guide/setup.md`, `/` → `/index.md`.
fn md_url(url: &str) -> String {
    let stem = url.strip_suffix(".html").unwrap_or(url).trim_end_matches('/');
    if stem.is_empty() { "/index.md".into() } else { format!("{stem}.md") }
}

fn text(page: &Page, key: &str) -> Option<String> {
    page.data.get(key).map(json_str).filter(|s| !s.trim().is_empty())
}

/// The markdown pages that get a `.md` version, by URL. `sitemap: false` and `llms: false` leave a page out, and so
/// does a file of the project at the same path.
pub fn pages<'a>(config: &Config, search: &Search, pages: &'a [Page], files: &HashSet<String>) -> Vec<&'a Page> {
    if !config.llms.enabled {
        return Vec::new();
    }
    let found: HashSet<&str> = search
        .find(&config.llms.query, "", 0)
        .iter()
        .filter_map(|e| e.data.get("url").and_then(Json::as_str))
        .collect();
    let no = Some(&Json::Bool(false));
    pages
        .iter()
        .filter(|p| p.kind == Kind::Markdown && p.html && !p.generated && !p.data.contains_key("taxonomy"))
        .filter(|p| {
            !noindex(&p.data) && p.data.get("sitemap") != no && p.data.get("llms") != no && found.contains(p.url())
        })
        .filter(|p| !files.contains(md_url(p.url()).trim_start_matches('/')))
        .collect()
}

/// A page's markdown with its address, dates, title and `intro`, and links that work outside of the site: absolute, and to the markdown version of
/// pages that have one.
fn markdown(config: &Config, targets: &Targets, with_md: &HashSet<&str>, page: &Page) -> String {
    let absolute = |link: &str| -> Option<String> {
        let link = resolve(config, targets, &page.src, page.url(), link).unwrap_or_else(|| link.to_string());
        if link.starts_with('#') {
            return None;
        }
        if link.contains("://") && internal(config, page.url(), &link).is_none() {
            return Some(link);
        }
        let path = internal(config, page.url(), &link)?;
        let (path, rest) = path.split_at(path.find(['#', '?']).unwrap_or(path.len()));
        let path = if with_md.contains(path) { md_url(path) } else { path.to_string() };
        Some(format!("{}{rest}", config.absolute(&path)))
    };
    // The layout shows the intro, so it is not in the body.
    let body = [text(page, "intro").unwrap_or_default(), page.body.clone()].map(|s| s.trim().to_string()).join("\n\n");
    let body = body.trim();
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let parser = Parser::new_ext(body, Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_GFM);
    for (_, def) in parser.reference_definitions().iter() {
        if let (Some(new), Some(i)) = (absolute(&def.dest), body[def.span.clone()].rfind(&*def.dest)) {
            edits.push((def.span.start + i, def.dest.len(), new));
        }
    }
    let mut has_title = false;
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => has_title |= level as u8 == 1,
            Event::Start(
                Tag::Link { link_type: LinkType::Inline, dest_url, .. }
                | Tag::Image { link_type: LinkType::Inline, dest_url, .. },
            ) if !dest_url.is_empty() => {
                // The destination is the last `(…` of the link; one written with escapes is not found, and stays.
                let source = &body[range.clone()];
                let at = source.rfind(&format!("({dest_url}")).map(|i| i + 1);
                let at = at.or_else(|| source.rfind(&format!("(<{dest_url}>")).map(|i| i + 2));
                if let (Some(new), Some(i)) = (absolute(&dest_url), at) {
                    edits.push((range.start + i, dest_url.len(), new));
                }
            }
            Event::Html(_) | Event::InlineHtml(_) => {
                let source = &body[range.clone()];
                for attr in [" href=\"", " src=\""] {
                    for (i, _) in source.match_indices(attr) {
                        let from = i + attr.len();
                        let link = source[from..].split('"').next().unwrap_or("");
                        if let Some(new) = absolute(link).filter(|_| !link.is_empty()) {
                            edits.push((range.start + from, link.len(), new));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    edits.sort();
    // Where readers should be sent, and how old the text is.
    let mut out = format!("URL: {}\n", config.absolute(page.url()));
    for (label, key) in [("Date", "date"), ("Updated", "updated")] {
        if let Some(day) = text(page, key).as_deref().and_then(|d| d.get(..10)) {
            out += &format!("{label}: {day}\n");
        }
    }
    out.push('\n');
    if !has_title && let Some(title) = text(page, "title") {
        out += &format!("# {}\n\n", one_line(&title));
    }
    let mut from = 0;
    for (at, len, new) in edits {
        if at >= from {
            out += &body[from..at];
            out += &new;
            from = at + len;
        }
    }
    out + &body[from..] + "\n"
}

/// The files for `chosen` (from `pages()`): (output path, contents). `trails` has the pages above each page.
pub fn files(
    config: &Config,
    targets: &Targets,
    chosen: &[&Page],
    all: &[Page],
    trails: &HashMap<String, Vec<(String, String)>>,
) -> Vec<(String, String)> {
    let with_md: HashSet<&str> = chosen.iter().map(|p| p.url()).collect();
    let by_url: HashMap<&str, &Page> = all.iter().map(|p| (p.url(), p)).collect();
    // In the order of the navigation: each page after the one above it, by `nav_order`, then newest first, then title.
    let place = |p: &Page| {
        let order = p.data.get("nav_order").and_then(Json::as_f64).unwrap_or(f64::INFINITY);
        // Sortable as whole numbers, with room for decimals such as 1.5.
        ((order * 1000.0) as i64, Reverse(text(p, "date")), text(p, "title"), p.src.clone())
    };
    let mut chosen: Vec<&Page> = chosen.to_vec();
    chosen.sort_by_cached_key(|p| {
        let above = trails.get(p.url()).into_iter().flatten().filter_map(|(_, url)| by_url.get(url.as_str()));
        above.chain([p]).map(|p| place(p)).collect::<Vec<_>>()
    });

    // Sections are the first part of the URL; pages at the top come first.
    let dirs: HashSet<&str> = all
        .iter()
        .filter_map(|p| p.url()[1..].split_once('/').filter(|(_, rest)| !rest.is_empty()))
        .map(|(d, _)| d)
        .collect();
    let mut sections: Vec<(&str, Vec<&Page>)> = vec![("", Vec::new())];
    for p in chosen {
        let first = p.url()[1..].split('/').next().unwrap_or("");
        let name = if dirs.contains(first) { first } else { "" };
        match sections.iter_mut().find(|(n, _)| *n == name) {
            Some((_, pages)) => pages.push(p),
            None => sections.push((name, vec![p])),
        }
    }
    sections.retain(|(_, pages)| !pages.is_empty());

    let mut head = format!("# {}\n", one_line(&config.site.title));
    let about = [&config.llms.description, &config.site.description].into_iter().find(|d| !d.is_empty());
    if let Some(about) = about {
        head += &format!("\n> {}\n", one_line(about));
    }
    let (mut index, mut full, mut out) = (head.clone(), head, Vec::new());
    index += &format!("\nFull text of all pages: {}\n", config.absolute("/llms-full.txt"));
    for (name, pages) in &sections {
        let title = match *name {
            "" => "Pages".to_string(),
            name => by_url
                .get(format!("/{name}/").as_str())
                .and_then(|q| text(q, "title"))
                .unwrap_or_else(|| crate::infer::title_from_name(name)),
        };
        index += &format!("\n## {}\n\n", one_line(&title));
        for p in pages {
            let title = text(p, "title").unwrap_or_else(|| p.url().to_string());
            let title = one_line(&title).replace('[', "\\[").replace(']', "\\]");
            index += &format!("- [{title}]({})", config.absolute(&md_url(p.url())));
            if let Some(d) = description(config, &p.data) {
                index += &format!(": {}", one_line(&d));
            }
            index.push('\n');
            let body = markdown(config, targets, &with_md, p);
            full += &format!("\n---\n\n{body}");
            // The llms.txt format has a page's markdown at `/guide/setup/index.md`; many agents try `/guide/setup.md`.
            if p.url().ends_with('/') && p.url() != "/" {
                out.push((format!("{}index.md", &p.url()[1..]), body.clone()));
            }
            out.push((md_url(p.url()).trim_start_matches('/').to_string(), body));
        }
    }
    let feeds: Vec<(&str, &String)> = config
        .feeds
        .iter()
        .flat_map(|f| [("RSS feed", &f.rss), ("Atom feed", &f.atom), ("JSON Feed", &f.json)])
        .filter_map(|(name, url)| Some((name, url.as_ref().filter(|u| !u.is_empty())?)))
        .collect();
    if !feeds.is_empty() {
        index += "\n## Feeds\n\n";
        for (name, url) in feeds {
            index += &format!("- [{name}]({})\n", config.absolute(url));
        }
    }
    out.push(("llms.txt".into(), index));
    out.push(("llms-full.txt".into(), full));
    out
}

/// The tags that point from a page to its markdown, and to the `llms.txt` that covers it.
pub fn alternate(config: &Config, page: &Page) -> String {
    let url = crate::util::escape_xml(&config.absolute(&md_url(page.url())));
    let index = crate::util::escape_xml(&config.absolute("/llms.txt"));
    format!(
        "<link rel=\"alternate\" type=\"text/markdown\" href=\"{url}\">\n<link rel=\"describedby\" href=\"{index}\">\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_urls() {
        assert_eq!(md_url("/"), "/index.md");
        assert_eq!(md_url("/guide/setup/"), "/guide/setup.md");
        assert_eq!(md_url("/about.html"), "/about.md");
    }

    #[test]
    fn links_work_elsewhere() {
        let mut config = Config::default();
        config.site.url = "https://u.github.io/repo".into();
        let targets: Targets = [("a.md".to_string(), "/a/".to_string()), ("x.png".into(), "/x.png".into())].into();
        let body = "[a](a.md#b) [`a`](/a/ \"t\") ![x](x.png) [r] [out](https://x.org/a/) [here](#h) `[a](a.md)` <a class=\"b\" href=\"/a/\">a</a>\n\n\
                    ```\n[a](a.md)\n```\n\n[r]: a.md";
        let page = Page {
            src: "b.md".into(),
            kind: Kind::Markdown,
            body: body.into(),
            data: serde_json::from_value(serde_json::json!({"url": "/b/", "title": "B"})).unwrap(),
            out: "b/index.html".into(),
            html: true,
            generated: false,
        };
        let a = "https://u.github.io/repo/a.md";
        let expected = format!(
            "URL: https://u.github.io/repo/b/\n\n# B\n\n[a]({a}#b) [`a`]({a} \"t\") ![x](https://u.github.io/repo/x.png) [r] [out](https://x.org/a/) \
             [here](#h) `[a](a.md)` <a class=\"b\" href=\"{a}\">a</a>\n\n```\n[a](a.md)\n```\n\n[r]: {a}\n"
        );
        assert_eq!(markdown(&config, &targets, &["/a/"].into(), &page), expected);
    }
}
