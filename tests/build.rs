//! Builds the starter site (`ombryt init`) and checks the output end to end.

use std::path::Path;
use std::process::Command;

fn ombryt(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_ombryt")).arg("-C").arg(dir).args(args).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "ombryt {args:?} failed:\n{text}");
    text
}

fn read(dir: &Path, path: &str) -> String {
    std::fs::read_to_string(dir.join("_site").join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn starter_site_builds_cleanly() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init"]);
    let report = ombryt(dir, &["build", "--strict"]);
    assert!(!report.contains("warning"), "{report}");

    let post = read(dir, "posts/hello-world/index.html");
    assert!(post.contains("<h1>Hello, world</h1>"));
    assert!(post.contains("<h2 id=\"code\">Code</h2>"));
    assert!(post.contains("class=\"language-rust\""));
    assert!(post.contains("property=\"og:title\""));
    assert!(post.contains("January 1, 2026"));
    assert!(!post.contains("rel=\"stylesheet\" href=\"/css/style.css\""), "style.css is inlined");

    assert!(post.contains("\"keywords\":\"meta\"") && post.contains("\"publisher\":{"), "{post}");
    let index = read(dir, "llms.txt");
    assert!(index.contains("Full text of all pages: https://example.com/llms-full.txt\n"), "{index}");
    assert!(index.contains("## Feeds\n\n- [RSS feed](https://example.com/feed.rss)\n"), "{index}");

    let archive = read(dir, "archive/meta/index.html");
    assert!(archive.contains("/posts/hello-world/"));
    assert!(archive.contains("<title>Posts tagged meta · ") && archive.contains("content=\"All posts tagged meta.\""));
    assert!(read(dir, "archive/index.html").contains("<title>Archive · "));
    assert!(read(dir, "404.html").contains("Not found"));
    assert!(read(dir, "feed.rss").contains("<guid isPermaLink=\"true\">https://example.com/posts/hello-world/</guid>"));
    assert!(read(dir, "feed.atom").contains("<entry>"));
    let feed: serde_json::Value = serde_json::from_str(&read(dir, "feed.json")).unwrap();
    assert_eq!(feed["items"][0]["tags"], serde_json::json!(["meta"]));
    let sitemap = read(dir, "sitemap.xml");
    assert!(sitemap.contains("https://example.com/posts/hello-world/") && !sitemap.contains("404"));
    assert!(read(dir, "css/highlight.css").contains(".hl-"));
}

#[test]
fn new_post_and_drafts() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init"]);
    let path = ombryt(dir, &["new", "A draft post", "--draft"]);
    assert!(path.trim().ends_with("_a-draft-post.md"), "{path}");
    ombryt(dir, &["build"]);
    assert!(!dir.join("_site/posts/a-draft-post/index.html").exists());
    ombryt(dir, &["build", "--drafts"]);
    assert!(dir.join("_site/posts/a-draft-post/index.html").exists());
}

#[test]
fn broken_links_fail_strict_builds() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init"]);
    std::fs::write(dir.join("src/posts/2026-01-02_broken.md"), "---\ntitle: Broken\n---\n[x](/nowhere/)\n").unwrap();
    let out =
        Command::new(env!("CARGO_BIN_EXE_ombryt")).arg("-C").arg(dir).args(["build", "--strict"]).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("broken link /nowhere/"));
}

#[test]
fn docs_theme_starter_builds_cleanly() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init", "--theme", "docs"]);
    let report = ombryt(dir, &["build", "--strict"]);
    assert!(!report.contains("warning"), "{report}");
    let page = read(dir, "guide/installation/index.html");
    assert!(page.contains("aria-current=\"page\">Installation</a>"), "the page is marked in the navigation");
    assert!(page.contains("<a href=\"/guide/usage/\">Usage →</a>"), "the next page follows nav_order");
    assert!(page.contains("<style>"), "the theme's stylesheet is inlined");
    assert!(page.contains("<a class=\"skip\" href=\"#_main\">") && page.contains("<main id=\"_main\">"), "a skip link");
    assert!(read(dir, "theme/search.js").contains("search.json"));
    let index: serde_json::Value = serde_json::from_str(&read(dir, "search.json")).unwrap();
    assert_eq!(index["documents"].as_array().unwrap().len(), 4);

    // A project file wins over the theme's.
    std::fs::create_dir_all(dir.join("src/theme")).unwrap();
    std::fs::write(dir.join("src/theme/search.js"), "// mine").unwrap();
    ombryt(dir, &["build"]);
    assert_eq!(read(dir, "theme/search.js"), "// mine");
}

#[test]
fn page_fields_do_not_hide_globals() {
    // `search: false` used to replace the `search` object in that page's templates (issue #3).
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init", "--theme", "docs"]);
    let page = "---\ntitle: Page not found\nurl: /404.html\nnav_exclude: true\nsearch: false\n---\n\nNot here.\n";
    std::fs::write(dir.join("src/404.md"), page).unwrap();
    ombryt(dir, &["build", "--strict"]);
    assert!(read(dir, "404.html").contains("Not here."));
    assert!(!read(dir, "search.json").contains("/404.html"), "the page is left out of the index");
}

#[test]
fn taxonomy_terms_that_slug_the_same_warn() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init"]);
    let post = |name: &str, tag: &str| {
        let text = format!("---\ntitle: {name}\ntags: [post, {tag:?}]\n---\nText.\n");
        std::fs::write(dir.join(format!("src/posts/2026-01-02_{name}.md")), text).unwrap();
    };
    post("one", "C++");
    post("two", "c");
    post("three", "say \"hi\" = it's");
    let report = ombryt(dir, &["build"]);
    assert!(report.contains("taxonomy terms") && report.contains("/archive/c/"), "{report}");
    // A term with quotes, `=` and `'` still finds its pages.
    assert!(read(dir, "archive/say-hi-its/index.html").contains("/posts/three/"));
    let out =
        Command::new(env!("CARGO_BIN_EXE_ombryt")).arg("-C").arg(dir).args(["build", "--strict"]).output().unwrap();
    assert!(!out.status.success());
}

#[test]
fn empty_description_falls_back() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init"]);
    let page = "---\ntitle: Empty\ndescription: \"\"\nintro: The intro.\n---\nText.\n";
    std::fs::write(dir.join("src/posts/2026-01-02_empty.md"), page).unwrap();
    let path = ombryt(dir, &["new", "Fresh"]);
    assert!(!std::fs::read_to_string(path.trim()).unwrap().contains("description"));
    let report = ombryt(dir, &["build", "--strict"]);
    assert!(report.contains(" 1 file "), "{report}");
    assert!(read(dir, "posts/empty/index.html").contains("name=\"description\" content=\"The intro.\""));
    assert!(read(dir, "posts/fresh/index.html").contains("name=\"description\" content=\"Notes on things I build.\""));
    assert!(read(dir, "index.html").contains("property=\"og:title\" content=\"My Site\""));
}

#[test]
fn nav_keeps_children_of_titles_with_apostrophes() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init", "--theme", "docs"]);
    std::fs::write(dir.join("src/new.md"), "---\ntitle: What's new\nnav_order: 9\n---\nNews.\n").unwrap();
    std::fs::write(dir.join("src/new-one.md"), "---\ntitle: Release one\nparent: What's new\n---\nOne.\n").unwrap();
    ombryt(dir, &["build", "--strict"]);
    assert!(read(dir, "index.html").contains(">Release one</a>"));
}

#[test]
fn relative_links_to_source_files() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init", "--theme", "docs"]);
    let page = "---\ntitle: Links\n---\n\n[usage](usage.md) [home][h] ![pic](pic.png) <img src=\"pic.png\">\n\n\
                ## A [setup](installation.md) heading\n\n`[x](usage.md)`\n\n[h]: ../index.md\n";
    std::fs::write(dir.join("src/guide/links.md"), page).unwrap();
    std::fs::write(dir.join("src/guide/pic.png"), "png").unwrap();
    ombryt(dir, &["build", "--strict"]);
    let html = read(dir, "guide/links/index.html");
    assert!(html.contains("<a href=\"/guide/usage/\">usage</a> <a href=\"/\">home</a>"), "{html}");
    assert_eq!(html.matches("src=\"/guide/pic.png\"").count(), 2, "{html}");
    assert!(html.contains("<a href=\"/guide/installation/\">setup</a> heading"), "{html}");
    assert!(html.contains("<code>[x](usage.md)</code>"), "{html}");
}

#[test]
fn a_plain_folder_builds() {
    let tmp = tempfile::tempdir().unwrap();
    let docs = tmp.path().join("docs");
    let write = |path: &str, text: &str| {
        let path = docs.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("README.md", "# My **Tool**\n\n[guide](guide/) [setup](/docs/guide/02-setup.md#on-linux--macos)\n");
    write("guide/02-setup.md", "# Setup\n\n## On Linux & macOS\n\n![pic](../img/pic.png) [home](../README.md)\n");
    write("guide/10-use_it.md", "# My Tool\n\n## Using it\n");
    write("guide/api/deep/README.md", "---\ntitle: Setup\n---\n[up](..)\n");
    write("img/pic.png", "png");
    write("node_modules/x/README.md", "# Not mine\n");
    std::fs::create_dir(tmp.path().join(".git")).unwrap();

    // From the repository's root: a hint, not a site of the whole repository.
    let out = Command::new(env!("CARGO_BIN_EXE_ombryt")).arg("-C").arg(tmp.path()).args(["build"]).output().unwrap();
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("ombryt serve docs"));

    let report = ombryt(tmp.path(), &["build", "docs", "--strict"]);
    // The four files, and index pages for guide/ and guide/api/.
    assert!(report.contains("built 6 pages and 1 file "), "{report}");
    let home = read(&docs, "index.html");
    assert!(home.contains("<title>My Tool</title>"), "{home}");
    assert_eq!(home.matches("<h1").count(), 1, "{home}");
    assert!(home.contains("<a href=\"/guide/02-setup/#on-linux--macos\">setup</a>"), "{home}");
    let nav: Vec<&str> = home[home.find("<div class=\"side\"").unwrap()..home.find("<main").unwrap()]
        .split("<a href=\"")
        .skip(1)
        .map(|a| &a[..a.find("</a>").unwrap()])
        .collect();
    let expected = [
        "/\" aria-current=\"page\">My Tool",
        "/guide/\">Guide",
        "/guide/02-setup/\">Setup",
        "/guide/10-use-it/\">Use it",
        "/guide/api/\">Api",
        "/guide/api/deep/\">Setup",
    ];
    assert_eq!(nav, expected);
    assert!(read(&docs, "guide/index.html").contains("<li><a href=\"/guide/10-use-it/\">Use it</a></li>"));

    // Settings can be added without spelling out the rest; the config file is not published.
    write("ombryt.toml", "[site]\ntitle = \"Named\"\n");
    ombryt(&docs, &["build", "--strict"]);
    assert!(read(&docs, "guide/02-setup/index.html").contains("<title>Setup · Named</title>"));
    assert!(!docs.join("_site/ombryt.toml").exists() && !docs.join("_site/_site").exists());
}

#[test]
fn a_folder_with_markdown_only_in_subfolders() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("content");
    for (path, text) in [("commands/npm-install.md", "# npm install\n"), ("using/scripts.md", "# Scripts\n")] {
        std::fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
        std::fs::write(dir.join(path), text).unwrap();
    }
    let report = ombryt(tmp.path(), &["build", "content"]);
    // The two files, and index pages for the folder and its two subfolders.
    assert!(report.contains("built 5 pages"), "{report}");
    assert!(read(&dir, "commands/npm-install/index.html").contains("<h1 id=\"npm-install\">"));

    // The root of a repository is not a folder of documentation because there is markdown somewhere in it.
    std::fs::create_dir(dir.join(".git")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ombryt")).arg("-C").arg(&dir).args(["build"]).output().unwrap();
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("ombryt serve <folder>"));
}

#[test]
fn a_build_without_an_address_says_so() {
    for args in [&["init"][..], &["init", "--theme", "docs"]] {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        ombryt(dir, args);
        let config = std::fs::read_to_string(dir.join("ombryt.toml")).unwrap();
        assert!(!ombryt(dir, &["build"]).contains("site.url is not set"));
        // By lines: a checkout on Windows may have other line endings.
        let without: Vec<&str> = config.lines().filter(|l| *l != "url = \"https://example.com\"").collect();
        assert!(without.len() < config.lines().count());
        std::fs::write(dir.join("ombryt.toml"), without.join("\n")).unwrap();
        assert!(ombryt(dir, &["build"]).contains("warning: site.url is not set"));
        assert!(!read(dir, "index.html").contains("rel=\"canonical\""));
        assert!(!ombryt(dir, &["build", "--url", "https://example.org"]).contains("site.url is not set"));
        assert!(read(dir, "index.html").contains("rel=\"canonical\" href=\"https://example.org/\""));
    }
}

#[test]
fn a_site_under_a_path() {
    // Every link of both starters, from the root in themes and templates, has to get the path.
    for args in [&["init"][..], &["init", "--theme", "docs"]] {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        ombryt(dir, args);
        ombryt(dir, &["build", "--strict", "--url", "https://u.github.io/repo"]);
        for entry in walkdir::WalkDir::new(dir.join("_site")).into_iter().flatten() {
            if entry.path().extension().is_none_or(|e| e != "html") {
                continue;
            }
            let html = std::fs::read_to_string(entry.path()).unwrap();
            for attr in ["href=\"/", "src=\"/"] {
                for (i, _) in html.match_indices(attr) {
                    let link = &html[i + attr.len() - 1..];
                    assert!(link.starts_with("/repo/"), "{}: {}", entry.path().display(), &link[..40]);
                }
            }
            // The page for missing addresses has no address of its own.
            let missing = entry.path().ends_with("404.html");
            assert_eq!(html.contains("rel=\"canonical\" href=\"https://u.github.io/repo/"), !missing, "{html}");
        }
    }
}

#[cfg(unix)]
#[test]
fn symbolic_links() {
    let tmp = tempfile::tempdir().unwrap();
    let docs = tmp.path().join("docs");
    std::fs::create_dir_all(docs.join("src")).unwrap();
    std::fs::write(docs.join("src/tool.js"), "").unwrap();
    std::fs::write(tmp.path().join("README.md"), "# Linked\n").unwrap();
    std::os::unix::fs::symlink("../README.md", docs.join("index.md")).unwrap();
    std::os::unix::fs::symlink("../GONE.md", docs.join("gone.md")).unwrap();
    std::os::unix::fs::symlink("..", docs.join("loop")).unwrap();
    let report = ombryt(tmp.path(), &["build", "docs"]);
    assert!(report.contains("gone.md: skipped, a symbolic link to a missing file"), "{report}");
    assert!(report.contains("loop: skipped, a symbolic link to a directory"), "{report}");
    assert!(read(&docs, "index.html").contains("<title>Linked</title>"));
}

#[test]
fn markdown_and_tags_for_machines() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init", "--theme", "docs"]);
    let write = |path: &str, text: &str| std::fs::write(dir.join(path), text).unwrap();
    write("src/hidden.md", "---\ntitle: Hidden\nrobots: noindex\n---\nSecret.\n");
    write(
        "src/post.md",
        "---\ntitle: A </script> post\ndate: 2026-01-02\nauthor: Guest\nintro: See [me](x.png).\nmetas:\n  image: /x.png\n---\nText.\n",
    );
    write("src/x.png", "");
    ombryt(dir, &["build", "--strict", "--url", "https://docs.test"]);

    let index = read(dir, "llms.txt");
    assert!(index.contains("\n## Guide\n") && index.contains("](https://docs.test/guide/installation.md)"), "{index}");
    assert!(!index.contains("Hidden") && !read(dir, "sitemap.xml").contains("hidden"));
    assert!(
        read(dir, "guide/installation.md")
            .starts_with("URL: https://docs.test/guide/installation/\n\n# Installation\n")
    );
    assert_eq!(read(dir, "guide/installation.md"), read(dir, "guide/installation/index.md"));
    assert!(read(dir, "llms-full.txt").contains("URL: https://docs.test/guide/installation/\n"));
    assert_eq!(read(dir, "robots.txt"), "User-agent: *\nAllow: /\n\nSitemap: https://docs.test/sitemap.xml\n");

    let ld = |path: &str| -> serde_json::Value {
        let html = read(dir, path);
        assert_eq!(html.matches("rel=\"canonical\"").count(), 1);
        let (_, rest) = html.split_once("<script type=\"application/ld+json\">").unwrap();
        serde_json::from_str(rest.split_once("</script>").unwrap().0).unwrap()
    };
    assert_eq!(ld("index.html")["@graph"][0]["@type"], "WebSite");
    let post = ld("post/index.html");
    assert_eq!(post["@graph"][0]["headline"], "A </script> post");
    assert_eq!(post["@graph"][0]["author"], serde_json::json!({"@type": "Person", "name": "Guest"}));
    assert_eq!(post["@graph"][0]["dateModified"], "2026-01-02T00:00:00Z");
    assert!(read(dir, "llms-full.txt").contains("URL: https://docs.test/post/\nDate: 2026-01-02\n\n# A"));
    assert!(
        read(dir, "post.md")
            .starts_with("URL: https://docs.test/post/\nDate: 2026-01-02\n\n# A </script> post\n\nSee [me]")
    );
    assert_eq!(post["@graph"][0]["image"], "https://docs.test/x.png");
    let page = read(dir, "guide/installation/index.html");
    assert!(page.contains("aria-label=\"Breadcrumb\"><a href=\"/guide/\">Guide</a></nav>"), "{page}");
    let crumbs = &ld("guide/installation/index.html")["@graph"][0]["itemListElement"];
    assert_eq!((&crumbs[0]["name"], &crumbs[0]["item"]), (&"Guide".into(), &"https://docs.test/guide/".into()));
    assert_eq!(crumbs[1]["name"], "Installation");
    assert!(
        read(dir, "guide/installation/index.html")
            .contains("type=\"text/markdown\" href=\"https://docs.test/guide/installation.md\"")
    );
    assert!(page.contains("<link rel=\"describedby\" href=\"https://docs.test/llms.txt\">"), "{page}");
    let hidden = read(dir, "hidden/index.html");
    assert!(!hidden.contains("rel=\"describedby\""));
    assert!(hidden.contains("name=\"robots\" content=\"noindex\"") && !hidden.contains("text/markdown"));
    assert!(!dir.join("_site/humans.txt").exists());

    // The project's own files win; under a path there is no robots.txt, as nobody reads it there.
    write("src/robots.txt", "mine");
    write("src/llms.txt", "mine");
    let toml = std::fs::read_to_string(dir.join("ombryt.toml")).unwrap();
    write("ombryt.toml", &format!("{toml}\n[metas]\nhumans = true\n"));
    ombryt(dir, &["build", "--strict", "--url", "https://docs.test"]);
    assert_eq!((read(dir, "robots.txt"), read(dir, "llms.txt")), ("mine".into(), "mine".into()));
    assert!(read(dir, "humans.txt").contains("Built with: ombryt"));
    std::fs::remove_file(dir.join("src/robots.txt")).unwrap();
    ombryt(dir, &["build", "--strict", "--url", "https://u.github.io/repo"]);
    assert!(!dir.join("_site/robots.txt").exists());
}

#[test]
fn aliases_are_pages_that_lead_on() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    ombryt(dir, &["init", "--theme", "docs"]);
    let write = |path: &str, text: &str| std::fs::write(dir.join("src").join(path), text).unwrap();
    write("new.md", "---\ntitle: New & better\naliases: [/old/, /older.html, /oldest]\n---\n\n[self](/old/)\n");
    ombryt(dir, &["build", "--strict", "--url", "https://u.github.io/repo"]);
    for path in ["old/index.html", "older.html", "oldest/index.html"] {
        let html = read(dir, path);
        for part in [
            "<title>New &amp; better</title>",
            "<link rel=\"canonical\" href=\"https://u.github.io/repo/new/\">",
            "<meta name=\"robots\" content=\"noindex\">",
            "<meta http-equiv=\"refresh\" content=\"0; url=/repo/new/\">",
            "<a href=\"/repo/new/\">New &amp; better</a>",
        ] {
            assert!(html.contains(part), "{path} has no {part}: {html}");
        }
    }
    for path in ["sitemap.xml", "search.json", "llms.txt"] {
        assert!(!read(dir, path).contains("old"), "{path}");
    }

    // An address that is taken, by a page or by another alias, and one that is not from the root.
    write("other.md", "---\ntitle: Other\naliases: [/new/, /old/, old.html]\n---\n");
    let config = std::fs::read_to_string(dir.join("ombryt.toml")).unwrap();
    assert!(config.contains("strict_links = true"));
    let lenient: Vec<&str> = config.lines().filter(|l| !l.contains("strict_links")).collect();
    std::fs::write(dir.join("ombryt.toml"), lenient.join("\n")).unwrap();
    let report = ombryt(dir, &["build"]);
    for problem in [
        "other.md: the alias /new/ is already a page, a file or the alias of another page; it is left out",
        "other.md: the alias /old/ is already a page",
        "other.md: the alias old.html must start with /",
    ] {
        assert!(report.contains(problem), "{problem}: {report}");
    }
    assert!(read(dir, "old/index.html").contains("url=/new/") && read(dir, "new/index.html").contains("<h1"));
    let out =
        Command::new(env!("CARGO_BIN_EXE_ombryt")).arg("-C").arg(dir).args(["build", "--strict"]).output().unwrap();
    assert!(!out.status.success());
}

#[test]
fn links_out_of_the_source_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    for dir in [".git", "docs/guide", "examples", "img"] {
        std::fs::create_dir_all(repo.join(dir)).unwrap();
    }
    let write = |path: &str, text: &str| std::fs::write(repo.join(path), text).unwrap();
    write("CONTRIBUTING.md", "# Contributing\n");
    write("img/a b.png", "");
    write("docs/README.md", "# Home\n");
    write(
        "docs/guide/use.md",
        "# Use\n\n[c](../../CONTRIBUTING.md#tests) [e](../../examples/) ![i](../../img/a%20b.png)\n",
    );
    let docs = repo.join("docs");
    let report = ombryt(&docs, &["build"]);
    assert!(
        report.contains("broken link ../../CONTRIBUTING.md#tests") && report.contains("set build.repo_url"),
        "{report}"
    );

    let toml = "[site]\nurl = \"https://x.test\"\n[build]\nrepo_url = \"https://github.com/u/r/blob/main/\"\n";
    write("docs/ombryt.toml", toml);
    ombryt(&docs, &["build", "--strict"]);
    for page in ["guide/use/index.html", "guide/use.md"] {
        let text = read(&docs, page);
        for url in ["blob/main/CONTRIBUTING.md#tests", "tree/main/examples", "raw/main/img/a%20b.png"] {
            assert!(text.contains(&format!("https://github.com/u/r/{url}")), "{url}: {text}");
        }
    }
    write("docs/guide/gone.md", "[x](../../GONE.md)\n");
    let report = ombryt(&docs, &["build"]);
    assert!(report.contains("broken link ../../GONE.md") && !report.contains("repo_url"), "{report}");
}

#[test]
fn the_repository_of_a_plain_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let docs = repo.join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::write(repo.join("SECURITY.md"), "# Security\n").unwrap();
    std::fs::write(docs.join("README.md"), "# Home\n\n[s](../SECURITY.md#reporting)\n").unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git").arg("-C").arg(repo).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    git(&["init", "-q"]);
    git(&["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(&["remote", "add", "origin", "git@github.com:you/project.git"]);
    ombryt(&docs, &["build", "--strict", "--url", "https://x.test"]);
    let link = "href=\"https://github.com/you/project/blob/main/SECURITY.md#reporting\"";
    assert!(read(&docs, "index.html").contains(link), "{}", read(&docs, "index.html"));

    // Pages can be edited where they are, in the docs theme. Not a page that is made for a directory.
    std::fs::create_dir_all(docs.join("guide")).unwrap();
    std::fs::write(docs.join("guide/a b.md"), "# Use\n").unwrap();
    ombryt(&docs, &["build", "--strict", "--url", "https://x.test"]);
    let edit = "<p class=\"edit\"><a href=\"https://github.com/you/project/edit/main/docs/";
    assert!(read(&docs, "index.html").contains(&format!("{edit}README.md\">Edit this page</a>")));
    assert!(read(&docs, "guide/a-b/index.html").contains(&format!("{edit}guide/a%20b.md\">")));
    assert!(!read(&docs, "guide/index.html").contains("class=\"edit\""));
    std::fs::write(docs.join("_data.yaml"), "edit_link: false\n").unwrap();
    ombryt(&docs, &["build", "--strict", "--url", "https://x.test"]);
    assert!(!read(&docs, "index.html").contains("class=\"edit\""));
    std::fs::remove_file(docs.join("_data.yaml")).unwrap();
    std::fs::remove_dir_all(docs.join("guide")).unwrap();

    // The setting wins, and a remote that is not GitHub or GitLab gives no address.
    std::fs::write(docs.join("ombryt.toml"), "[build]\nrepo_url = \"https://example.com/src\"\n").unwrap();
    ombryt(&docs, &["build", "--strict", "--url", "https://x.test"]);
    assert!(read(&docs, "index.html").contains("href=\"https://example.com/src/SECURITY.md#reporting\""));
    assert!(!read(&docs, "index.html").contains("class=\"edit\""), "only where the address has /blob/");
    std::fs::remove_file(docs.join("ombryt.toml")).unwrap();
    git(&["remote", "set-url", "origin", "https://git.example.com/you/project.git"]);
    let report = ombryt(&docs, &["build", "--url", "https://x.test"]);
    assert!(
        report.contains("broken link ../SECURITY.md#reporting") && report.contains("set build.repo_url"),
        "{report}"
    );
}

#[test]
fn dates_from_git() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    let docs = repo.join("docs");
    std::fs::create_dir_all(docs.join("guide")).unwrap();
    let write = |path: &str, text: &str| std::fs::write(repo.join(path), text).unwrap();
    let git = |args: &[&str], day: &str| {
        let out = Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"])
            .args(args)
            .env("GIT_COMMITTER_DATE", format!("{day}T12:00:00Z"))
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    write("docs/README.md", "# Home\n");
    write("docs/guide/å b.md", "# Use\n");
    write("docs/own.md", "---\nupdated: 2020-05-06\n---\n# Own\n");
    write("docs/ahead.md", "---\ndate: 2030-01-01\n---\n# Ahead\n");
    git(&["init", "-q"], "2026-01-01");
    git(&["add", "."], "2026-01-01");
    git(&["commit", "-q", "-m", "one"], "2026-01-01");
    write("docs/README.md", "# Home\n\nMore.\n");
    git(&["commit", "-q", "-a", "-m", "two"], "2026-03-04");
    write("CHANGELOG.md", "Not a page.\n");
    git(&["add", "."], "2026-04-05");
    git(&["commit", "-q", "-m", "three"], "2026-04-05");
    write("docs/new.md", "# New\n");

    let url = ["build", "--strict", "--url", "https://x.test"];
    let report = ombryt(&docs, &url);
    assert!(!report.contains("warning"), "{report}");
    let shown = |dir: &Path, path: &str| {
        let html = read(dir, path);
        html.split_once("<p class=\"updated\">").map(|(_, rest)| rest.split_once("</p>").unwrap().0.to_string())
    };
    let is = |time: &str, day: &str| Some(format!("Last updated <time datetime=\"{time}\">{day}</time>"));
    assert_eq!(shown(&docs, "index.html"), is("2026-03-04T12:00:00Z", "March 4, 2026"));
    assert_eq!(shown(&docs, "guide/å-b/index.html"), is("2026-01-01T12:00:00Z", "January 1, 2026"));
    assert_eq!(shown(&docs, "own/index.html"), is("2020-05-06T00:00:00Z", "May 6, 2020"));
    for undated in ["new/index.html", "guide/index.html", "ahead/index.html"] {
        assert_eq!(shown(&docs, undated), None, "{undated}");
    }
    assert!(read(&docs, "sitemap.xml").contains("<loc>https://x.test/</loc><lastmod>2026-03-04</lastmod>"));
    assert!(read(&docs, "guide/å-b/index.html").contains("\"dateModified\":\"2026-01-01T12:00:00Z\""));
    assert!(read(&docs, "guide/å-b.md").contains("\nUpdated: 2026-01-01\n"));

    // A shallow clone would date every page to its last commit.
    let from = format!("file://{}", repo.canonicalize().unwrap().display()).replace("\\\\?\\", "/").replace('\\', "/");
    git(&["clone", "-q", "--depth=1", &from, "../shallow"], "2026-04-05");
    let shallow = tmp.path().join("shallow/docs");
    assert!(ombryt(&shallow, &url).contains("fetch-depth: 0"));
    assert_eq!(shown(&shallow, "index.html"), None);
    assert!(shown(&shallow, "own/index.html").is_some());

    write("docs/ombryt.toml", "[build]\ngit_dates = false\n");
    ombryt(&docs, &url);
    assert_eq!(shown(&docs, "index.html"), None);
}

#[test]
fn a_folder_written_for_another_generator() {
    let tmp = tempfile::tempdir().unwrap();
    let docs = tmp.path().join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::write(docs.join("README.md"), "# Home\n").unwrap();
    let url = ["build", "--url", "https://x.test"];
    assert!(!ombryt(&docs, &url).contains("note:"));
    for (file, says) in [
        (
            "mkdocs.yml",
            "note: this folder looks written for MkDocs: what MkDocs adds to markdown is shown as text \
                        here; `migrate.py` moves a site: https://ombryt.56k.guru/guide/migrating-from-mkdocs/\n",
        ),
        ("docs/_config.yml", "written for Jekyll"),
        (
            "docs/conf.py",
            "note: this folder looks written for Sphinx: what Sphinx adds to markdown is shown as text here\n",
        ),
    ] {
        std::fs::write(tmp.path().join(file), "").unwrap();
        let report = ombryt(&docs, &url);
        assert!(report.contains(says) && report.matches("note:").count() == 1, "{file}: {report}");
        std::fs::remove_file(tmp.path().join(file)).unwrap();
    }

    // A project of its own says nothing about the files that are left.
    std::fs::write(tmp.path().join("mkdocs.yml"), "").unwrap();
    std::fs::create_dir_all(docs.join("src")).unwrap();
    std::fs::rename(docs.join("README.md"), docs.join("src/index.md")).unwrap();
    std::fs::write(docs.join("ombryt.toml"), "[build]\ntheme = \"docs\"\n").unwrap();
    assert!(!ombryt(&docs, &url).contains("note:"));
}

#[test]
fn include_hidden_files() {
    let tmp = tempfile::tempdir().unwrap();
    let docs = tmp.path().join("docs");
    std::fs::create_dir_all(docs.join(".well-known/_x")).unwrap();
    let write = |path: &str, text: &str| std::fs::write(docs.join(path), text).unwrap();
    write("index.md", "# Home\n");
    write("_redirects", "/a /b\n");
    write("_other", "");
    write(".well-known/security.txt", "");
    write(".well-known/_x/y.txt", "");
    let report = ombryt(&docs, &["build"]);
    assert!(report.contains("_redirects: skipped") && report.contains(".well-known: skipped"), "{report}");
    assert!(!report.contains("_other"), "{report}");

    write(
        "ombryt.toml",
        "[build]\ninclude = [\"_redirects\", \"/.well-known/security.txt\", \"_gone\"]\n[search]\nindex = \"\"\n",
    );
    let report = ombryt(&docs, &["build"]);
    assert!(!report.contains("skipped") && report.contains("build.include: _gone does not exist"), "{report}");
    let site = docs.join("_site");
    assert!(site.join("_redirects").exists() && site.join(".well-known/security.txt").exists());
    assert!(!site.join("_other").exists() && !site.join(".well-known/_x").exists());
    // Without an index there is nothing to search.
    assert!(!read(&docs, "index.html").contains("id=\"search\""));
    write("ombryt.toml", "[build]\nignore = [\"_redirects\", \".well-known\"]\n[search]\nindex = \"/s/i.json\"\n");
    assert!(!ombryt(&docs, &["build"]).contains("skipped"));
    assert!(read(&docs, "index.html").contains("data-index=\"/s/i.json\""));
}

#[test]
fn link_problems_name_the_file_and_the_line() {
    let tmp = tempfile::tempdir().unwrap();
    let docs = tmp.path().join("docs");
    std::fs::create_dir_all(docs.join("guide")).unwrap();
    std::fs::write(docs.join("README.md"), "# Home\n\n## Start\n").unwrap();
    let text = "---\ntitle: Use\n---\n\nSee [this](missing.md),\n[that](../README.md#nowhere) and [the start](../README.md#start).\n";
    std::fs::write(docs.join("guide/use.md"), text).unwrap();
    let run = |args: &[&str], actions: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ombryt"));
        command.arg("-C").arg(&docs).args(args).args(["--url", "https://x.test"]);
        command.env("GITHUB_ACTIONS", if actions { "true" } else { "" }).env("GITHUB_WORKSPACE", tmp.path());
        let out = command.output().unwrap();
        (
            out.status.success(),
            format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)),
        )
    };
    let (ok, report) = run(&["build"], false);
    assert!(ok && !report.contains("::"), "{report}");
    for line in ["/docs/guide/use.md:5: broken link missing.md\n", "/docs/guide/use.md:6: no #nowhere in /#nowhere\n"] {
        assert!(report.contains(line), "{line}: {report}");
    }
    assert!(report.contains("2 warnings"), "{report}");

    // In GitHub Actions they are also annotations, on the file as the repository has it.
    let (ok, report) = run(&["build"], true);
    assert!(ok && report.contains("::warning file=docs/guide/use.md,line=5::broken link missing.md\n"), "{report}");
    let (ok, report) = run(&["build", "--strict"], true);
    assert!(!ok && report.contains("::error file=docs/guide/use.md,line=6::no #nowhere in /#nowhere\n"), "{report}");
    assert!(report.contains("2 broken links:"), "{report}");
}

#[test]
fn heading_links_in_upper_case() {
    let tmp = tempfile::tempdir().unwrap();
    let docs = tmp.path().join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    let text = "# API\n\n## pino stdSerializers\n\n[Here](#pino-stdSerializers), [there](other.md#The-End), [the same](#api)\nand [nowhere](#Not-Here).\n";
    std::fs::write(docs.join("README.md"), text).unwrap();
    std::fs::write(docs.join("other.md"), "# Other\n\n## The end\n\n[Back](README.md#API)\n").unwrap();
    let report = ombryt(tmp.path(), &["build", "docs", "--url", "https://x.test"]);
    // As on GitHub, such a link leads to the heading. One that names no heading is still a problem.
    let html = read(&docs, "index.html");
    for href in ["href=\"#pino-stdserializers\"", "href=\"/other/#the-end\"", "href=\"#api\"", "href=\"#Not-Here\""] {
        assert!(html.contains(href), "{href}: {html}");
    }
    assert!(read(&docs, "other/index.html").contains("href=\"/#api\""));
    assert!(report.contains("README.md:6: no #Not-Here in #Not-Here") && report.contains("1 warning"), "{report}");
}

#[test]
fn images_get_their_size_from_the_files() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    std::fs::create_dir_all(dir.join("src/_includes")).unwrap();
    std::fs::create_dir_all(dir.join("src/guide/shots")).unwrap();
    let config = "[site]\nurl = \"https://x.test/docs\"\ntitle = \"X\"\n";
    std::fs::write(dir.join("src/_data.yaml"), "layout: base.html\n").unwrap();
    // A layout asks for the size where it wants it.
    let base = "<!doctype html><html><body><img src=\"/logo.png\" alt=\"\">{% set size = \"/logo.png\" | image_size %}\
        <i>{{ size.width }} by {{ size.height }}, {{ \"/guide/broken.png\" | image_size }}, {{ \"/../x.png\" | image_size }}\
        </i>{{ content | safe }}</body></html>";
    std::fs::write(dir.join("src/_includes/base.html"), base).unwrap();
    let png = |width: u32, height: u32| {
        let size = [width.to_be_bytes(), height.to_be_bytes()].concat();
        [b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".as_slice(), &size, b"\x08\x06\0\0\0"].concat()
    };
    std::fs::write(dir.join("src/logo.png"), png(64, 64)).unwrap();
    std::fs::write(dir.join("src/guide/shots/a b.png"), png(800, 600)).unwrap();
    std::fs::write(dir.join("src/guide/wide.png"), png(1200, 300)).unwrap();
    std::fs::write(dir.join("src/guide/broken.png"), "not a picture").unwrap();
    let text = "---\ntitle: Guide\n---\n![One](shots/a%20b.png)\n\n![Two](wide.png)\n\n![Three](broken.png)\n\n\
        <img src=\"wide.png\" width=\"300\" alt=\"Four\"> <img src=\"/logo.png\" loading=\"eager\" alt=\"Five\">\n\n\
        ![Six](https://other.test/far.png)\n";
    std::fs::write(dir.join("src/guide/index.md"), text).unwrap();

    // Not asked for: nothing is added.
    std::fs::write(dir.join("ombryt.toml"), config).unwrap();
    let report = ombryt(dir, &["build"]);
    let html = read(dir, "guide/index.html");
    assert!(!html.contains("height=") && !html.contains("loading=\"lazy\""), "{report}\n{html}");

    std::fs::write(dir.join("ombryt.toml"), format!("{config}[markdown]\nimage_sizes = true\n")).unwrap();
    let report = ombryt(dir, &["build"]);
    let html = read(dir, "guide/index.html");
    for tag in [
        // The first image of the page is loaded at once.
        "<img src=\"shots/a%20b.png\" alt=\"One\" width=\"800\" height=\"600\" />",
        "<img src=\"wide.png\" alt=\"Two\" loading=\"lazy\" decoding=\"async\" width=\"1200\" height=\"300\" />",
        // A file that is no picture, an image that says a size, and one that says how it loads, and one from elsewhere.
        "<img src=\"broken.png\" alt=\"Three\" loading=\"lazy\" decoding=\"async\" />",
        "<img src=\"wide.png\" width=\"300\" alt=\"Four\" loading=\"lazy\" decoding=\"async\">",
        "<img src=\"/docs/logo.png\" loading=\"eager\" alt=\"Five\" width=\"64\" height=\"64\">",
        "<img src=\"https://other.test/far.png\" alt=\"Six\" loading=\"lazy\" decoding=\"async\" />",
        // The layout's own images are the layout's.
        "<body><img src=\"/docs/logo.png\" alt=\"\"><i>64 by 64, , </i>",
    ] {
        assert!(html.contains(tag), "{tag}\n{report}\n{html}");
    }
}

#[test]
fn recommendations_are_no_errors_and_can_be_left_out() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let write = |path: &str, text: &str| std::fs::write(dir.join(path), text).unwrap();
    std::fs::create_dir_all(dir.join("src/_includes")).unwrap();
    let config =
        "[site]\nurl = \"https://x.test\"\ntitle = \"X\"\ndescription = \"The site\"\n[metas]\njson_ld = true\n";
    write("ombryt.toml", config);
    write("src/_data.yaml", "layout: base.html\n");
    let head = "<!doctype html><html><head>{% if title %}<title>{{ title }}</title>{% endif %}</head>";
    write("src/_includes/base.html", &format!("{head}<body>{{{{ content | safe }}}}</body></html>"));
    // The front page may have the site's description.
    write("src/index.md", "---\ntitle: Home\n---\n![](a.png)\n");
    write("src/a.png", "");
    write("src/good.md", "---\ntitle: Good\ndescription: Good\ndate: 2026-01-01\nauthor: Ann\n---\n");
    write("src/post.md", "---\ntitle: Same\ndescription: A post\ndate: 2026-01-01\n---\n");
    write("src/other.md", "---\ntitle: Same\ndescription: Other\n---\n<img src=\"/a.png\">\n");
    write("src/bare.md", "<svg><title>Icon</title></svg>\n");
    write("src/hidden.md", "---\nrobots: noindex\n---\n<img src=\"/a.png\">\n");

    let report = ombryt(dir, &["build", "--strict"]);
    let lines: Vec<&str> = report.lines().filter(|l| l.starts_with("recommendation: ")).collect();
    let has = |what: &str, files: &[&str]| {
        let line = lines.iter().find(|l| l.contains(what)).unwrap_or_else(|| panic!("{what}: {report}"));
        for file in ["index", "good", "post", "other", "bare", "hidden"] {
            assert_eq!(line.contains(&format!("src/{file}.md")), files.contains(&file), "{file}: {line}");
        }
    };
    has("2 pages share a <title>", &["post", "other"]);
    has("1 page has no description", &["bare"]);
    has("1 page is an article without an author", &["post"]);
    has("1 page has an image without alt", &["other"]);
    assert!(!report.contains("warning"), "{report}");

    // In GitHub Actions they are also notices, without --silent.
    let actions = |args: &[&str]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ombryt"));
        let out = command.arg("-C").arg(dir).args(args).env("GITHUB_ACTIONS", "true").output().unwrap();
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert_eq!(actions(&["build", "--strict"]).matches("::notice title=ombryt::1 page ").count(), 3);
    assert!(!actions(&["build", "--strict", "--silent"]).contains("::notice"));

    // Broken links are still shown.
    write("src/good.md", "---\ntitle: Good\ndescription: Good\n---\n[x](/nowhere/)\n");
    let report = ombryt(dir, &["build", "--silent"]);
    assert!(!report.contains("recommendation") && report.contains("broken link /nowhere/"), "{report}");

    // The site's author is the author of its articles.
    write("ombryt.toml", &config.replace("[metas]", "author = { name = \"Me\" }\n[metas]"));
    assert!(!ombryt(dir, &["build"]).contains("without an author"));
}

#[test]
fn settings_that_will_be_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let write = |path: &str, text: &str| {
        std::fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
        std::fs::write(dir.join(path), text).unwrap();
    };
    let page = "---\ntitle: P\ntags: [post]\nintro: Hi\n---\nText\n";
    for path in ["index.md", "draft/a.md", "drafting.md", "notes.md"] {
        write(&format!("src/{path}"), &page.replace('P', path));
    }
    let config = |author: &str, ignore: &str, content: &str| {
        let site = format!("[site]\nurl = \"https://example.com\"\nauthor = {{ name = \"A\", {author} = \"x\" }}\n");
        write(
            "ombryt.toml",
            &format!("{site}[build]\nignore = [{ignore}]\n[[feeds]]\nquery = \"\"\ncontent = {content:?}\n"),
        );
    };

    config("emial", "\"draft\", \"/notes.md\"", "ful");
    let report = ombryt(dir, &["build", "--strict"]);
    assert!(report.contains("site.author has no setting \"emial\""), "{report}");
    assert!(report.contains("content = \"ful\" under [[feeds]]"), "{report}");
    assert!(report.contains("build.ignore: \"draft\" also leaves out drafting.md"), "{report}");
    assert_eq!(report.matches("warning: ").count(), 3, "{report}");
    assert!(!dir.join("_site/drafting").exists() && !dir.join("_site/draft").exists());

    // An entry for each: nothing to say.
    config("email", "\"draft/\", \"drafting.md\", \"notes.md\"", "full");
    let report = ombryt(dir, &["build", "--strict"]);
    assert!(!report.contains("warning"), "{report}");
    assert!(!dir.join("_site/drafting").exists() && !dir.join("_site/draft").exists());
}
