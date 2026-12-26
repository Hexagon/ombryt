//! `ombryt init` and `ombryt new`: a starter site and new posts.

use crate::theme::Builtin;
use anyhow::{Result, bail};
use std::path::Path;

const FILES: &[(&str, &str)] = &[
    ("ombryt.toml", include_str!("../starter/ombryt.toml")),
    ("src/_data.yaml", include_str!("../starter/src/_data.yaml")),
    ("src/_includes/base.html", include_str!("../starter/src/_includes/base.html")),
    ("src/_includes/post.html", include_str!("../starter/src/_includes/post.html")),
    ("src/index.jinja", include_str!("../starter/src/index.jinja")),
    ("src/archive.jinja", include_str!("../starter/src/archive.jinja")),
    ("src/404.md", include_str!("../starter/src/404.md")),
    ("src/posts/_data.yaml", include_str!("../starter/src/posts/_data.yaml")),
    ("src/posts/2026-01-01_hello-world.md", include_str!("../starter/src/posts/2026-01-01_hello-world.md")),
    ("src/css/style.css", include_str!("../starter/src/css/style.css")),
    IGNORE,
];

const IGNORE: (&str, &str) = (".gitignore", "_site\n");

pub fn init(dir: &Path, force: bool, theme: Option<&str>) -> Result<()> {
    let theme = match theme {
        None => None,
        Some(name) => match Builtin::find(name) {
            Some(b) => Some(b),
            None => {
                bail!("no starter for {name:?}, only for built-in themes; set [build] theme = {name:?} in ombryt.toml")
            }
        },
    };
    // A theme that extends another has the other's starter, with its own files over it, and the other's workflow.
    let base = theme.map(|b| b.base().unwrap_or(b));
    let files: Vec<(&str, &str)> = match base {
        None => FILES.to_vec(),
        Some(b) => {
            let starter = |b: &'static Builtin| {
                b.files.iter().filter_map(|(p, _)| Some((p.strip_prefix("starter/")?, b.text(p)?)))
            };
            let mut files: Vec<_> = starter(b).chain([IGNORE]).collect();
            // The theme's own files replace the other's of the same name.
            if let Some(own) = theme.filter(|t| t.name != b.name) {
                files.retain(|(path, _)| starter(own).all(|(p, _)| p != *path));
                files.extend(starter(own));
            }
            files
        }
    };
    if dir.join(crate::config::FILE_NAME).exists() && !force {
        bail!("{} already has an ombryt.toml (use --force to overwrite the starter files)", dir.display());
    }
    for (path, text) in files {
        let target = dir.join(path);
        if target.exists() && !force {
            println!("  kept    {path}");
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        match (theme, base) {
            (Some(theme), Some(base)) if path == crate::config::FILE_NAME => {
                let own = |b: &Builtin| format!("theme = {:?}", b.name);
                std::fs::write(&target, text.replace(&own(base), &own(theme)))?;
            }
            _ => std::fs::write(&target, text)?,
        }
        println!("  created {path}");
    }
    println!("\nnext: cd {} && ombryt serve", dir.display());
    // The GitHub Actions workflow for a site with this theme.
    if let Some(workflow) = base.and_then(|b| b.text("workflow.yml")) {
        println!("\nTo publish on GitHub Pages, add this as .github/workflows/docs.yml:\n\n{workflow}");
    }
    Ok(())
}

pub fn new_post(config: &crate::config::Config, title: &str, section: &str, draft: bool) -> Result<std::path::PathBuf> {
    let today = jiff::ZonedDateTime::now().date();
    let slug = crate::util::slugify(title);
    if slug.is_empty() {
        bail!("the title needs at least one letter or digit");
    }
    let dir = config.src_dir().join(section);
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{today}_{slug}.md"));
    if path.exists() {
        bail!("{} already exists", path.display());
    }
    let title_yaml = serde_json::to_string(title)?;
    let draft = if draft { "draft: true\n" } else { "" };
    std::fs::write(&path, format!("---\ntitle: {title_yaml}\ntags: []\n{draft}---\n\nWrite here.\n"))?;
    Ok(path)
}
