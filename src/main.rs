//! ombryt: a single-binary static site generator. See README.md.

mod build;
mod config;
mod content;
mod fetch;
mod highlight;
mod image;
mod infer;
mod links;
mod llms;
mod markdown;
mod output;
mod query;
mod render;
mod scaffold;
mod serve;
mod theme;
mod util;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "ombryt", version, about = "Static site generator for documentation, blogs and other websites")]
struct Cli {
    /// The project directory (where ombryt.toml is).
    #[arg(short = 'C', long, global = true, default_value = ".")]
    root: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Build the site into the output directory.
    Build {
        /// The project directory, or a folder of markdown.
        dir: Option<PathBuf>,
        /// Include pages with `draft: true`.
        #[arg(long)]
        drafts: bool,
        /// Fail on broken internal links.
        #[arg(long)]
        strict: bool,
        /// Leave out the recommendations. Warnings, such as broken links, are still shown.
        #[arg(long)]
        silent: bool,
        /// Build for another URL than `site.url`, such as a preview.
        #[arg(long)]
        url: Option<String>,
    },
    /// Build, serve on localhost, rebuild on changes and reload the browser.
    Serve {
        /// The project directory, or a folder of markdown.
        dir: Option<PathBuf>,
        #[arg(short, long, default_value_t = 8000)]
        port: u16,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long)]
        drafts: bool,
        /// Open the site in a browser.
        #[arg(long)]
        open: bool,
    },
    /// Create a starter site.
    Init {
        #[arg(default_value = ".")]
        dir: PathBuf,
        #[arg(long)]
        force: bool,
        /// Start from a theme's starter instead of a blog (see `ombryt themes`).
        #[arg(long)]
        theme: Option<String>,
    },
    /// Create a new dated post.
    New {
        title: String,
        /// Directory under src for the post.
        #[arg(long, default_value = "posts")]
        section: String,
        #[arg(long)]
        draft: bool,
    },
    /// List the built-in site themes and the syntax highlighting themes.
    Themes,
}

pub fn print_report(report: &build::Report) {
    for w in &report.warnings {
        eprintln!("warning: {w}");
    }
    let n = |count: usize, one: &str, many: &str| format!("{count} {}", if count == 1 { one } else { many });
    println!(
        "built {} and {} in {} ms{}",
        n(report.pages, "page", "pages"),
        n(report.assets, "file", "files"),
        report.elapsed.as_millis(),
        if report.warnings.is_empty() {
            String::new()
        } else {
            format!(", {}", n(report.warnings.len(), "warning", "warnings"))
        }
    );
}

pub fn print_note(config: &config::Config) {
    if let Some(note) = infer::note(config) {
        eprintln!("note: {note}");
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let root = |dir: Option<PathBuf>| dir.map(|d| cli.root.join(d)).unwrap_or_else(|| cli.root.clone());
    match cli.command {
        Command::Build { dir, drafts, strict, silent, url } => {
            let mut config = config::Config::load(&root(dir))?;
            config.build.strict_links |= strict;
            let report = build::build(&config, &build::Options { drafts, site_url: url, ..Default::default() })?;
            if !silent {
                for r in &report.recommendations {
                    eprintln!("recommendation: {r}");
                    build::notice(r);
                }
            }
            print_report(&report);
            print_note(&config);
        }
        Command::Serve { dir, port, host, drafts, open } => serve::serve(&root(dir), &host, port, drafts, open)?,
        Command::Init { dir, force, theme } => scaffold::init(&cli.root.join(dir), force, theme.as_deref())?,
        Command::New { title, section, draft } => {
            let config = config::Config::load(&cli.root)?;
            let path = scaffold::new_post(&config, &title, &section, draft)?;
            println!("{}", path.display());
        }
        Command::Themes => {
            println!("Site themes ([build] theme):");
            for t in theme::BUILTIN {
                println!("  {:<12} {}", t.name, t.description());
            }
            println!("\nHighlight themes ([highlight] theme, light_theme):");
            for name in highlight::theme_names() {
                println!("  {name}");
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}
