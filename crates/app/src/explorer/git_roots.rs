//! The folders that are the root of a Git repository get a folder icon of their own in the file
//! list, in every view: the folder in Git's color with the branch mark printed on it.
//!
//! - A folder is a root when it holds `.git`: a folder (a clone) or a file (a worktree, a
//!   submodule).
//! - Read in the background (`Fs::stat`, never on the UI thread) once per listing version, as the
//!   Link target column is. A refresh of the same folder keeps the icons drawn while it reads
//!   again.
//! - Not read on remote locations and file servers, where every folder would cost a round trip,
//!   nor inside online-only cloud folders.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use fylix_core::{Entry, Gen};
use gpui::{AnyElement, Context, Pixels, div, prelude::*};

use super::view::cells::git_folder_icon;
use super::{AppEvent, Explorer, spawn_thread};

/// Which folders of the folder shown are repositories.
#[derive(Default)]
pub(super) struct GitRoots {
    /// The folder the answers belong to; another folder starts over.
    dir: Option<PathBuf>,
    /// Listing generation the folders asked about belong to; a refresh asks again.
    generation: Option<Gen>,
    /// Listing generation and version, and Details tree revision, last scanned for folders.
    seen: Option<(Gen, u64, u64)>,
    /// Folders asked about in this generation, answered or not.
    asked: HashSet<Arc<str>>,
    roots: HashSet<Arc<str>>,
}

impl Explorer {
    /// Before each render: ask about the folders of a new or changed listing on a background
    /// thread.
    pub(super) fn sync_git_roots(&mut self) {
        if self.search.mode {
            return;
        }
        let Some(model) = &self.model else { return };
        let seen = (model.generation, model.version, self.tree_revision());
        if self.git_roots.seen == Some(seen) {
            return;
        }
        // The Details tree's nested rows too (named by relative path, so `dir.join` still works).
        let entries = self
            .tree_view()
            .unwrap_or_else(|| Arc::clone(&model.entries));
        let git = &mut self.git_roots;
        git.seen = Some(seen);
        if git.dir.as_deref() != Some(model.path.as_path()) {
            git.dir = Some(model.path.clone());
            git.roots.clear();
        }
        if git.generation != Some(model.generation) {
            git.generation = Some(model.generation);
            git.asked.clear();
        }
        if fylix_core::remote::is_remote(&model.path)
            || fylix_core::fs::is_network_path(&model.path)
        {
            return;
        }
        let missing: Vec<Arc<str>> = entries
            .iter()
            .filter(|e| {
                e.is_dir_like() && !e.is_cloud_placeholder() && !git.asked.contains(&e.name)
            })
            .map(|e| Arc::clone(&e.name))
            .collect();
        if missing.is_empty() {
            return;
        }
        git.asked.extend(missing.iter().cloned());
        let fs = Arc::clone(&self.services.fs);
        let tx = self.events_tx.clone();
        let dir = model.path.clone();
        let generation = model.generation;
        spawn_thread("git-roots", move || {
            let found = missing
                .into_iter()
                .map(|name| {
                    let root = fs.stat(&dir.join(&*name).join(".git")).is_ok();
                    (name, root)
                })
                .collect();
            let _ = tx.send(AppEvent::GitRoots { generation, found });
        });
    }

    pub(super) fn handle_git_roots(
        &mut self,
        generation: Gen,
        found: Vec<(Arc<str>, bool)>,
        cx: &mut Context<Self>,
    ) {
        if self.git_roots.generation != Some(generation) {
            return;
        }
        let mut changed = false;
        for (name, root) in found {
            changed |= if root {
                self.git_roots.roots.insert(name)
            } else {
                self.git_roots.roots.remove(&name)
            };
        }
        if changed {
            cx.notify();
        }
    }

    /// The icon of `entry` when it is a repository's folder, `icon` in size: the folder in Git's
    /// color with the branch mark on it, in place of the icon it has otherwise.
    pub(super) fn git_folder(&self, entry: &Entry, icon: Pixels) -> Option<AnyElement> {
        if !entry.is_dir_like() || !self.git_roots.roots.contains(&entry.name) {
            return None;
        }
        let name = Arc::clone(&entry.name);
        let folder = div()
            .debug_selector(move || format!("git-folder:{name}"))
            .flex_none()
            .child(git_folder_icon(icon))
            .into_any_element();
        Some(if entry.is_link() {
            super::details::with_link_badge(folder, icon)
        } else {
            folder
        })
    }
}
