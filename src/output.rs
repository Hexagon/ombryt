//! What happens to the rendered pages before they are written: HTML post-processing (inlined assets, meta tags,
//! live reload), and the files made from all pages together: feeds, the sitemap and the link check.

use crate::config::{Config, Feed};
use crate::links::map_srcset;
use crate::render::{Entry, Search, format_date};
use crate::util::{escape_xml, json_str, one_line, strip_tags};
use lol_html::html_content::ContentType;
use lol_html::{RewriteStrSettings, element, end_tag, rewrite_str, text};
use serde_json::{Map, Value as Json};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

pub const LIVE_PATH: &str = "/_ombryt/live";

/// What `ombryt serve` adds to each page: load again after a build, and show over the page why a build failed.
const LIVE_SCRIPT: &str = r#"{
  const live = new EventSource("LIVE_PATH");
  live.onmessage = () => location.reload();
  live.addEventListener("failed", (e) => {
    const box = document.getElementById("_ombryt_failed") || document.body.appendChild(document.createElement("pre"));
    box.id = "_ombryt_failed";
    box.setAttribute("role", "alert");
    box.style.cssText = "position:fixed;inset:0;z-index:2147483647;margin:0;padding:2rem;overflow:auto;border:0;border-radius:0;background:#1c1b1f;color:#ffd9d9;font:15px/1.6 ui-monospace,Menlo,Consolas,monospace;white-space:pre-wrap;cursor:pointer";
    box.textContent = "The build failed. Below this is the site as it was last built; click to see it.\n\n" + e.data;
    box.onclick = () => box.remove();
  });
}"#;

#[derive(Debug, Default)]
pub struct Processed {
    pub html: String,
    pub links: Vec<String>,
    pub ids: HashSet<String>,
    pub advice: Advice,
}

/// What a page lacks that search engines and screen readers are recommended to get, from its finished HTML.
/// All `None` and `false` for a page that search engines are asked to leave out.
#[derive(Debug, Default)]
pub struct Advice {
    /// The text of `<title>`, empty without one.
    pub title: Option<String>,
    pub no_description: bool,
    /// An article in JSON-LD without an author.
    pub no_author: bool,
    /// An `<img>` without an `alt` attribute. `alt=""` is right for a decoration.
    pub no_alt: bool,
}

/// Reads a site-relative file for inlining: from the output (already copied assets) or the source directory.
fn read_local(config: &Config, href: &str) -> Option<String> {
    let href = config.without_base(href).unwrap_or(href);
    let path = href.split(['?', '#']).next()?.trim_start_matches('/');
    if href.contains("://") || href.starts_with("//") || path.contains("..") {
        return None;
    }
    std::fs::read_to_string(config.out_dir().join(path))
        .or_else(|_| std::fs::read_to_string(config.src_dir().join(path)))
        .ok()
}

/// `"=intro"` in `metas` means "the page's `intro`".
fn resolve<'a>(data: &'a Map<String, Json>, value: Option<&'a Json>) -> Option<String> {
    let v = value?;
    let s = json_str(v);
    if let Some(key) = s.strip_prefix('=') {
        return data.get(key).map(json_str).filter(|s| !s.is_empty());
    }
    (!s.is_empty()).then_some(s)
}

/// Inline markdown as plain text.
fn inline_text(config: &Config, text: &str) -> String {
    strip_tags(&crate::markdown::Renderer::new(config).render_inline(text))
}

/// The page's own description, as plain text: from `metas.description`, `description` or `intro`.
pub fn description(config: &Config, data: &Map<String, Json>) -> Option<String> {
    // An empty field (`ombryt new` used to write `description: ""`) counts as missing.
    let field = |key: &str| data.get(key).map(json_str).filter(|s| !s.trim().is_empty());
    let metas = data.get("metas").and_then(Json::as_object);
    let text = resolve(data, metas.and_then(|m| m.get("description")));
    let text = text.or_else(|| field("description")).or_else(|| field("intro"))?;
    Some(inline_text(config, &text))
}

fn meta_tags(config: &Config, data: &Map<String, Json>) -> Vec<(String, String, String)> {
    let metas = data.get("metas").and_then(Json::as_object);
    let get = |key: &str| resolve(data, metas.and_then(|m| m.get(key)));
    let field = |key: &str| data.get(key).map(json_str).filter(|s| !s.is_empty());
    let title = get("title").or_else(|| field("seo_title")).or_else(|| data.get("title").map(json_str));
    let title = title.unwrap_or_else(|| config.site.title.clone());
    let description = description(config, data).unwrap_or_else(|| inline_text(config, &config.site.description));
    let site_name = get("site").unwrap_or_else(|| config.site.title.clone());
    let image = get("image").or_else(|| config.metas.image.clone()).map(|i| config.absolute(&i));
    let url = config.absolute(data.get("url").and_then(Json::as_str).unwrap_or("/"));
    let date = data.get("date").and_then(Json::as_str);
    let lang = get("lang").or_else(|| data.get("lang").map(json_str)).unwrap_or_else(|| config.site.language.clone());

    let mut out: Vec<(String, String, String)> = Vec::new();
    let mut push = |attr: &str, key: &str, value: String| {
        if !value.is_empty() {
            out.push((attr.into(), key.into(), value));
        }
    };
    push("name", "description", description.clone());
    push("name", "robots", robots(data).unwrap_or_default());
    push("property", "og:type", if date.is_some() { "article".into() } else { "website".into() });
    push("property", "og:site_name", site_name);
    // Open Graph has `en_US` where HTML has `en-US`.
    push("property", "og:locale", if lang == "en" { "en_US".into() } else { lang.replace('-', "_") });
    push("property", "og:title", title.clone());
    push("property", "og:description", description.clone());
    push("property", "og:url", url);
    push("name", "twitter:card", if image.is_some() { "summary_large_image".into() } else { "summary".into() });
    push("name", "twitter:title", title);
    push("name", "twitter:description", description);
    if let Some(site) = &config.metas.twitter {
        push("name", "twitter:site", site.clone());
    }
    if let Some(image) = image {
        push("property", "og:image", image.clone());
        push("name", "twitter:image", image);
    }
    if let Some(date) = date {
        push("property", "article:published_time", date.to_string());
        let updated = data.get("updated").and_then(Json::as_str).unwrap_or(date);
        push("property", "article:modified_time", updated.to_string());
    }
    if config.metas.generator {
        push("name", "generator", format!("ombryt {}", env!("CARGO_PKG_VERSION")));
    }
    out
}

/// What a page tells crawlers: its `robots`, or `noindex` for the 404 page.
fn robots(data: &Map<String, Json>) -> Option<String> {
    let missing = data.get("url").and_then(Json::as_str) == Some("/404.html");
    let own = data.get("robots").and_then(Json::as_str).filter(|s| !s.is_empty());
    own.or(missing.then_some("noindex")).map(str::to_string)
}

/// Pages that search engines are asked to leave out are not in the sitemap or in `llms.txt` either.
pub fn noindex(data: &Map<String, Json>) -> bool {
    robots(data).is_some_and(|r| r.contains("noindex"))
}

/// Who wrote an article, for JSON-LD: the page's `author`, a name or `{ name, url }`, or else the site's.
fn article_author(config: &Config, data: &Map<String, Json>) -> Option<Json> {
    use serde_json::json;
    match data.get("author") {
        // The site's address belongs to the site's author only.
        Some(Json::String(name)) if config.site.author.as_ref().is_none_or(|a| a.name != *name) => {
            Some(json!({"@type": "Person", "name": name}))
        }
        Some(Json::Object(a)) => Some(json!({"@type": "Person", "name": a.get("name"), "url": a.get("url")})),
        _ => config.site.author.as_ref().map(|a| json!({"@type": "Person", "name": a.name, "url": a.url})),
    }
}

/// The page as schema.org JSON-LD: the site on its front page, an article for a page with a `date`,
/// the page and its `updated` for others, and the `trail` of pages
/// above it (title and URL, from the top). Empty when there is nothing to say.
fn json_ld(config: &Config, data: &Map<String, Json>, trail: &[(String, String)]) -> String {
    use serde_json::json;
    let metas = meta_tags(config, data);
    let meta = |key: &str| metas.iter().find(|(_, k, _)| k == key).map(|(_, _, v)| v.clone());
    let url = meta("og:url").unwrap_or_default();
    let mut graph: Vec<Json> = Vec::new();
    if data.get("url").and_then(Json::as_str) == Some("/") {
        graph.push(
            json!({"@type": "WebSite", "name": config.site.title, "url": url, "description": meta("description")}),
        );
    } else if let Some(date) = meta("article:published_time") {
        let site = config.site.author.as_ref().map(|a| json!({"@type": "Person", "name": a.name, "url": a.url}));
        // Tags that a feed does not list as categories are for the site itself, not for readers.
        let internal = |tag: &String| config.feeds.iter().any(|f| f.exclude_tags.contains(tag));
        let tags = data.get("tags").and_then(Json::as_array).into_iter().flatten().map(json_str);
        let keywords: Vec<String> = tags.filter(|t| !internal(t)).collect();
        graph.push(json!({
            "@type": "BlogPosting",
            "headline": meta("og:title"),
            "description": meta("description"),
            "url": url,
            "datePublished": date,
            "dateModified": meta("article:modified_time").unwrap_or(date),
            "image": meta("og:image"),
            "keywords": keywords.join(", "),
            "author": article_author(config, data),
            "publisher": site,
        }));
    } else if let Some(updated) = data.get("updated") {
        graph.push(json!({
            "@type": "WebPage",
            "name": meta("og:title"),
            "description": meta("description"),
            "url": url,
            "dateModified": updated,
        }));
    }
    if !trail.is_empty() {
        // `seo_title` is for the page as a whole; in the trail it has the name that the navigation has.
        let own =
            resolve(data, data.get("metas").and_then(|m| m.get("title"))).or_else(|| data.get("title").map(json_str));
        let here =
            (own.or_else(|| meta("og:title")).unwrap_or_default(), data.get("url").map(json_str).unwrap_or_default());
        let items: Vec<Json> = trail
            .iter()
            .chain([&here])
            .enumerate()
            .map(|(i, (name, url))| {
                json!({"@type": "ListItem", "position": i + 1, "name": name, "item": config.absolute(url)})
            })
            .collect();
        graph.push(json!({"@type": "BreadcrumbList", "itemListElement": items}));
    }
    if graph.is_empty() {
        return String::new();
    }
    for item in graph.iter_mut().filter_map(Json::as_object_mut) {
        item.retain(|_, v| !v.is_null() && v != "");
        for person in item.values_mut().filter_map(Json::as_object_mut) {
            person.retain(|_, v| !v.is_null());
        }
    }
    let text = json!({"@context": "https://schema.org", "@graph": graph}).to_string().replace('<', "\\u003c");
    format!("<script type=\"application/ld+json\">{text}</script>\n")
}

/// `/humans.txt`: who made the site, and with what (humanstxt.org). The author's e-mail address is left out.
pub fn humans(config: &Config) -> String {
    let mut out = String::new();
    if let Some(author) = &config.site.author {
        out += &format!("/* TEAM */\nAuthor: {}\n", author.name);
        if let Some(url) = &author.url {
            out += &format!("Site: {url}\n");
        }
        out.push('\n');
    }
    out + &format!("/* SITE */\nLanguage: {}\nBuilt with: ombryt, https://ombryt.56k.guru\n", config.site.language)
}

/// What `process_html` adds to a page besides its own data.
#[derive(Debug, Default)]
pub struct Extra {
    /// More tags for the `<head>`.
    pub head: String,
    /// The pages above it (title and URL), for JSON-LD breadcrumbs.
    pub trail: Vec<(String, String)>,
}

/// For a site under a path, the link with that path in front: `/a/` → `/repo/a/`. `None` leaves the link alone: it is
/// not from the root, has the path already, or leads to nothing in this build (and so perhaps outside of the site).
fn with_base(config: &Config, files: &HashSet<String>, link: &str) -> Option<String> {
    let link = link.trim();
    let base = config.base();
    if base.is_empty() || !link.starts_with('/') || link.starts_with("//") || config.without_base(link).is_some() {
        return None;
    }
    let path = link.split(['?', '#']).next().unwrap_or(link);
    file_for(path, files).map(|_| format!("{base}{link}"))
}

/// Post-processes one HTML page:
/// - `<link rel="stylesheet" href="/x.css" inline>` and `<script src="/x.js" inline>` become inline elements;
/// - meta tags (description, Open Graph, Twitter), a canonical link and (`metas.json_ld`) JSON-LD are added to
///   `<head>`, except those the page already has;
/// - links from the root get the path of `site.url`, if it has one and they lead to one of `files`;
/// - with `live`, the live-reload script is added to `<body>`;
/// - links and element ids are collected for the link check, and what the page lacks for the recommendations.
pub fn process_html(
    config: &Config,
    data: &Map<String, Json>,
    files: &HashSet<String>,
    extra: &Extra,
    html: &str,
    live: bool,
) -> anyhow::Result<Processed> {
    let links = Rc::new(RefCell::new(Vec::<String>::new()));
    let ids = Rc::new(RefCell::new(HashSet::<String>::new()));
    let present = Rc::new(RefCell::new(HashMap::<String, String>::new()));
    let titles = Rc::new(RefCell::new(Vec::<String>::new()));
    let no_alt = Rc::new(Cell::new(false));
    let on = config.metas.enabled && data.get("metas") != Some(&Json::Bool(false));
    let metas = if on { meta_tags(config, data) } else { vec![] };
    let page_url = data.get("url").and_then(Json::as_str).unwrap_or("/");
    let noindex = noindex(data);
    let canonical = if on && !noindex && !config.is_local() {
        format!("<link rel=\"canonical\" href=\"{}\">\n", escape_xml(&config.absolute(page_url)))
    } else {
        String::new()
    };
    // Its own may be in the body, which comes after the head is written.
    let mut scripts = html.split("<script").skip(1).filter_map(|s| s.split('>').next());
    let own_ld = scripts.any(|tag| tag.contains("application/ld+json"));
    let ld = if on && !noindex && !own_ld && config.metas.json_ld {
        json_ld(config, data, &extra.trail)
    } else {
        String::new()
    };
    let head = extra.head.clone();

    let (l1, l2, i1) = (links.clone(), links.clone(), ids.clone());
    let (p1, p2, p3) = (present.clone(), present.clone(), present.clone());
    let article = ld.contains("\"@type\":\"BlogPosting\"");
    let own_description = metas.iter().find(|(_, key, _)| key == "description").map(|(_, _, v)| v.clone());
    let (t1, t2, a1) = (titles.clone(), titles.clone(), no_alt.clone());
    let settings = RewriteStrSettings::new()
        .append_element_content_handler(element!("title", move |_| {
            t1.borrow_mut().push(String::new());
            Ok(())
        }))
        .append_element_content_handler(text!("title", move |chunk| {
            if let Some(title) = t2.borrow_mut().last_mut() {
                title.push_str(chunk.as_str());
            }
            Ok(())
        }))
        .append_element_content_handler(element!("img:not([alt])", move |el| {
            let is = |attr: &str, values: &[&str]| el.get_attribute(attr).is_some_and(|v| values.contains(&v.as_str()));
            if !is("aria-hidden", &["true"]) && !is("role", &["none", "presentation"]) {
                a1.set(true);
            }
            Ok(())
        }))
        .append_element_content_handler(element!("link[rel=stylesheet][inline][href]", |el| {
            if let Some(css) = read_local(config, &el.get_attribute("href").unwrap_or_default()) {
                if css.trim().is_empty() {
                    el.remove();
                } else {
                    el.replace(&format!("<style>{css}</style>"), ContentType::Html);
                }
            }
            Ok(())
        }))
        .append_element_content_handler(element!("script[inline][src]", |el| {
            if let Some(js) = read_local(config, &el.get_attribute("src").unwrap_or_default()) {
                el.remove_attribute("src");
                el.remove_attribute("inline");
                el.set_inner_content(&js.replace("</script", "<\\/script"), ContentType::Html);
            }
            Ok(())
        }))
        .append_element_content_handler(element!(
            "a[href], link[href]:not([rel=preconnect]):not([rel=dns-prefetch])",
            move |el| {
                l1.borrow_mut().push(el.get_attribute("href").unwrap_or_default());
                Ok(())
            }
        ))
        .append_element_content_handler(element!("img[src], script[src], source[src], iframe[src]", move |el| {
            l2.borrow_mut().push(el.get_attribute("src").unwrap_or_default());
            Ok(())
        }))
        .append_element_content_handler(element!("[href], [src], [poster], [srcset]", |el| {
            for attr in ["href", "src", "poster"] {
                if let Some(new) = el.get_attribute(attr).and_then(|v| with_base(config, files, &v)) {
                    el.set_attribute(attr, &new)?;
                }
            }
            let set = el.get_attribute("srcset").and_then(|v| map_srcset(&v, |link| with_base(config, files, link)));
            if let Some(new) = set {
                el.set_attribute("srcset", &new)?;
            }
            Ok(())
        }))
        .append_element_content_handler(element!("[id], a[name]", move |el| {
            let mut ids = i1.borrow_mut();
            for attr in ["id", "name"] {
                if let Some(v) = el.get_attribute(attr) {
                    ids.insert(v);
                }
            }
            Ok(())
        }))
        .append_element_content_handler(element!("meta", move |el| {
            for attr in ["name", "property"] {
                if let Some(v) = el.get_attribute(attr) {
                    p1.borrow_mut().insert(v, el.get_attribute("content").unwrap_or_default());
                }
            }
            Ok(())
        }))
        .append_element_content_handler(element!("head link[rel=canonical]", move |_| {
            p3.borrow_mut().insert("canonical".into(), String::new());
            Ok(())
        }))
        .append_element_content_handler(element!("head", move |el| {
            let metas = metas.clone();
            let (canonical, ld, head) = (canonical.clone(), ld.clone(), head.clone());
            let present = p2.clone();
            el.on_end_tag(end_tag!(move |end| {
                let present = present.borrow();
                let mut tags = String::new();
                for (attr, key, value) in &metas {
                    if !present.contains_key(key) {
                        tags += &format!("<meta {attr}=\"{key}\" content=\"{}\">\n", escape_xml(value));
                    }
                }
                if !present.contains_key("canonical") {
                    tags += &canonical;
                }
                tags += &head;
                tags += &ld;
                end.before(&tags, ContentType::Html);
                Ok(())
            }))?;
            Ok(())
        }))
        .append_element_content_handler(element!("body", move |el| {
            if live {
                el.on_end_tag(end_tag!(|end| {
                    end.before(
                        &format!("<script>{}</script>", LIVE_SCRIPT.replace("LIVE_PATH", LIVE_PATH)),
                        ContentType::Html,
                    );
                    Ok(())
                }))?;
            }
            Ok(())
        }));
    let html = rewrite_str(html, settings)?;
    let links = links.borrow().clone();
    let ids = ids.borrow().clone();
    let present = present.borrow();
    let mut advice = Advice::default();
    if !noindex && !present.get("robots").is_some_and(|r| r.contains("noindex")) {
        // The page's own `<title>` is the first; those after it are in SVG images.
        advice.title = Some(titles.borrow().first().map(|t| one_line(t)).unwrap_or_default());
        // The site's description stands in for a missing one, and is right for the front page only.
        let description = present.get("description").cloned().or(own_description).unwrap_or_default();
        let shared = [inline_text(config, &config.site.description), escape_xml(&config.site.description)];
        advice.no_description = description.trim().is_empty() || page_url != "/" && shared.contains(&description);
        let named = |a: Json| a.get("name").and_then(Json::as_str).is_some_and(|name| !name.trim().is_empty());
        advice.no_author = article && !article_author(config, data).is_some_and(named);
        advice.no_alt = no_alt.get();
    }
    Ok(Processed { html, links, ids, advice })
}

/// The page at an old address of `page` (`aliases`): it sends the reader on, and tells search engines where the page
/// is. For hosts without redirects of their own, such as GitHub Pages.
pub fn redirect(config: &Config, page: &Map<String, Json>) -> String {
    let field = |key: &str| page.get(key).map(json_str).unwrap_or_default();
    let (url, title) = (field("url"), escape_xml(&field("title")));
    let to = escape_xml(&format!("{}{url}", config.base()));
    let canonical = if config.is_local() {
        String::new()
    } else {
        format!("<link rel=\"canonical\" href=\"{}\">\n", escape_xml(&config.absolute(&url)))
    };
    format!(
        "<!doctype html>\n<html lang=\"{}\">\n<meta charset=\"utf-8\">\n<title>{title}</title>\n{canonical}\
         <meta name=\"robots\" content=\"noindex\">\n<meta http-equiv=\"refresh\" content=\"0; url={to}\">\n\
         <p><a href=\"{to}\">{}</a></p>\n",
        escape_xml(&config.site.language),
        if title.is_empty() { &to } else { &title },
    )
}

/// A link that leads nowhere: the URL of the page it is on, the link as the page has it, and what is wrong with it.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Broken {
    pub page: String,
    pub what: String,
    pub link: String,
}

impl Broken {
    fn new(page: &str, link: &str, what: String) -> Broken {
        Broken { page: page.to_string(), what, link: link.to_string() }
    }
}

/// Checks the internal links of every page: that the target exists and, for `#fragment`s into a page made by this
/// build, that it has an element with that id.
pub fn check_links(
    config: &Config,
    pages: &[(String, Vec<String>)],
    files: &HashSet<String>,
    ids: &HashMap<String, HashSet<String>>,
) -> Vec<Broken> {
    let mut problems = Vec::new();
    for (page_url, links) in pages {
        let page_file = file_for(page_url, files).unwrap_or_default();
        for link in links {
            let Some(target) = internal(config, page_url, link) else { continue };
            let (path, fragment) = match target.split_once('#') {
                Some((p, f)) => (p.to_string(), Some(f.to_string())),
                None => (target, None),
            };
            let path = path.split('?').next().unwrap_or("").to_string();
            let file = if path.is_empty() { Some(page_file.clone()) } else { file_for(&path, files) };
            let Some(file) = file else {
                problems.push(Broken::new(page_url, link, format!("broken link {link}")));
                continue;
            };
            if let (Some(fragment), Some(known)) = (fragment, ids.get(&file)) {
                let fragment = crate::util::percent_decode(&fragment);
                if !fragment.is_empty() && fragment != "top" && !known.contains(&fragment) {
                    problems.push(Broken::new(page_url, link, format!("no #{fragment} in {link}")));
                }
            }
        }
    }
    problems.sort();
    problems.dedup();
    problems
}

/// For a folder of markdown as it is: a `#Fragment` that names an id of its target but for upper case is written as the
/// id. Headings get ids in lower case, on GitHub too, where such links work; a browser does not follow them.
pub fn fold_fragments(
    config: &Config,
    pages: &[(&str, &str)],
    processed: &mut [Option<Processed>],
    files: &HashSet<String>,
) {
    let ids: HashMap<&str, &HashSet<String>> =
        pages.iter().zip(processed.iter()).filter_map(|((_, file), proc)| Some((*file, &proc.as_ref()?.ids))).collect();
    let fixes: Vec<Vec<(String, String)>> = pages
        .iter()
        .zip(processed.iter())
        .map(|((url, file), proc)| {
            let links = proc.iter().flat_map(|proc| &proc.links);
            let fixed = links.filter_map(|link| {
                let target = internal(config, url, link)?;
                let (path, fragment) = target.split_once('#')?;
                let path = path.split('?').next().unwrap_or("");
                let to = if path.is_empty() { Some(file.to_string()) } else { file_for(path, files) };
                let known = ids.get(to?.as_str())?;
                let id = crate::util::percent_decode(fragment).to_lowercase();
                let at = link.rfind('#')?;
                (!known.contains(&crate::util::percent_decode(fragment)) && known.contains(&id))
                    .then(|| (link.clone(), format!("{}#{id}", &link[..at])))
            });
            fixed.collect()
        })
        .collect();
    for (proc, fixes) in processed.iter_mut().zip(fixes) {
        let Some(proc) = proc else { continue };
        for (from, to) in fixes {
            let href = |link: &str| format!("href=\"{}\"", escape_xml(link));
            if proc.html.contains(&href(&from)) {
                proc.html = proc.html.replace(&href(&from), &href(&to));
                proc.links.iter_mut().filter(|link| **link == from).for_each(|link| *link = to.clone());
            }
        }
    }
}

/// The site-absolute path a link points to, or `None` for external links.
pub fn internal(config: &Config, page_url: &str, link: &str) -> Option<String> {
    let link = link.trim();
    if link.is_empty() {
        return None;
    }
    if let Some(rest) = link.strip_prefix(&config.site.url)
        && (rest.is_empty() || rest.starts_with(['/', '?', '#']))
    {
        return Some(if rest.is_empty() { "/".into() } else { rest.to_string() });
    }
    if let Some(rest) = config.without_base(link) {
        return Some(rest.to_string());
    }
    if link.starts_with("//") || link.contains(':') && !link.starts_with('/') && !link.starts_with('#') {
        return None;
    }
    if link.starts_with('/') || link.starts_with('#') {
        return Some(link.to_string());
    }
    // Relative: against the page's directory.
    let base = match page_url.rfind('/') {
        Some(i) => &page_url[..=i],
        None => "/",
    };
    let mut parts: Vec<&str> = base.split('/').filter(|p| !p.is_empty()).collect();
    let (path, rest) = match link.find(['#', '?']) {
        Some(i) => (&link[..i], &link[i..]),
        None => (link, ""),
    };
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    let trailing = if path.ends_with('/') { "/" } else { "" };
    Some(format!("/{}{trailing}{rest}", parts.join("/")))
}

/// The output file a site path is served from, if there is one.
fn file_for(path: &str, files: &HashSet<String>) -> Option<String> {
    let p = crate::util::percent_decode(path.trim_start_matches('/'));
    let candidates = if p.is_empty() || p.ends_with('/') {
        vec![format!("{p}index.html")]
    } else {
        vec![p.clone(), format!("{p}/index.html"), format!("{p}.html")]
    };
    candidates.into_iter().find(|c| files.contains(c))
}

/// Absolute URLs in `href` and `src`, for content that is read outside the site (feeds).
fn absolutize(config: &Config, html: &str) -> String {
    html.replace("href=\"/", &format!("href=\"{}/", config.site.url))
        .replace("src=\"/", &format!("src=\"{}/", config.site.url))
        .replace(&format!("=\"{}//", config.site.url), "=\"//")
}

struct Item {
    title: String,
    url: String,
    date: Option<String>,
    updated: Option<String>,
    summary: Option<String>,
    content: Option<String>,
    tags: Vec<String>,
}

fn items(config: &Config, feed: &Feed, search: &Search) -> Vec<Item> {
    let md = crate::markdown::Renderer::new(config);
    search
        .find(&feed.query, "date=desc", feed.limit)
        .into_iter()
        .map(|e: &Entry| {
            let d = &e.data;
            let text = |k: &str| d.get(k).map(json_str).filter(|s| !s.trim().is_empty());
            let summary = text("description").or_else(|| text("intro")).map(|s| strip_tags(&md.render_inline(&s)));
            let content = match feed.content.as_str() {
                "full" => text("content"),
                "intro" => text("intro").map(|i| md.render_inline(&i)),
                _ => None,
            };
            let tags = d
                .get("tags")
                .and_then(Json::as_array)
                .map(|t| t.iter().map(json_str).filter(|t| !feed.exclude_tags.contains(t)).collect())
                .unwrap_or_default();
            Item {
                title: one_line(&text("title").unwrap_or_default()),
                url: config.absolute(d.get("url").and_then(Json::as_str).unwrap_or("/")),
                date: text("date"),
                updated: text("updated"),
                summary,
                content: content.map(|c| absolutize(config, &c)),
                tags,
            }
        })
        .collect()
}

/// The feeds a `[[feeds]]` entry asks for: (output path, contents).
pub fn feeds(config: &Config, feed: &Feed, search: &Search) -> Vec<(String, String)> {
    let items = items(config, feed, search);
    let title = feed.title.clone().unwrap_or_else(|| config.site.title.clone());
    let description = feed.description.clone().unwrap_or_else(|| config.site.description.clone());
    let site = &config.site.url;
    let newest = items
        .iter()
        .filter_map(|i| i.updated.clone().or_else(|| i.date.clone()))
        .max()
        .unwrap_or_else(|| crate::util::format_date(jiff::Timestamp::UNIX_EPOCH));
    let generator = format!("ombryt {}", env!("CARGO_PKG_VERSION"));
    let mut out = Vec::new();

    if let Some(path) = &feed.rss {
        let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        x += "<rss version=\"2.0\" xmlns:content=\"http://purl.org/rss/1.0/modules/content/\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n<channel>\n";
        x += &format!("<title>{}</title>\n<link>{}/</link>\n", escape_xml(&title), escape_xml(site));
        x += &format!("<description>{}</description>\n", escape_xml(&description));
        x += &format!("<language>{}</language>\n", escape_xml(&config.site.language));
        x += &format!("<lastBuildDate>{}</lastBuildDate>\n", format_date(&newest, "RFC2822").unwrap_or_default());
        x += &format!(
            "<atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\"/>\n<generator>{generator}</generator>\n",
            escape_xml(&config.absolute(path))
        );
        for i in &items {
            x += "<item>\n";
            x += &format!("<title>{}</title>\n<link>{}</link>\n", escape_xml(&i.title), escape_xml(&i.url));
            x += &format!("<guid isPermaLink=\"true\">{}</guid>\n", escape_xml(&i.url));
            if let Some(d) = i.date.as_deref().and_then(|d| format_date(d, "RFC2822")) {
                x += &format!("<pubDate>{d}</pubDate>\n");
            }
            if let Some(s) = &i.summary {
                x += &format!("<description>{}</description>\n", escape_xml(s));
            }
            if let Some(c) = &i.content {
                x += &format!("<content:encoded>{}</content:encoded>\n", escape_xml(c));
            }
            for t in &i.tags {
                x += &format!("<category>{}</category>\n", escape_xml(t));
            }
            x += "</item>\n";
        }
        x += "</channel>\n</rss>\n";
        out.push((path.clone(), x));
    }

    if let Some(path) = &feed.atom {
        let mut x =
            String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n");
        x += &format!("<title>{}</title>\n<subtitle>{}</subtitle>\n", escape_xml(&title), escape_xml(&description));
        x += &format!("<id>{}/</id>\n<updated>{newest}</updated>\n", escape_xml(site));
        x += &format!("<link href=\"{}/\"/>\n", escape_xml(site));
        x += &format!("<link rel=\"self\" href=\"{}\"/>\n", escape_xml(&config.absolute(path)));
        x += &format!("<generator>{generator}</generator>\n");
        if let Some(a) = &config.site.author {
            x += &format!("<author><name>{}</name></author>\n", escape_xml(&a.name));
        }
        for i in &items {
            let date = i.date.clone().unwrap_or_else(|| newest.clone());
            x += "<entry>\n";
            x += &format!("<title>{}</title>\n<id>{}</id>\n", escape_xml(&i.title), escape_xml(&i.url));
            x += &format!("<link href=\"{}\"/>\n", escape_xml(&i.url));
            x +=
                &format!("<published>{date}</published>\n<updated>{}</updated>\n", i.updated.as_ref().unwrap_or(&date));
            if let Some(s) = &i.summary {
                x += &format!("<summary>{}</summary>\n", escape_xml(s));
            }
            if let Some(c) = &i.content {
                x += &format!("<content type=\"html\">{}</content>\n", escape_xml(c));
            }
            for t in &i.tags {
                x += &format!("<category term=\"{}\"/>\n", escape_xml(t));
            }
            x += "</entry>\n";
        }
        x += "</feed>\n";
        out.push((path.clone(), x));
    }

    if let Some(path) = &feed.json {
        let mut feed_json = serde_json::json!({
            "version": "https://jsonfeed.org/version/1.1",
            "title": title,
            "home_page_url": format!("{site}/"),
            "feed_url": config.absolute(path),
            "description": description,
            "language": config.site.language,
        });
        if let Some(a) = &config.site.author {
            feed_json["authors"] = serde_json::json!([{"name": a.name, "url": a.url}]);
        }
        let list: Vec<Json> = items
            .iter()
            .map(|i| {
                let mut item = serde_json::json!({"id": i.url, "url": i.url, "title": i.title});
                if let Some(s) = &i.summary {
                    item["summary"] = s.clone().into();
                }
                if let Some(c) = &i.content {
                    item["content_html"] = c.clone().into();
                }
                if let Some(d) = &i.date {
                    item["date_published"] = d.clone().into();
                }
                if let Some(d) = &i.updated {
                    item["date_modified"] = d.clone().into();
                }
                if !i.tags.is_empty() {
                    item["tags"] = i.tags.clone().into();
                }
                item
            })
            .collect();
        feed_json["items"] = list.into();
        out.push((path.clone(), serde_json::to_string_pretty(&feed_json).unwrap_or_default() + "\n"));
    }
    out
}

/// The text of a page for the search index, readable in a snippet: a "·" after each table cell with text, and no box
/// drawing characters (directory trees, diagrams).
fn searchable(html: &str) -> String {
    let text = strip_tags(&html.replace("</td>", " · </td>").replace("</th>", " · </th>"));
    let text = text.replace(|c| ('\u{2500}'..='\u{257f}').contains(&c), " ");
    let mut words: Vec<&str> = text.split_whitespace().collect();
    words.dedup_by(|a, b| *a == "·" && *b == "·");
    words.join(" ")
}

/// The client-side search index: `{"version": 1, "documents": [{id, url, title, description, tags, date, headings,
/// text}]}`. Small sites can load it straight into MiniSearch or Fuse.js in the browser. `written` has the markdown of
/// pages whose layout shows more than their text, by URL.
pub fn search_index(
    config: &Config,
    search: &Search,
    html_urls: &HashSet<String>,
    written: &HashMap<String, String>,
) -> String {
    let opts = &config.search;
    let md = crate::markdown::Renderer::new(config);
    let mut docs = Vec::new();
    for e in search.find(&opts.query, "date=desc", 0) {
        let d = &e.data;
        let url = d.get("url").and_then(Json::as_str).unwrap_or("");
        if d.get("search") == Some(&Json::Bool(false)) || d.contains_key("taxonomy") || !html_urls.contains(url) {
            continue;
        }
        let Some(title) = d.get("title").map(json_str).filter(|t| !t.is_empty()) else { continue };
        let field = |k: &str| d.get(k).map(json_str).filter(|s| !s.trim().is_empty());
        let description = field("description")
            .or_else(|| field("intro"))
            .map(|v| strip_tags(&md.render_inline(&v)))
            .unwrap_or_default();
        let mut headings = Vec::new();
        fn walk(items: &[Json], out: &mut Vec<Json>) {
            for item in items {
                if let Some(t) = item.get("text") {
                    out.push(serde_json::json!({"text": t, "id": item.get("id")}));
                }
                if let Some(Json::Array(c)) = item.get("children") {
                    walk(c, out);
                }
            }
        }
        if let Some(Json::Array(toc)) = d.get("toc") {
            walk(toc, &mut headings);
        }
        let mut doc = serde_json::json!({
            "id": docs.len(),
            "url": url,
            "title": one_line(&title),
            "description": description,
        });
        if let Some(Json::Array(tags)) = d.get("tags") {
            doc["tags"] = Json::Array(tags.clone());
        }
        if let Some(date) = d.get("date") {
            doc["date"] = date.clone();
        }
        if !headings.is_empty() {
            doc["headings"] = Json::Array(headings);
        }
        if opts.text
            && let Some(own) = d.get("content").and_then(Json::as_str)
        {
            let whole = written.get(url).map(|text| md.render(text).html);
            let mut text = searchable(&without_anchors(whole.as_deref().unwrap_or(own)));
            if opts.max_text > 0 && text.chars().count() > opts.max_text {
                text = text.chars().take(opts.max_text).collect();
            }
            doc["text"] = Json::String(text);
        }
        docs.push(doc);
    }
    let index = serde_json::json!({
        "version": 1,
        "generator": format!("ombryt {}", env!("CARGO_PKG_VERSION")),
        "documents": docs,
    });
    serde_json::to_string(&index).unwrap_or_default()
}

/// Removes the `#` links that `heading_anchors` adds, so they do not end up in the text.
fn without_anchors(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(i) = rest.find("<a class=\"anchor\"") {
        out.push_str(&rest[..i]);
        match rest[i..].find("</a>") {
            Some(j) => rest = &rest[i + j + 4..],
            None => {
                rest = &rest[i..];
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `sitemap.xml` for every HTML page, with `lastmod` from `updated`/`date` and `priority` if the page has one.
pub fn sitemap(config: &Config, pages: &[&Map<String, Json>]) -> String {
    let mut x = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let mut sorted: Vec<&&Map<String, Json>> = pages.iter().collect();
    sorted.sort_by_key(|d| d.get("url").and_then(Json::as_str).unwrap_or("").to_string());
    for d in sorted {
        if d.get("sitemap") == Some(&Json::Bool(false)) || noindex(d) {
            continue;
        }
        let url = config.absolute(d.get("url").and_then(Json::as_str).unwrap_or("/"));
        x += &format!("<url><loc>{}</loc>", escape_xml(&url));
        if let Some(date) = d.get("updated").or_else(|| d.get("date")).and_then(Json::as_str) {
            x += &format!("<lastmod>{}</lastmod>", &date[..date.len().min(10)]);
        }
        if let Some(p) = d.get("priority") {
            x += &format!("<priority>{}</priority>", json_str(p));
        }
        x += "</url>\n";
    }
    x += "</urlset>\n";
    x
}

pub fn write(out: &Path, rel: &str, contents: &[u8]) -> anyhow::Result<()> {
    if rel.split(['/', '\\']).any(|part| part == "..") {
        anyhow::bail!("refusing to write {rel:?}: it is outside of the output directory");
    }
    let path = out.join(rel.trim_start_matches('/'));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, contents)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        let mut c = Config::default();
        c.site.url = "https://example.com".into();
        c
    }

    #[test]
    fn internal_links() {
        let c = config();
        assert_eq!(internal(&c, "/a/b/", "../c/").as_deref(), Some("/a/c/"));
        assert_eq!(internal(&c, "/a/b/", "x.png").as_deref(), Some("/a/b/x.png"));
        assert_eq!(internal(&c, "/a/", "https://example.com/z/").as_deref(), Some("/z/"));
        assert_eq!(internal(&c, "/a/", "https://other.org/"), None);
        assert_eq!(internal(&c, "/a/", "mailto:x@y"), None);
        assert_eq!(internal(&c, "/a/", "#top").as_deref(), Some("#top"));
    }

    #[test]
    fn link_check() {
        let c = config();
        let files: HashSet<String> = ["index.html", "a/index.html", "img/x.png"].map(String::from).into();
        let ids: HashMap<String, HashSet<String>> = [("a/index.html".to_string(), ["intro".to_string()].into())].into();
        let pages = vec![(
            "/".to_string(),
            vec!["/a/".into(), "/a/#intro".into(), "/a/#nope".into(), "/img/x.png".into(), "/missing/".into()],
        )];
        let problems = check_links(&c, &pages, &files, &ids);
        let problems: Vec<_> = problems.iter().map(|b| format!("{}: {}", b.page, b.what)).collect();
        assert_eq!(problems, vec!["/: broken link /missing/", "/: no #nope in /a/#nope"]);
    }

    #[test]
    fn links_under_a_path() {
        let mut c = config();
        c.site.url = "https://u.github.io/repo".into();
        let files: HashSet<String> = ["index.html", "a/index.html", "x.png"].map(String::from).into();
        let html = "<a href=\"/\">1</a><a href=\"/a/#b\">2</a><a href=\"/repo/a/\">3</a><a href=\"/other/\">4</a>\
                    <a href=\"a/\">5</a><a href=\"//x.org/a/\">6</a><img src=\"/x.png\" srcset=\"/x.png 2x\">";
        let p = process_html(&c, &Map::new(), &files, &Extra::default(), html, false).unwrap();
        let expected = "<a href=\"/repo/\">1</a><a href=\"/repo/a/#b\">2</a><a href=\"/repo/a/\">3</a>\
                        <a href=\"/other/\">4</a><a href=\"a/\">5</a><a href=\"//x.org/a/\">6</a>\
                        <img src=\"/repo/x.png\" srcset=\"/repo/x.png 2x\">";
        assert_eq!(p.html, expected);
        let broken = check_links(&c, &[("/".into(), p.links)], &files, &HashMap::new());
        assert_eq!(broken, vec![Broken::new("/", "/other/", "broken link /other/".into())]);
        assert_eq!(internal(&c, "/", "https://u.github.io/repo2/"), None);
        assert_eq!(internal(&c, "/", "/repo").as_deref(), Some("/"));
    }

    #[test]
    fn searchable_text() {
        let table = "<table><tr><th>Key</th><th></th></tr>\n<tr><td>a</td><td align=\"left\">b <b>c</b></td></tr></table><p>d</p>";
        assert_eq!(searchable(table), "Key · a · b c · d");
        assert_eq!(searchable("<pre>docs/\n├── index.md   home\n│   └── a.md</pre>"), "docs/ index.md home a.md");
    }

    #[test]
    fn inlines_and_adds_metas() {
        let c = config();
        let data: Map<String, Json> = serde_json::from_value(
            serde_json::json!({"url": "/p/", "title": "T", "intro": "Some *intro*", "metas": {"image": "/i.png"}}),
        )
        .unwrap();
        let html = "<html><head><meta name=\"description\" content=\"mine\"></head><body><a href=\"/x\">x</a><h2 id=\"h\">h</h2></body></html>";
        let p = process_html(&c, &data, &HashSet::new(), &Extra::default(), html, true).unwrap();
        assert!(p.html.contains("og:title"), "{}", p.html);
        assert!(p.html.contains("content=\"https://example.com/i.png\""), "{}", p.html);
        assert_eq!(p.html.matches("name=\"description\"").count(), 1, "{}", p.html);
        assert!(p.html.contains("EventSource"));
        assert_eq!(p.links, vec!["/x"]);
        assert!(p.ids.contains("h"));
    }
}
