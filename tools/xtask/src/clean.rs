//! Removes build output that no usual command uses: `cargo xtask clean [--incremental] [--dist]
//! [--dry-run]`.
//!
//! Cargo keeps one directory per unit, `target/debug/build/<package>/<hash>/`. A new toolchain,
//! changed dependencies or changed flags give a unit a new hash, and the directory of the old hash
//! stays behind. `cargo clean` removes everything, so the next build starts from zero.
//!
//! This asks cargo which units are in use instead of guessing: it runs the commands in [`ROOTS`]
//! with `--message-format=json`, and cargo names the directory of every unit they need, also the
//! ones that are up to date. Then it removes the unit directories that no command named. After
//! that, the commands in [`ROOTS`] build nothing again. A command that is not in the list (such as
//! rust-analyzer's check) may build its own units again, but only those.
//!
//! - The commands build first if they are not up to date. If one fails, nothing is removed.
//! - `--incremental`: also remove `target/debug/incremental/` (the incremental caches). Cargo
//!   does not look at them to decide what to build, so only the next compile of a changed
//!   workspace crate is slower.
//! - `--dist`: also remove `dist/` and `dist-fast/` (the packaged exes of every version built).
//! - `--dry-run`: list what would be removed, remove nothing.
//!
//! Other directories under `target/` (release builds in `target/dist/`, ones made with
//! `CARGO_TARGET_DIR=target/<name>`) are listed, not removed. A directory that another program
//! holds open (rust-analyzer loads proc-macro DLLs) is reported and skipped.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context as _, Result, anyhow, bail, ensure};

const USAGE: &str = "usage: cargo xtask clean [--incremental] [--dist] [--dry-run]";

/// The commands whose units are kept (CONTRIBUTING.md). Each runs on its own: resolver 2 unifies
/// features over the packages a command selects, so one command for all would need other units.
const ROOTS: [&[&str]; 4] = [
    // cargo fylix, cargo build
    &["build"],
    // cargo xtask
    &["build", "-p", "xtask"],
    // cargo nextest run --workspace builds the same units
    &["test", "--workspace", "--no-run"],
    // cargo lint
    &["clippy", "--workspace", "--all-targets"],
];

/// A directory to remove, with its size.
struct Entry {
    path: PathBuf,
    bytes: u64,
}

/// `cargo xtask clean ...`
pub(crate) fn run(root: &Path, args: &[String]) -> Result<()> {
    let mut incremental = false;
    let mut dist = false;
    let mut dry_run = false;
    for arg in args {
        match arg.as_str() {
            "--incremental" => incremental = true,
            "--dist" => dist = true,
            "--dry-run" => dry_run = true,
            _ => bail!(USAGE),
        }
    }

    let mut build_dirs = BTreeSet::new();
    let mut used = BTreeSet::new();
    for args in ROOTS {
        for path in unit_paths(root, args)? {
            if let Some((build_dir, unit)) = unit_of(&path) {
                build_dirs.insert(build_dir);
                used.insert(unit);
            }
        }
    }
    let mut dirs = build_dirs.into_iter();
    let build_dir = dirs
        .next()
        .ok_or_else(|| anyhow!("cargo named no unit directory; nothing removed"))?;
    ensure!(
        dirs.next().is_none(),
        "cargo named units in more than one build directory; nothing removed"
    );

    let mut remove: Vec<Entry> = unused(&build_dir, &used).into_iter().map(scan).collect();
    let profile_dir = build_dir.parent().unwrap_or(&build_dir).to_path_buf();
    if incremental {
        let path = profile_dir.join("incremental");
        if path.is_dir() {
            remove.push(scan(path));
        }
    }
    if dist {
        for name in ["dist", "dist-fast"] {
            let path = root.join(name);
            if path.is_dir() {
                remove.push(scan(path));
            }
        }
    }
    remove.sort_by_key(|e| std::cmp::Reverse(e.bytes));

    println!("{} units in use in {}", used.len(), shown(root, &build_dir));
    let mut total = 0;
    let mut skipped = 0;
    for entry in &remove {
        if !dry_run && let Err(e) = fs::remove_dir_all(&entry.path) {
            println!("skipped {}: {e}", shown(root, &entry.path));
            skipped += 1;
            continue;
        }
        println!("{:>10}  {}", human(entry.bytes), shown(root, &entry.path));
        total += entry.bytes;
    }
    if !dry_run {
        remove_empty_packages(&build_dir);
    }
    let verb = if dry_run { "would remove" } else { "removed" };
    println!(
        "{verb} {} directories, {}",
        remove.len() - skipped,
        human(total)
    );
    if skipped > 0 {
        println!("{skipped} skipped: close the program that uses them and run again");
    }
    other_target_dirs(root, &profile_dir);
    Ok(())
}

/// Runs `cargo <args> --message-format=json` and returns every path it names for a unit: the
/// files it built (or found up to date) and the output directories of build scripts.
fn unit_paths(root: &Path, args: &[&str]) -> Result<Vec<PathBuf>> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let line = format!("cargo {}", args.join(" "));
    println!("checking: {line}");
    let output = Command::new(&cargo)
        .args(args)
        .arg("--message-format=json")
        .current_dir(root)
        .stderr(Stdio::inherit())
        .output()
        .with_context(|| format!("running {line}"))?;
    ensure!(output.status.success(), "{line} failed; nothing removed");
    let mut paths = Vec::new();
    for text in String::from_utf8_lossy(&output.stdout).lines() {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(text) else {
            continue;
        };
        paths.extend(message_paths(&message));
    }
    Ok(paths)
}

/// The unit paths in one cargo JSON message.
fn message_paths(message: &serde_json::Value) -> Vec<PathBuf> {
    match message["reason"].as_str() {
        Some("compiler-artifact") => message["filenames"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|f| f.as_str())
            .map(PathBuf::from)
            .collect(),
        Some("build-script-executed") => message["out_dir"]
            .as_str()
            .map(PathBuf::from)
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

/// Splits `<build dir>/<package>/<hash>/...` into the build directory and `(package, hash)`.
/// `None` for a path outside a build directory, such as the copy of an exe in `target/debug/`.
fn unit_of(path: &Path) -> Option<(PathBuf, (String, String))> {
    path.ancestors().find_map(|dir| {
        let package = dir.parent()?;
        let build_dir = package.parent()?;
        if build_dir.file_name()? != "build" {
            return None;
        }
        let name = |p: &Path| p.file_name()?.to_str().map(str::to_owned);
        Some((build_dir.to_path_buf(), (name(package)?, name(dir)?)))
    })
}

/// The unit directories in `build_dir` that are not in `used`.
fn unused(build_dir: &Path, used: &BTreeSet<(String, String)>) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for package in subdirs(build_dir) {
        for unit in subdirs(&package) {
            let name = |p: &Path| p.file_name().and_then(|n| n.to_str()).map(str::to_owned);
            let key = name(&package).zip(name(&unit));
            if key.is_some_and(|key| !used.contains(&key)) {
                found.push(unit);
            }
        }
    }
    found
}

fn remove_empty_packages(build_dir: &Path) {
    for package in subdirs(build_dir) {
        if subdirs(&package).is_empty() {
            // Not empty after all (a file in it): it stays, which is fine.
            let _ = fs::remove_dir(&package);
        }
    }
}

/// Lists the other directories under `target/`, which this leaves alone.
fn other_target_dirs(root: &Path, profile_dir: &Path) {
    let others: Vec<Entry> = subdirs(&root.join("target"))
        .into_iter()
        .filter(|dir| dir != profile_dir)
        .map(scan)
        .collect();
    if others.is_empty() {
        return;
    }
    println!("not touched (remove by hand if not needed):");
    for entry in others {
        println!("{:>10}  {}", human(entry.bytes), shown(root, &entry.path));
    }
}

/// Subdirectories, not following links.
fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect()
}

fn scan(path: PathBuf) -> Entry {
    let bytes = size(&path);
    Entry { path, bytes }
}

/// The total size of the files under `path`.
fn size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    fs::read_dir(path).map_or(0, |entries| {
        entries.flatten().map(|e| size(&e.path())).sum()
    })
}

fn shown(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn human(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a failing test should stop right there")]
mod tests {
    use super::*;

    fn key(package: &str, hash: &str) -> (String, String) {
        (package.to_owned(), hash.to_owned())
    }

    #[test]
    fn finds_the_unit_of_a_path() {
        // As cargo writes them on Windows: both separators in one path.
        let file = Path::new(r"F:\p\target\debug\build\simd-adler32/ab54\out\libsimd.rlib");
        let (build_dir, unit) = unit_of(file).unwrap();
        assert_eq!(build_dir, Path::new(r"F:\p\target\debug\build"));
        assert_eq!(unit, key("simd-adler32", "ab54"));

        let out_dir = Path::new("/p/target/debug/build/crc32fast/e687/out");
        assert_eq!(unit_of(out_dir).unwrap().1, key("crc32fast", "e687"));

        assert!(unit_of(Path::new("/p/target/debug/fylix.exe")).is_none());
    }

    #[test]
    fn reads_artifacts_and_build_script_outputs() {
        let artifact = serde_json::json!({
            "reason": "compiler-artifact",
            "filenames": ["/t/build/a/1/out/liba.rlib", "/t/build/a/1/out/liba.rmeta"],
        });
        let script = serde_json::json!({
            "reason": "build-script-executed",
            "out_dir": "/t/build/a/2/out",
        });
        let other = serde_json::json!({ "reason": "build-finished", "success": true });
        assert_eq!(message_paths(&artifact).len(), 2);
        assert_eq!(message_paths(&script), [PathBuf::from("/t/build/a/2/out")]);
        assert!(message_paths(&other).is_empty());
    }

    #[test]
    fn lists_only_the_units_nobody_named() {
        let root = std::env::temp_dir().join(format!("xtask-clean-{}", std::process::id()));
        let build_dir = root.join("build");
        for unit in ["syn/new", "syn/old", "quote/only"] {
            fs::create_dir_all(build_dir.join(unit).join("out")).unwrap();
        }
        let used = BTreeSet::from([key("syn", "new"), key("quote", "only")]);
        let found = unused(&build_dir, &used);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, [build_dir.join("syn").join("old")]);
    }

    #[test]
    fn shows_sizes_in_the_largest_fitting_unit() {
        assert_eq!(human(512), "512 B");
        assert_eq!(human(1536), "1.5 KB");
        assert_eq!(human(5 * 1024 * 1024 * 1024), "5.0 GB");
    }
}
