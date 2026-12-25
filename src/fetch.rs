//! Themes in git repositories: `github:owner/repo@v1.0.0` or `https://host/path/repo.git@v1.0.0`.
//!
//! Fetched once, with the `git` command, into `.ombryt/themes/` in the project. The version is a tag or a full commit,
//! never a branch, so that a site does not change when its theme does.
//!
//! Also what git says about the project itself: its address, and when its files were changed.

use anyhow::{Context, Result, bail};
use jiff::Timestamp;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

#[derive(Debug, PartialEq)]
pub struct Remote {
    url: String,
    /// A tag, or a full commit hash.
    version: String,
}

impl Remote {
    /// `None` when `spec` is not the address of a repository.
    pub fn parse(spec: &str) -> Result<Option<Remote>> {
        let github = spec.strip_prefix("github:");
        if github.is_none() && !spec.starts_with("https://") {
            if spec.contains("://") {
                bail!("theme {spec:?}: only https:// and github: addresses work");
            }
            return Ok(None);
        }
        let Some((address, version)) = github.unwrap_or(spec).rsplit_once('@') else {
            bail!("theme {spec:?} has no version; add a tag or a full commit, such as {spec}@v1.0.0");
        };
        // These become arguments to git and a path on disk.
        let safe = |text: &str| {
            let ok = |c: char| c.is_ascii_alphanumeric() || "._-+~".contains(c);
            text.split('/').all(|part| !part.is_empty() && !part.starts_with(['.', '-']) && part.chars().all(ok))
        };
        let path = address.strip_prefix("https://").unwrap_or(address);
        let (host, rest) =
            if github.is_some() { ("github.com", path) } else { path.split_once('/').unwrap_or((path, "")) };
        let (name, port) = host.split_once(':').unwrap_or((host, "443"));
        let port = !port.is_empty() && port.chars().all(|c| c.is_ascii_digit());
        if !safe(name) || !port || !safe(rest) || github.is_some() && rest.split('/').count() != 2 {
            bail!("theme {spec:?} is not an address like github:owner/repo@v1.0.0 or https://host/repo.git@v1.0.0");
        }
        if !safe(version) || version.contains("..") {
            bail!("theme {spec:?}: {version:?} is not a tag or a commit");
        }
        Ok(Some(Remote { url: format!("https://{host}/{rest}"), version: version.to_string() }))
    }

    /// The directory with the theme, fetched if it is not there.
    pub fn get(&self, root: &Path) -> Result<PathBuf> {
        let cache = root.join(".ombryt");
        let name = self.url.trim_start_matches("https://").replace(':', "+");
        let dir = cache.join("themes").join(format!("{name}@{}", self.version));
        if dir.join("theme.toml").is_file() {
            return Ok(dir);
        }
        std::fs::create_dir_all(dir.parent().unwrap()).with_context(|| format!("making {}", dir.display()))?;
        // Git ignores the directory without the project having to.
        std::fs::write(cache.join(".gitignore"), "*\n")?;
        // Fetched next to its place and then moved there, so that a theme is there as a whole or not at all.
        let tmp = cache.join(format!("fetch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let result = self.fetch(&tmp).and_then(|commit| {
            if !tmp.join("theme.toml").is_file() {
                bail!("{} at {} has no theme.toml", self.url, self.version);
            }
            std::fs::remove_dir_all(tmp.join(".git"))?;
            // Another build may have been first.
            if std::fs::rename(&tmp, &dir).is_err() && !dir.join("theme.toml").is_file() {
                bail!("can not move the theme to {}", dir.display());
            }
            Ok(commit)
        });
        let _ = std::fs::remove_dir_all(&tmp);
        println!("fetched theme {} at {} (commit {})", self.url, self.version, result?);
        Ok(dir)
    }

    fn fetch(&self, dir: &Path) -> Result<String> {
        let version = &self.version;
        let commit = matches!(version.len(), 40 | 64) && version.chars().all(|c| c.is_ascii_hexdigit());
        let wanted = if commit { version.clone() } else { format!("refs/tags/{version}") };
        std::fs::create_dir_all(dir)?;
        git(dir, &["init", "-q", "--template="])?;
        git(dir, &["fetch", "-q", "--depth=1", "--no-tags", &self.url, &wanted]).map_err(|e| {
            let said = e.to_string();
            let hint = if ["couldn't find remote ref", "not our ref"].iter().any(|s| said.contains(s)) {
                "; the version has to be a tag or a full commit hash"
            } else if ["could not read Username", "Authentication failed", "not found"].iter().any(|s| said.contains(s))
            {
                "; there is no such repository, or it is private"
            } else {
                ""
            };
            e.context(format!("can not fetch {} at {version}{hint}", self.url))
        })?;
        // Symbolic links become plain files, so none can lead out of the theme.
        git(dir, &["-c", "core.symlinks=false", "-c", "core.autocrlf=false", "checkout", "-q", "FETCH_HEAD"])?;
        Ok(git(dir, &["rev-parse", "HEAD"])?.trim().to_string())
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(dir).args(args).env("GIT_TERMINAL_PROMPT", "0").env("LC_ALL", "C");
    // Set when ombryt runs from a git hook, and about another repository.
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        command.env_remove(name);
    }
    let out = command.output().context("can not run git, which themes from repositories need")?;
    if !out.status.success() {
        bail!("git: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Where the files of the repository that `dir` is in can be read, as `build.repo_url` has it: from the `origin`
/// remote and the branch that is checked out (the commit, when there is none).
pub fn repo_url(dir: &Path) -> Option<String> {
    let remote = git(dir, &["remote", "get-url", "origin"]).ok()?;
    let head = git(dir, &["symbolic-ref", "--short", "-q", "HEAD"]).or_else(|_| git(dir, &["rev-parse", "HEAD"]));
    blob_url(remote.trim(), head.ok()?.trim())
}

/// When each file under `dir` was last changed: its path from there, and the time of the newest commit that names it.
/// Empty outside of a git repository. An error for a shallow clone, where files look as old as the clone's history.
///
/// Git reads the whole history for this, so the answer is kept until there is another commit (for `ombryt serve`).
pub fn dates(dir: &Path) -> Result<HashMap<String, Timestamp>> {
    type Known = (PathBuf, String, HashMap<String, Timestamp>);
    static KNOWN: Mutex<Option<Known>> = Mutex::new(None);
    let Ok(state) = git(dir, &["rev-parse", "--is-shallow-repository", "HEAD"]) else { return Ok(HashMap::new()) };
    if state.starts_with("true") {
        bail!("a shallow clone does not have the dates of the files");
    }
    let mut known = KNOWN.lock().unwrap();
    if let Some((_, _, dates)) = known.as_ref().filter(|(of, at, _)| of == dir && *at == state) {
        return Ok(dates.clone());
    }
    // Without what the user's own configuration can add. `--no-renames` also spares git from reading any file.
    let args = ["log", "-z", "--format=%x01%ct", "--name-only", "--no-renames", "--no-follow", "--no-show-signature"];
    let log = git(dir, &[&args[..], &["--relative", "--", "."]].concat())?;
    let mut dates = HashMap::new();
    let mut time = None;
    for part in log.split('\0') {
        let part = part.trim_start_matches('\n');
        if let Some(seconds) = part.strip_prefix('\x01') {
            time = seconds.trim().parse().ok().and_then(|s| Timestamp::from_second(s).ok());
        } else if let Some(time) = time.filter(|_| !part.is_empty()) {
            dates.entry(part.to_string()).or_insert(time);
        }
    }
    *known = Some((dir.to_path_buf(), state, dates.clone()));
    Ok(dates)
}

/// `git@github.com:you/project.git` and `main` → `https://github.com/you/project/blob/main`. Only for GitHub and
/// GitLab, whose addresses are known, and without the user name or token that a remote can have.
fn blob_url(remote: &str, head: &str) -> Option<String> {
    let rest = remote.trim_end_matches('/');
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let (host, path) = match rest.split_once("://") {
        Some((_, rest)) => rest.split_once('/')?,
        None => rest.split_once(':')?,
    };
    let host = host.rsplit('@').next()?.split(':').next()?;
    let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c));
    if !plain(path) || !path.contains('/') || !plain(head) {
        return None;
    }
    match host {
        "github.com" => Some(format!("https://github.com/{path}/blob/{head}")),
        "gitlab.com" => Some(format!("https://gitlab.com/{path}/-/blob/{head}")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        let parse = |s: &str| Remote::parse(s).unwrap().map(|r| (r.url, r.version));
        let is = |url: &str, version: &str| Some((url.to_string(), version.to_string()));
        assert_eq!(parse("github:you/theme@v1.0.0"), is("https://github.com/you/theme", "v1.0.0"));
        assert_eq!(parse("https://a.example:8443/x/y.git@v1"), is("https://a.example:8443/x/y.git", "v1"));
        assert_eq!(parse("my-theme"), None);
        assert_eq!(parse("../theme"), None);
        for bad in [
            "github:you/theme",
            "github:you/theme@",
            "github:you@v1",
            "github:you/../theme@v1",
            "github:you/theme@--upload-pack=x",
            "github:you/theme@../../x",
            "github:you/theme@a..b",
            "https://example.com@v1",
            "https://user:secret@example.com/x@v1",
            "http://example.com/x@v1",
            "ext::sh://x@v1",
        ] {
            assert!(Remote::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_address_of_a_repository() {
        let github = Some("https://github.com/you/project/blob/main".to_string());
        for remote in [
            "https://github.com/you/project.git",
            "https://github.com/you/project/",
            "https://name:token@github.com/you/project",
            "git@github.com:you/project.git",
            "ssh://git@github.com:22/you/project.git",
        ] {
            assert_eq!(blob_url(remote, "main"), github, "{remote}");
        }
        assert_eq!(
            blob_url("git@gitlab.com:group/sub/project.git", "fix/a-1").unwrap(),
            "https://gitlab.com/group/sub/project/-/blob/fix/a-1"
        );
        for (remote, head) in [
            ("https://example.com/you/project.git", "main"),
            ("/srv/git/project.git", "main"),
            ("C:\\git\\project", "main"),
            ("https://github.com/project", "main"),
            ("https://github.com/you/project", "a b"),
            ("https://github.com/you/pro\"ject", "main"),
        ] {
            assert_eq!(blob_url(remote, head), None, "{remote}");
        }
    }
}
