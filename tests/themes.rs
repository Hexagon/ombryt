//! Themes: changing a part of one from the project, themes that extend another, and themes from git repositories.

use std::path::Path;
use std::process::{Command, Output};

fn run(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ombryt")).arg("-C").arg(dir).args(args).envs(env.iter().copied()).output().unwrap()
}

fn text(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn build(dir: &Path) -> String {
    let out = run(dir, &["build", "--strict"], &[]);
    assert!(out.status.success(), "{}", text(&out));
    text(&out)
}

fn write(dir: &Path, path: &str, contents: &str) {
    let path = dir.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

fn page(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("_site/index.html")).unwrap()
}

fn site(dir: &Path, theme: &str) {
    write(dir, "ombryt.toml", &format!("[site]\ntitle = \"Site\"\n[build]\ntheme = {theme:?}\n"));
    write(dir, "src/index.md", "---\ntitle: Home\n---\n\n## One\n\n> [!TIP]\n> Yes.\n\n## Two\n");
}

#[test]
fn a_project_changes_blocks_of_the_theme() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    build(dir);
    assert_eq!(page(dir).matches("<style").count(), 1, "an empty stylesheet leaves nothing behind");

    write(dir, "src/theme/custom.css", ":root { --accent: red; }");
    write(
        dir,
        "src/_includes/base.html",
        "{% extends \"theme/base.html\" %}{% block brand %}<b>Logo</b> {{ super() }}{% endblock %}",
    );
    // Without front matter: the layout is that of the template it extends.
    write(
        dir,
        "src/_includes/page.html",
        "{% extends 'theme/page.html' %}{% block after_content %}<p>Bye, {{ title }}</p>{% endblock %}",
    );
    build(dir);
    let html = page(dir);
    assert!(html.contains("<b>Logo</b> <a class=\"brand\""), "{html}");
    assert!(html.contains("<p>Bye, Home</p>") && html.contains("<h1>Home</h1>"), "{html}");
    assert!(
        html.contains("class=\"side\"") && html.contains(">On this page<") && html.contains("aria-current"),
        "{html}"
    );
    assert_eq!(html.matches("<head>").count(), 1);
    let (theme, own) = (html.find("--accent: #").unwrap(), html.find("--accent: red").unwrap());
    assert!(theme < own, "the project's stylesheet comes last");

    // A template that does not extend the theme's still replaces it.
    write(dir, "src/_includes/page.html", "---\nlayout: base.html\n---\n<main>{{ content }}</main>");
    build(dir);
    assert!(!page(dir).contains("class=\"side\"") && page(dir).contains("<b>Logo</b>"));
}

#[test]
fn seo_title() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    write(dir, "src/index.md", "---\ntitle: Home\nseo_title: A & B\n---\nHi\n");
    build(dir);
    assert!(page(dir).contains("<title>A &amp; B</title>") && page(dir).contains("<h1>Home</h1>"));
    assert!(page(dir).contains("property=\"og:title\" content=\"A &amp; B\""), "{}", page(dir));

    // Values under `metas` still come first, and the breadcrumbs keep the title.
    write(dir, "src/sub.md", "---\ntitle: Sub\nparent: Home\nseo_title: Long\n---\nHi\n");
    write(dir, "src/own.md", "---\ntitle: Own\nseo_title: Long\nmetas:\n  title: Mine\n---\nHi\n");
    build(dir);
    let read = |p: &str| std::fs::read_to_string(dir.join("_site").join(p)).unwrap();
    let sub = read("sub/index.html");
    assert!(sub.contains("og:title\" content=\"Long\"") && sub.contains("\"name\":\"Sub\""), "{sub}");
    assert!(read("own/index.html").contains("og:title\" content=\"Mine\""));
}

#[test]
fn blocks_that_the_theme_does_not_have() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    write(
        dir,
        "src/_includes/base.html",
        "{% extends \"theme/base.html\" %}{% block footer %}{% block mine %}{% endblock %}{% endblock %}\
         {% block foter %}x{% endblock %}",
    );
    let out = run(dir, &["build", "--url", "https://example.com"], &[]);
    let report = text(&out);
    assert!(out.status.success() && report.contains("no block \"foter\"") && report.contains("1 warning"), "{report}");
    assert!(!run(dir, &["build", "--strict"], &[]).status.success());
}

#[test]
fn the_highlight_stylesheet_is_linked_where_it_is() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    let config = std::fs::read_to_string(dir.join("ombryt.toml")).unwrap();
    let url = ["--url", "https://example.com"];
    assert!(run(dir, &[&["build", "--strict"], &url[..]].concat(), &[]).status.success());
    assert!(page(dir).contains("<link rel=\"stylesheet\" href=\"/css/highlight.css\">"));
    for (setting, link) in [("css = \"/assets/code.css\"", Some("/assets/code.css")), ("enabled = false", None)] {
        write(dir, "ombryt.toml", &format!("{config}[highlight]\n{setting}\n"));
        let out = run(dir, &[&["build", "--strict"], &url[..]].concat(), &[]);
        assert!(out.status.success(), "{}", text(&out));
        let html = page(dir);
        assert!(!html.contains("/css/highlight.css"), "{html}");
        assert_eq!(link.is_some_and(|l| html.contains(&format!("href=\"{l}\""))), link.is_some());
    }
}

#[test]
fn landmarks_and_labels() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    write(
        dir,
        "src/front.md",
        "---\ntitle: Front\nlayout: base.html\n---\n\n<div class=\"hero\">\n\n# Front\n\n</div>\n",
    );
    build(dir);
    let html = page(dir);
    assert_eq!(html.matches("<main").count(), 1, "{html}");
    for part in [
        "<nav aria-label=\"Site\">",
        "<nav class=\"menu\" aria-label=\"Pages\">",
        "<nav class=\"pager\" aria-label=",
        "<h4 aria-hidden=\"true\">On this page</h4>",
    ] {
        assert!(html.contains(part), "{part}: {html}");
    }
    // A page on base.html alone is the main part as it is.
    let front = std::fs::read_to_string(dir.join("_site/front/index.html")).unwrap();
    assert!(front.contains("<main><div class=\"hero\">") && front.matches("<main").count() == 1, "{front}");
}

#[test]
fn on_this_page_has_two_levels() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    write(dir, "src/long.md", "---\ntitle: Long\n---\n\n## One\n\n### Inside\n\n#### Deeper\n\n## Two\n");
    build(dir);
    let html = std::fs::read_to_string(dir.join("_site/long/index.html")).unwrap();
    let toc = html.split("class=\"toc\"").nth(1).unwrap().split("</nav>").next().unwrap();
    let list =
        "<li><a href=\"#one\">One</a><ul><li><a href=\"#inside\">Inside</a></li></ul></li><li><a href=\"#two\">Two</a>";
    assert!(toc.contains(list) && !toc.contains("Deeper"), "{toc}");
}

#[test]
fn the_copy_button_can_be_turned_off() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    build(dir);
    assert!(page(dir).contains("<script src=\"/theme/code.js\" defer></script>"));
    assert!(dir.join("_site/theme/code.js").is_file());
    write(dir, "src/_data.yaml", "code_copy: false\n");
    build(dir);
    assert!(!page(dir).contains("<script src=\"/theme/code.js\""));
}

#[test]
fn tabs_for_code_blocks() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    let tabs = "<div class=\"tabs\" data-labels=\"a,b\">\n\n```sh\na\n```\n\n```sh\nb\n```\n\n</div>\n";
    write(dir, "src/tabs.md", &format!("---\ntitle: Tabs\n---\n\n{tabs}"));
    build(dir);
    let script = "<script src=\"/theme/tabs.js\" defer></script>";
    let html = std::fs::read_to_string(dir.join("_site/tabs/index.html")).unwrap();
    assert!(html.contains(script) && html.matches("<pre").count() == 2, "{html}");
    assert!(html.contains("<div class=\"tabs\" data-labels=\"a,b\">"), "{html}");
    assert!(dir.join("_site/theme/tabs.js").is_file());
    assert!(!page(dir).contains("<script src=\"/theme/tabs.js\""), "only on pages with tabs");
}

#[test]
fn the_navigation_folds_its_sections() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    for (path, title, parent) in [
        ("a.md", "A", ""),
        ("a1.md", "A1", "A"),
        ("a2.md", "A2", "A1"),
        ("b.md", "B", ""),
        ("b1.md", "B1", "B"),
        ("b2.md", "B2", "B1"),
    ] {
        write(dir, &format!("src/{path}"), &format!("---\ntitle: {title}\nparent: {parent}\n---\n"));
    }
    build(dir);
    let read = |path: &str| std::fs::read_to_string(dir.join("_site").join(path)).unwrap();
    assert!(!read("a2/index.html").contains("<details"), "a small site has all of it");

    write(dir, "src/_data.yaml", "nav_fold: true\n");
    build(dir);
    let html = read("a2/index.html");
    let item = |title: &str| html.split("<li").find(|li| li.contains(&format!(">{title}</a>"))).unwrap().to_string();
    // The way to the page is open. Another section is closed, and has its first level only.
    assert!(item("A").contains("class=\"fold\"") && item("A").contains("<details open>"), "{html}");
    assert!(item("A1").contains("<details open><summary aria-label=\"A1\">"), "{html}");
    assert!(item("A2").contains("aria-current=\"page\""), "{html}");
    assert!(item("B").contains("<details><summary"), "{html}");
    assert!(item("B1").contains("class=\"more\"") && !item("B1").contains("<details"), "{html}");
    assert!(!html.contains("/b2/"), "{html}");
    assert!(read("b1/index.html").contains(">B2 →</a>"), "the pager has every page");

    write(dir, "src/b1.md", "---\ntitle: B1\nparent: B\nnav_open: true\n---\n");
    build(dir);
    assert!(read("a2/index.html").contains(">B2</a>"));
}

const THEME: &[(&str, &str)] = &[
    ("theme.toml", "description = \"Mine\"\nextends = \"docs\"\n\n[metas]\ntwitter = \"@mine\"\n"),
    ("_data.yaml", "greeting: Hello\n"),
    ("_includes/base.html", "{% extends \"theme/base.html\" %}{% block brand %}<i>{{ greeting }}</i>{% endblock %}"),
    // The theme below has none, so this is not itself again.
    ("_includes/footer.html", "{% include 'theme/footer.html' ignore missing %}Footer"),
    ("assets/theme/mine.css", "i { color: red; }"),
    ("assets/favicon.svg", "<svg id=\"mine\"/>"),
];

#[test]
fn a_theme_in_the_project_extends_a_built_in_one() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "my-theme");
    for (path, contents) in THEME {
        write(&dir.join("my-theme"), path, contents);
    }
    // Three layers: the project's, the theme's and the built-in theme's.
    write(
        dir,
        "src/_includes/base.html",
        "{% extends \"theme/base.html\" %}{% block brand %}{{ super() }}!{% endblock %}",
    );
    build(dir);
    let html = page(dir);
    assert!(
        html.contains("<i>Hello</i>!")
            && html.contains("class=\"side\"")
            && html.contains("@mine")
            && html.contains("Footer"),
        "{html}"
    );
    let read = |p: &str| std::fs::read_to_string(dir.join("_site").join(p)).unwrap();
    assert!(read("favicon.svg").contains("mine") && read("theme/mine.css").contains("red"));
    assert!(read("search.json").contains("Home"), "the settings of the theme below apply");

    write(dir, "my-theme/theme.toml", "extends = \"nope\"\n");
    assert!(text(&run(dir, &["build"], &[])).contains("not a built-in theme (book, "));
}

#[test]
fn a_theme_of_its_own_needs_no_other() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "my-theme");
    write(dir, "my-theme/_data.yaml", "layout: page.html\n");
    write(dir, "my-theme/_includes/page.html", "<main>{% include \"theme/part.html\" %}{{ content }}</main>");
    // A directory that is called theme/ is still one.
    write(dir, "my-theme/_includes/theme/part.html", "part");
    build(dir);
    assert!(page(dir).starts_with("<main>part"), "{}", page(dir));
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", text(&out));
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

#[test]
fn a_theme_from_a_git_repository() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("remote/you/theme");
    for (path, contents) in THEME {
        write(&repo, path, contents);
    }
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "one"]);
    git(&repo, &["-c", "tag.gpgsign=false", "tag", "v1"]);
    let commit = git(&repo, &["rev-parse", "HEAD"]);
    write(&repo, "_data.yaml", "greeting: Changed\n");
    git(&repo, &["commit", "-q", "-a", "-m", "two"]);
    write(&repo, "theme.toml", "[build]\nout = \"elsewhere\"\n");
    git(&repo, &["commit", "-q", "-a", "-m", "three"]);
    git(&repo, &["-c", "tag.gpgsign=false", "tag", "v3"]);
    // No network: git reads the directory instead of github.com.
    let here = format!("url.{}/.insteadOf", tmp.path().join("remote").display().to_string().replace('\\', "/"));
    let env =
        [("GIT_CONFIG_COUNT", "1"), ("GIT_CONFIG_KEY_0", here.as_str()), ("GIT_CONFIG_VALUE_0", "https://github.com/")];

    let dir = &tmp.path().join("site");
    for version in ["v1", commit.as_str()] {
        site(dir, &format!("github:you/theme@{version}"));
        let out = run(dir, &["build", "--strict"], &env);
        assert!(out.status.success() && text(&out).contains(&format!("(commit {commit})")), "{}", text(&out));
        assert!(page(dir).contains("<i>Hello</i>") && page(dir).contains("class=\"side\""));
        // The second time there is nothing to fetch.
        std::fs::remove_dir_all(dir.join("_site")).unwrap();
        assert!(!build(dir).contains("fetched"));
        assert!(page(dir).contains("<i>Hello</i>"));
    }
    assert_eq!(std::fs::read_to_string(dir.join(".ombryt/.gitignore")).unwrap(), "*\n");
    assert!(!dir.join(".ombryt/themes/github.com/you/theme@v1/.git").exists());

    // A branch can change, and a theme does not decide where a site is written.
    for (version, error) in [("main", "has to be a tag"), ("v3", "[build] in theme.toml")] {
        site(dir, &format!("github:you/theme@{version}"));
        let out = run(dir, &["build"], &env);
        assert!(!out.status.success() && text(&out).contains(error), "{}", text(&out));
    }
}

#[test]
fn templates_stay_in_their_directories() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    write(dir, "secret.txt", "secret");
    for name in
        [dir.join("secret.txt").display().to_string(), "../../secret.txt".into(), "theme/../../secret.txt".into()]
    {
        let name = name.replace('\\', "/");
        write(dir, "src/_includes/head.html", &format!("{{% include {name:?} ignore missing %}}"));
        build(dir);
        assert!(!page(dir).contains("secret"), "{name}");
    }
}

#[test]
fn every_builtin_theme_builds_a_starter() {
    let tmp = tempfile::tempdir().unwrap();
    for name in ["docs", "book", "slate", "terminal", "contrast", "compact"] {
        let dir = tmp.path().join(name);
        let out = run(tmp.path(), &["init", name, "--theme", name], &[]);
        assert!(out.status.success() && text(&out).contains("workflows/docs.yml"), "{}", text(&out));
        let config = std::fs::read_to_string(dir.join("ombryt.toml")).unwrap();
        assert!(config.contains(&format!("theme = {name:?}")), "{config}");
        build(&dir);
        let html = page(&dir);
        assert!(html.contains("<nav class=\"menu\""), "{html}");
        // The theme's own stylesheet comes after that of the docs theme.
        assert_eq!(html.matches("--accent: #").count(), if name == "docs" { 2 } else { 4 }, "{name}");
    }
}

#[test]
fn a_product_page_in_every_theme() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    run(dir, &["init", "--theme", "product"], &[]);
    let config = std::fs::read_to_string(dir.join("ombryt.toml")).unwrap();
    write(dir, "src/plain.md", "---\ntitle: Plain\ncta: false\n---\n\nText.\n");
    write(dir, "src/lead.md", "---\ntitle: Lead\ncta: false\nlead: In *short*.\n---\n\nText.\n");
    write(
        dir,
        "src/cards.jinja",
        "---\ntitle: Cards\ncta: false\n---\n{% from \"blocks.html\" import cards %}{{ cards([{ \"title\": \"A\" }], 2) }}",
    );
    write(dir, "src/panels.md", "---\ntitle: Panels\ncta: false\n---\n\n<div class=\"panels\">\n\nText.\n\n</div>\n");
    for name in ["docs", "book", "slate", "terminal", "contrast", "compact"] {
        write(dir, "ombryt.toml", &config.replace("\"product\"", &format!("{name:?}")));
        let out = run(dir, &["build", "--strict"], &[]);
        assert!(out.status.success(), "{name}: {}", text(&out));
        let html = page(dir);
        assert!(html.contains("class=\"front\"") && html.contains("<section class=\"cta\""), "{name}: {html}");
        // The layout's stylesheet is before the theme's own, which can change it.
        let (layout, theme) = (html.find("--product-width: ").unwrap(), html.rfind("--accent: #").unwrap());
        assert!(name == "docs" || layout < theme, "{name}");
        // Only pages that need the stylesheet and the script have them.
        for (page, needs) in [("plain", false), ("lead", true), ("cards", true), ("panels", true)] {
            let html = std::fs::read_to_string(dir.join(format!("_site/{page}/index.html"))).unwrap();
            assert_eq!(html.contains("--product-width: "), needs, "{name}, {page}");
            assert_eq!(html.contains("/theme/product.js"), needs, "{name}, {page}");
        }
    }
    let lead = std::fs::read_to_string(dir.join("_site/lead/index.html")).unwrap();
    assert!(lead.contains("<p class=\"lead\">In <em>short</em>.</p>"), "{lead}");
}

/// The contrast between two `#rrggbb` colours, as WCAG counts it.
fn contrast(a: &str, b: &str) -> f64 {
    let light = |hex: &str| {
        let part = |i: usize| {
            let v = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5)
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn code_is_readable_on_its_background() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    build(dir);
    // The first --code-bg is for light mode and the second for dark; the highlight stylesheet has them the other way.
    let read = |path: &str| std::fs::read_to_string(dir.join("_site").join(path)).unwrap();
    let theme = read("theme/docs.css");
    let backgrounds: Vec<&str> = theme.split("--code-bg: ").skip(1).map(|s| &s[..7]).collect();
    let css = read("css/highlight.css");
    let (dark, light) = css.split_once("@media").unwrap();
    assert_eq!(backgrounds.len(), 2);
    for (css, background) in [(light, backgrounds[0]), (dark, backgrounds[1])] {
        let mut colours = 0;
        for rule in css.split('}').filter(|r| !r.contains("invalid")) {
            let Some((_, colour)) = rule.split_once("\n color: ") else { continue };
            let ratio = contrast(&colour[..7], background);
            assert!(ratio >= 4.5, "{ratio:.2} on {background}: {rule}");
            colours += 1;
        }
        assert!(colours > 5, "{css}");
    }
}

#[test]
fn a_product_site() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let out = run(dir, &["init", "--theme", "product"], &[]);
    assert!(out.status.success() && text(&out).contains("workflows/docs.yml"), "{}", text(&out));
    assert!(std::fs::read_to_string(dir.join("ombryt.toml")).unwrap().contains("theme = \"product\""));
    let url = ["build", "--strict", "--url", "https://example.com/app"];
    let out = run(dir, &url, &[]);
    assert!(out.status.success(), "{}", text(&out));
    let html = page(dir);
    for part in [
        "<main id=\"_main\" class=\"front\">",
        "New release · <span data-release>v1.0.0</span>",
        "<a class=\"button\" href=\"/app/guide/installation/\">Get started</a>",
        "<svg class=\"icon\"",
        "<figure data-label=\"Overview\" class=\"with-phone\">",
        "src=\"/app/img/overview.svg\"",
        "\"@type\": \"FAQPage\"",
        "\"softwareVersion\": \"1.0.0\"",
        "<section class=\"cta\"",
    ] {
        assert!(html.contains(part), "{part}: {html}");
    }
    assert_eq!(html.matches("application/ld+json").count(), 1);
    assert!(!html.contains("data-github"), "nothing is asked of GitHub unless the site says so");
    // What is in the front matter is in the markdown and the search too.
    let read = |path: &str| std::fs::read_to_string(dir.join("_site").join(path)).unwrap();
    for file in ["index.md", "llms-full.txt"] {
        let text = read(file);
        for part in [
            "# My Project\n\n**One thing, done well** On your own computer.",
            "- [Get started](https://example.com/app/guide/installation.md)",
            "- **Fast**: Say how fast",
            "![The overview, with a list and a chart](https://example.com/app/img/overview.svg)",
            "my-project init",
            "### Is it free?\n\nYes, and",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
    }
    assert!(read("search.json").contains("Is it free? Yes, and"), "{}", read("search.json"));
    // The guide that comes with the docs theme's starter, on this theme.
    let guide = std::fs::read_to_string(dir.join("_site/guide/usage/index.html")).unwrap();
    assert!(guide.contains("<nav class=\"menu\"") && guide.contains("<section class=\"cta\""), "{guide}");

    // A section, an icon and images of the site's own. The text comes last without a section for it.
    write(dir, "src/_data.yaml", "github: you/app\nversion: 2.0.0\n");
    write(dir, "src/_includes/section-numbers.html", "<b>{{ s.items | sum }}</b>");
    write(dir, "src/_includes/icon-boat.html", "<svg id=\"boat\"/>");
    write(
        dir,
        "src/index.md",
        "---\ntitle: App\nlayout: product.html\nhero:\n  image: { src: /img/a.b.png, alt: \"\", widths: [800, 1600], formats: [webp] }\n\
         sections:\n  - { type: numbers, items: [1, 2] }\n  - { type: cards, items: [{ title: Sea, icon: boat }] }\n---\n\nThe text.\n",
    );
    for file in ["a.b.png", "a.b-800.webp", "a.b-1600.webp"] {
        write(dir, &format!("src/img/{file}"), "");
    }
    let out = run(dir, &["build", "--strict"], &[]);
    assert!(out.status.success(), "{}", text(&out));
    let html = page(dir);
    assert!(html.contains("<h1>App</h1>") && html.contains("<b>3</b>") && html.contains("id=\"boat\""), "{html}");
    assert!(html.contains("srcset=\"/img/a.b-800.webp 800w, /img/a.b-1600.webp 1600w\""), "{html}");
    assert!(html.find("id=\"boat\"") < html.find("<p>The text.</p>") && html.contains("The text."), "{html}");
    assert!(html.contains(" data-github=\"you/app\"") && !html.contains("FAQPage"), "{html}");

    // A name that is wrong does not go unnoticed.
    for (right, wrong) in [("type: numbers", "type: nmbers"), ("icon: boat", "icon: baot")] {
        let index = std::fs::read_to_string(dir.join("src/index.md")).unwrap();
        write(dir, "src/index.md", &index.replace(right, wrong));
        let out = run(dir, &["build"], &[]);
        assert!(!out.status.success() && text(&out).contains(&wrong[6..]), "{}", text(&out));
        write(dir, "src/index.md", &index);
    }
}

#[test]
fn the_markdown_of_a_layout() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    write(dir, "src/_includes/recipe.html", "---\nlayout: page.html\n---\n{{ items | join(', ') }}{{ content }}");
    write(dir, "src/soup.md", "---\ntitle: Soup\nlayout: recipe.html\nitems: [salt & pepper]\n---\n\nBoil *it*.\n");
    let read = |path: &str| std::fs::read_to_string(dir.join("_site").join(path)).unwrap();
    build(dir);
    assert!(read("soup.md").ends_with("# Soup\n\nBoil *it*.\n") && !read("search.json").contains("pepper"));
    let before = read("index.md");

    write(dir, "src/_includes/recipe.md", "{% for i in items %}- {{ i }}\n{% endfor %}\n{{ content }}");
    build(dir);
    assert!(read("soup.md").ends_with("# Soup\n\n- salt & pepper\n\nBoil *it*.\n"), "{}", read("soup.md"));
    assert!(read("search.json").contains("salt & pepper Boil it."), "{}", read("search.json"));
    assert!(!read("soup/index.html").contains("<li>salt") && read("index.md") == before);

    write(dir, "src/_includes/recipe.md", "{% for %}");
    let out = run(dir, &["build"], &[]);
    assert!(!out.status.success() && text(&out).contains("recipe.md"), "{}", text(&out));
}

#[test]
fn headings_do_not_have_the_ids_of_the_theme() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    site(dir, "docs");
    let headings = "## Search\n\n## Results\n\n## Menu\n\n## CTA\n\n## Main\n";
    write(dir, "src/index.md", &format!("---\ntitle: Home\ncta: {{ title: Go }}\n---\n\n{headings}"));
    build(dir);
    let html = page(dir);
    let ids: Vec<&str> = html.split(" id=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect();
    for id in ["search", "results", "menu", "cta", "main"] {
        assert_eq!(ids.iter().filter(|i| **i == id).count(), 1, "{id}: {ids:?}");
        assert!(ids.contains(&format!("_{id}").as_str()), "{id}: {ids:?}");
    }
}
