//! What a Git repository says about itself, read from the files Git keeps in it: the branch
//! checked out (`HEAD`) and the remotes (`config`). No `git` program is run and nothing is
//! written.
//!
//! - A clone keeps them in its `.git` folder. A worktree or submodule has a `.git` file that
//!   names the folder (`gitdir: ...`); a worktree's `config` is in the repository it belongs to
//!   (`commondir`).
//! - A remote's address is shown like the address a Git host gives to clone with
//!   ([`shown_url`]): a web address (`http://`, `https://`) without the user name and password it
//!   may hold, every other address as `config` has it. Only a web address gets a page to open
//!   ([`web_url`]); `git@host:path`, `ssh://` and a path on this computer have none.

use std::path::{Path, PathBuf};

use crate::fs::Fs;

/// `HEAD` is a line; `config` is small unless something is wrong with it.
const MAX_HEAD: u64 = 4 * 1024;
const MAX_CONFIG: u64 = 1024 * 1024;
/// A commit is named by this many characters of its hash.
const SHORT_HASH: usize = 7;

/// What is checked out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Head {
    /// A branch, by its name (`main`, `feature/x`).
    Branch(String),
    /// A commit, not a branch: its short hash.
    Detached(String),
}

/// One remote of a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remote {
    /// Its name (`origin`).
    pub name: String,
    /// Its address as shown ([`shown_url`]).
    pub url: String,
    /// The web page of the address, when it is a web address.
    pub web: Option<String>,
}

/// A repository, as far as its own files say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Info {
    /// What is checked out; `None` when `HEAD` could not be read.
    pub head: Option<Head>,
    /// The branch on a remote the branch checked out follows (`origin/main`).
    pub upstream: Option<String>,
    /// The remotes, in the order `config` lists them.
    pub remotes: Vec<Remote>,
}

/// Reads the repository whose root is `dir`. `None` when `dir` is not one. Background thread.
pub fn read(fs: &dyn Fs, dir: &Path) -> Option<Info> {
    let git_dir = git_dir(fs, dir)?;
    let text = |path: &Path, max: u64| {
        fs.read(path, max)
            .ok()
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    };
    let head = text(&git_dir.join("HEAD"), MAX_HEAD).and_then(|t| parse_head(&t));
    let common = text(&git_dir.join("commondir"), MAX_HEAD)
        .map(|t| resolve(&git_dir, t.trim()))
        .unwrap_or_else(|| git_dir.clone());
    let config = text(&common.join("config"), MAX_CONFIG).map_or_default(|t| parse_config(&t));
    let remotes: Vec<Remote> = config
        .iter()
        .filter(|s| s.name == "remote")
        .filter_map(|s| {
            let name = s.sub.clone()?;
            let raw = s.get("url")?;
            Some(Remote {
                name,
                url: shown_url(raw),
                web: web_url(raw),
            })
        })
        .collect();
    let upstream = match &head {
        Some(Head::Branch(branch)) => config
            .iter()
            .find(|s| s.name == "branch" && s.sub.as_deref() == Some(branch.as_str()))
            .and_then(|s| {
                let remote = s.get("remote")?;
                let merge = s.get("merge")?;
                let merge = merge.strip_prefix("refs/heads/").unwrap_or(merge);
                Some(if remote == "." {
                    merge.to_owned()
                } else {
                    format!("{remote}/{merge}")
                })
            }),
        _ => None,
    };
    Some(Info {
        head,
        upstream,
        remotes,
    })
}

/// The folder Git keeps the repository of `dir` in: `dir\.git`, or the folder a `.git` file
/// names.
fn git_dir(fs: &dyn Fs, dir: &Path) -> Option<PathBuf> {
    let dot_git = dir.join(".git");
    let entry = fs.stat(&dot_git).ok()?;
    if entry.is_dir_like() {
        return Some(dot_git);
    }
    let bytes = fs.read(&dot_git, MAX_HEAD).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let named = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("gitdir:"))?;
    Some(resolve(dir, named.trim()))
}

/// `named` as Git writes a path in its own files: absolute, or relative to `base`; `/` either way.
fn resolve(base: &Path, named: &str) -> PathBuf {
    let named = Path::new(named);
    let joined = if named.is_absolute() {
        named.to_path_buf()
    } else {
        base.join(named)
    };
    let mut out = PathBuf::new();
    for part in joined.components() {
        match part {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// What `HEAD` holds: `ref: refs/heads/<branch>`, or a commit's hash.
fn parse_head(text: &str) -> Option<Head> {
    let line = text.lines().next()?.trim();
    if let Some(name) = line.strip_prefix("ref:") {
        let name = name.trim();
        let branch = name.strip_prefix("refs/heads/").unwrap_or(name);
        return (!branch.is_empty()).then(|| Head::Branch(branch.to_owned()));
    }
    let hash = line.len() >= SHORT_HASH && line.chars().all(|c| c.is_ascii_hexdigit());
    hash.then(|| Head::Detached(line[..SHORT_HASH].to_owned()))
}

/// One `[name "sub"]` section of a `config`, with its `key = value` lines in order.
#[derive(Debug, PartialEq, Eq)]
struct Section {
    /// Lowercase, as Git compares it.
    name: String,
    sub: Option<String>,
    values: Vec<(String, String)>,
}

impl Section {
    /// The value of `key`: the last one given, as Git reads it.
    fn get(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// The sections of a `config`. A section written twice is two sections here; lines Git would
/// refuse are skipped.
fn parse_config(text: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(header) = line.strip_prefix('[') {
            let Some(end) = header.rfind(']') else {
                continue;
            };
            let header = header[..end].trim();
            let (name, sub) = match header.split_once(char::is_whitespace) {
                Some((name, sub)) => (name, Some(unquote(sub.trim()))),
                None => (header, None),
            };
            sections.push(Section {
                name: name.to_ascii_lowercase(),
                sub,
                values: Vec::new(),
            });
            continue;
        }
        if let (Some(section), Some((key, value))) = (sections.last_mut(), line.split_once('=')) {
            section
                .values
                .push((key.trim().to_ascii_lowercase(), value_of(value)));
        }
    }
    sections
}

/// A subsection name without its quotes; `\"` and `\\` inside are the character itself.
fn unquote(text: &str) -> String {
    let inner = text
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(text);
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        out.push(if c == '\\' {
            chars.next().unwrap_or(c)
        } else {
            c
        });
    }
    out
}

/// A value as Git reads it: without the comment after it and the quotes around it.
fn value_of(raw: &str) -> String {
    let mut out = String::new();
    let mut quoted = false;
    let mut chars = raw.trim().chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => quoted = !quoted,
            '\\' => out.extend(chars.next()),
            '#' | ';' if !quoted => break,
            c => out.push(c),
        }
    }
    out.trim_end().to_owned()
}

/// `scheme://rest` as (scheme, rest).
fn split_scheme(url: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = url.split_once("://")?;
    let named = !scheme.is_empty()
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    named.then_some((scheme, rest))
}

/// `user:password@host/path` as (host and what follows, whether a user was named).
fn without_user(rest: &str) -> &str {
    let authority = rest.find('/').map_or(rest, |slash| &rest[..slash]);
    authority.rfind('@').map_or(rest, |at| &rest[at + 1..])
}

/// A remote's address as shown, like the address a Git host gives to clone with: a web address
/// (`http://`, `https://`) without the user name and password it may hold (a token saved in
/// `https://user:token@host/...` is not put on screen); every other address as `config` has it
/// (the `git@` of `git@host:path` is how the host is reached, not a secret).
pub fn shown_url(raw: &str) -> String {
    match split_scheme(raw) {
        Some((scheme, rest))
            if matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https") =>
        {
            format!("{scheme}://{}", without_user(rest))
        }
        _ => raw.to_owned(),
    }
}

/// The web page of a remote's address, for an address that is one (`http://`, `https://`):
/// `https://host/path`, without the user name and password it may hold and the `.git` at its end.
/// `None` for every other address (`git@host:path`, `ssh://`, a path on this computer), and for
/// anything that is not plainly a host and a path.
pub fn web_url(raw: &str) -> Option<String> {
    let (scheme, rest) = split_scheme(raw)?;
    let scheme = match scheme.to_ascii_lowercase().as_str() {
        "http" => "http",
        "https" => "https",
        _ => return None,
    };
    let rest = without_user(rest);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host_ok = host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
        && host
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric());
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let path_ok = path
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '_' | '~' | '%' | '+'));
    (host_ok && path_ok).then(|| {
        if path.is_empty() {
            format!("{scheme}://{host}")
        } else {
            format!("{scheme}://{host}/{path}")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakeFs;
    use crate::{Entry, EntryKind};

    fn dir(name: &str) -> Entry {
        Entry::new(name, EntryKind::Dir, 0, None, 0)
    }

    fn file(name: &str) -> Entry {
        Entry::new(name, EntryKind::File, 10, None, 0)
    }

    const CONFIG: &str = "[core]\n\tbare = false\n\
        [remote \"origin\"]\n\turl = git@github.com:owner/repo.git\n\
        \tfetch = +refs/heads/*:refs/remotes/origin/*\n\
        [remote \"backup\"]\n\turl = \"https://me:secret@example.org/team/repo.git\" ; mirror\n\
        [branch \"main\"]\n\tremote = origin\n\tmerge = refs/heads/main\n";

    #[test]
    fn web_pages_of_remote_addresses() {
        let web = |raw: &str| web_url(raw);
        let page = Some("https://github.com/owner/repo".to_owned());
        assert_eq!(web("https://github.com/owner/repo.git"), page);
        assert_eq!(web("https://github.com/owner/repo/"), page);
        assert_eq!(web("https://user:token@github.com/owner/repo.git"), page);
        assert_eq!(
            web("http://git.lan:3000/team/app.git"),
            Some("http://git.lan:3000/team/app".to_owned())
        );
        for not_web in [
            "git@github.com:owner/repo.git",
            "ssh://git@github.com:22/owner/repo.git",
            "git+ssh://git@github.com/owner/repo.git",
            "git://github.com/owner/repo",
            r"C:\repos\app.git",
            "C:/repos/app.git",
            "../app.git",
            "/srv/git/app.git",
            "file:///srv/git/app.git",
            r"\nas\git\app.git",
        ] {
            assert_eq!(web(not_web), None, "{not_web}");
        }
        for odd in [
            "https://host/a b",
            "https://host/a\"&calc",
            "https://-host/a",
            "https:///a",
            "ext::sh -c x",
        ] {
            assert_eq!(web(odd), None, "{odd}");
        }
    }

    #[test]
    fn web_addresses_are_shown_without_the_user_and_password() {
        assert_eq!(
            shown_url("https://me:secret@example.org/team/repo.git"),
            "https://example.org/team/repo.git"
        );
        assert_eq!(
            shown_url("https://github.com/owner/repo.git"),
            "https://github.com/owner/repo.git"
        );
        for kept in [
            "git@github.com:owner/repo.git",
            "ssh://git@github.com/owner/repo.git",
            r"C:\repos\app.git",
        ] {
            assert_eq!(shown_url(kept), kept);
        }
    }

    #[test]
    fn head_is_a_branch_or_a_commit() {
        assert_eq!(
            parse_head("ref: refs/heads/feature/x\n"),
            Some(Head::Branch("feature/x".to_owned()))
        );
        assert_eq!(
            parse_head("0123456789abcdef0123456789abcdef01234567\n"),
            Some(Head::Detached("0123456".to_owned()))
        );
        assert_eq!(parse_head("nonsense"), None);
        assert_eq!(parse_head(""), None);
    }

    #[test]
    fn a_clone_tells_its_branch_upstream_and_remotes() {
        let fs = FakeFs::new();
        fs.insert_dir(r"C:\w\repo", vec![dir(".git")]);
        fs.insert_dir(r"C:\w\repo\.git", vec![file("HEAD"), file("config")]);
        fs.set_content(r"C:\w\repo\.git\HEAD", b"ref: refs/heads/main\n".to_vec());
        fs.set_content(r"C:\w\repo\.git\config", CONFIG.as_bytes().to_vec());
        let info = read(fs.as_ref(), Path::new(r"C:\w\repo")).unwrap();
        assert_eq!(info.head, Some(Head::Branch("main".to_owned())));
        assert_eq!(info.upstream.as_deref(), Some("origin/main"));
        assert_eq!(
            info.remotes,
            [
                Remote {
                    name: "origin".to_owned(),
                    url: "git@github.com:owner/repo.git".to_owned(),
                    web: None,
                },
                Remote {
                    name: "backup".to_owned(),
                    url: "https://example.org/team/repo.git".to_owned(),
                    web: Some("https://example.org/team/repo".to_owned()),
                },
            ]
        );
        fs.insert_dir(r"C:\w\plain", vec![file("a.txt")]);
        assert_eq!(read(fs.as_ref(), Path::new(r"C:\w\plain")), None);
    }

    #[test]
    fn a_worktree_reads_the_repository_it_belongs_to() {
        let fs = FakeFs::new();
        fs.insert_dir(r"C:\w\tree", vec![file(".git")]);
        fs.set_content(
            r"C:\w\tree\.git",
            b"gitdir: C:/w/repo/.git/worktrees/tree\n".to_vec(),
        );
        fs.set_content(
            r"C:\w\repo\.git\worktrees\tree\HEAD",
            b"ref: refs/heads/topic\n".to_vec(),
        );
        fs.set_content(
            r"C:\w\repo\.git\worktrees\tree\commondir",
            b"../..\n".to_vec(),
        );
        fs.set_content(r"C:\w\repo\.git\config", CONFIG.as_bytes().to_vec());
        let info = read(fs.as_ref(), Path::new(r"C:\w\tree")).unwrap();
        assert_eq!(info.head, Some(Head::Branch("topic".to_owned())));
        assert_eq!(info.upstream, None);
        assert_eq!(info.remotes.len(), 2);
    }
}
