//! `ombryt serve`: build, serve the output, rebuild on every change and reload open pages.

use crate::build::{self, Options};
use crate::config::Config;
use crate::output::LIVE_PATH;
use anyhow::Result;
use notify::RecursiveMode;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The open pages, and why the last build failed, if it did. A page is sent `None` to load again, or the error.
#[derive(Default)]
struct Live {
    clients: Mutex<Vec<Sender<Option<String>>>>,
    failed: Mutex<Option<String>>,
}

impl Live {
    fn tell(&self, failed: Option<String>) {
        *self.failed.lock().unwrap() = failed.clone();
        self.clients.lock().unwrap().retain(|c| c.send(failed.clone()).is_ok());
    }
}

/// A server-sent event: a plain message to load the page again, or a `failed` event with the error's lines.
fn event(failed: &Option<String>) -> String {
    match failed {
        None => "data: reload\n\n".into(),
        Some(error) => {
            let lines: String = error.lines().map(|line| format!("data: {line}\n")).collect();
            format!("event: failed\n{lines}\n")
        }
    }
}

fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "xml" => "application/xml",
        "rss" => "application/rss+xml",
        "atom" => "application/atom+xml",
        "txt" | "md" => "text/plain; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" | "cur" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        "pdf" => "application/pdf",
        "mp4" => "video/mp4",
        _ => "application/octet-stream",
    }
}

enum Found {
    File(PathBuf),
    Redirect(String),
    Missing,
}

fn resolve(root: &Path, url: &str) -> Found {
    let path = crate::util::percent_decode(url.split(['?', '#']).next().unwrap_or("/"));
    // `\` and drive letters matter on Windows, where `Path::join` reads them.
    if path.split(['/', '\\']).any(|s| s == ".." || s.contains(':')) {
        return Found::Missing;
    }
    let file = root.join(path.trim_start_matches('/'));
    if file.is_file() {
        return Found::File(file);
    }
    if file.is_dir() {
        if !path.ends_with('/') {
            return Found::Redirect(format!("{path}/"));
        }
        let index = file.join("index.html");
        if index.is_file() {
            return Found::File(index);
        }
    }
    let html = PathBuf::from(format!("{}.html", file.display()));
    if html.is_file() {
        return Found::File(html);
    }
    Found::Missing
}

fn header(k: &str, v: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap()
}

fn handle(req: tiny_http::Request, root: &Path, live: &Live) {
    let url = req.url().to_string();
    if url == LIVE_PATH {
        // Server-sent events, written straight to the socket so that every event is flushed at once.
        let (tx, rx) = channel();
        live.clients.lock().unwrap().push(tx);
        let mut w = req.into_writer();
        let mut head =
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\n\r\n: connected\n\n"
                .to_string();
        // A page that is opened while the build is broken is told at once.
        let failed = live.failed.lock().unwrap().clone();
        if failed.is_some() {
            head += &event(&failed);
        }
        if w.write_all(head.as_bytes()).and_then(|_| w.flush()).is_err() {
            return;
        }
        loop {
            let event = match rx.recv_timeout(Duration::from_secs(20)) {
                Ok(failed) => event(&failed),
                Err(RecvTimeoutError::Timeout) => ": keep-alive\n\n".into(),
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if w.write_all(event.as_bytes()).and_then(|_| w.flush()).is_err() {
                return;
            }
        }
    }
    let result = match resolve(root, &url) {
        Found::File(path) => match std::fs::File::open(&path) {
            Ok(file) => req.respond(
                tiny_http::Response::from_file(file)
                    .with_header(header("Content-Type", mime(&path)))
                    .with_header(header("Cache-Control", "no-store")),
            ),
            Err(_) => req.respond(tiny_http::Response::empty(500)),
        },
        Found::Redirect(to) => req.respond(tiny_http::Response::empty(301).with_header(header("Location", &to))),
        Found::Missing => {
            let page = root.join("404.html");
            match std::fs::read(&page) {
                Ok(body) => req.respond(
                    tiny_http::Response::from_data(body)
                        .with_status_code(404)
                        .with_header(header("Content-Type", "text/html; charset=utf-8")),
                ),
                Err(_) => req.respond(tiny_http::Response::from_string("404 not found").with_status_code(404)),
            }
        }
    };
    let _ = result;
}

/// Builds the site, and prints how it went. The error is returned as it was printed.
fn rebuild(root: &Path, opts: &Options) -> Result<(), String> {
    let built = Config::load(root).and_then(|config| build::build(&config, opts));
    match built {
        Ok(report) => {
            crate::print_report(&report);
            Ok(())
        }
        Err(e) => {
            let error = format!("{e:#}");
            eprintln!("error: {error}");
            Err(error)
        }
    }
}

pub fn serve(root: &Path, host: &str, port: u16, drafts: bool, open: bool) -> Result<()> {
    let address = format!("{host}:{port}");
    let local = format!("http://{}:{port}", if host == "0.0.0.0" { "localhost" } else { host });
    let opts = Options { drafts, live_reload: true, site_url: Some(local.clone()) };
    let config = Config::load(root)?;
    crate::highlight::keep();
    let live: Arc<Live> = Default::default();
    live.tell(rebuild(root, &opts).err());
    crate::print_note(&config);

    let server = tiny_http::Server::http(&address).map_err(|e| anyhow::anyhow!("can not listen on {address}: {e}"))?;

    // Watch, debounce, rebuild, reload.
    let (tx, rx) = channel::<()>();
    // The system may report paths as given or resolved; when the source is the project itself, missing the output
    // directory here would rebuild forever.
    let out_dir = config.out_dir();
    let resolved = out_dir.canonicalize().unwrap_or_else(|_| out_dir.clone());
    let ours = move |p: &PathBuf| {
        p.starts_with(&out_dir) || p.starts_with(&resolved) || p.components().any(|c| c.as_os_str() == ".git")
    };
    let mut debouncer = notify_debouncer_full::new_debouncer(Duration::from_millis(120), None, move |res| {
        if let Ok(events) = res {
            let events: Vec<notify_debouncer_full::DebouncedEvent> = events;
            if events.iter().any(|e| e.paths.iter().any(|p| !ours(p))) {
                let _ = tx.send(());
            }
        }
    })?;
    for path in build::watched(&config) {
        let mode = if path.is_dir() { RecursiveMode::Recursive } else { RecursiveMode::NonRecursive };
        debouncer.watch(&path, mode)?;
    }
    {
        let live = live.clone();
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            while rx.recv().is_ok() {
                while rx.try_recv().is_ok() {}
                let failed = rebuild(&root, &opts).err();
                if failed.is_some() {
                    eprintln!("the site that is served is the last one that built; open pages show the error");
                }
                live.tell(failed);
            }
        });
    }

    println!("serving {} at {local}/ (ctrl-c to stop)", config.out_dir().display());
    if open {
        let cmd = if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(windows) {
            "explorer"
        } else {
            "xdg-open"
        };
        let _ = std::process::Command::new(cmd).arg(format!("{local}/")).spawn();
    }
    let root_dir = config.out_dir();
    for req in server.incoming_requests() {
        let live = live.clone();
        let root_dir = root_dir.clone();
        std::thread::spawn(move || handle(req, &root_dir, &live));
    }
    drop(debouncer);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_for_open_pages() {
        assert_eq!(event(&None), "data: reload\n\n");
        let failed = Some("rendering src/a.md: syntax error\n  in line 2".to_string());
        assert_eq!(event(&failed), "event: failed\ndata: rendering src/a.md: syntax error\ndata:   in line 2\n\n");
    }

    #[test]
    fn resolve_stays_inside_root() {
        let root = std::env::temp_dir();
        for url in ["/../x", "/a/../../x", "/..\\x", "/a\\..\\..\\x", "/%2e%2e/x", "/%2e%2e%5cx", "/C:/x", "/c:%5cx"] {
            assert!(matches!(resolve(&root, url), Found::Missing), "{url}");
        }
    }
}
