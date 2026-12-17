//! The Windows menu under "Show more options": asked for from the menu host as the menu opens,
//! put in place when it comes, its commands pinned to the top, and its items run.

use std::sync::Arc;
use std::time::Instant;

use gpui::{Context, Pixels, Point, Window};
use rust_i18n::t;

use super::{
    ContextMenu, MenuCommand, MenuEntry, MenuItem, ShellMenuEvent, error_line, next_request,
    placeholder,
};
use crate::explorer::{AppEvent, Explorer, spawn_thread};
use crate::media::MenuIcon;
use crate::settings::SettingsStore;
use crate::shell::{ShellMenu, ShellMenuEntry};

impl ContextMenu {
    /// Places pinned Windows commands directly above "Show more options", in pin order, skipping
    /// ones
    /// not in this menu. Previously placed rows are removed first, so calling again after a pin
    /// change
    /// is enough. Open submenus and the highlighted row shift accordingly.
    /// Pinned rows drawn ahead (`coming`) whose source turned out not to have them: no longer
    /// drawn, and a click waiting on one is dropped.
    pub(super) fn drop_coming(&mut self, keys: &[String]) {
        self.coming.retain(|k| !keys.contains(k));
        if self.pending.as_ref().is_some_and(|p| keys.contains(p)) {
            self.pending = None;
        }
    }

    /// The verb of the Windows command a row runs.
    pub(super) fn verb_of(&self, command: MenuCommand) -> Option<&str> {
        fn find(entries: &[MenuEntry], command: MenuCommand) -> Option<&str> {
            entries.iter().find_map(|entry| match entry {
                MenuEntry::Item(item) if item.command == command => item.verb.as_deref(),
                MenuEntry::Submenu { children, .. } => find(children, command),
                _ => None,
            })
        }
        find(&self.entries, command)
    }

    /// Puts the host's own "Send to" under "Show more options" in place of Windows', once both
    /// are in. Its rows run in their own menu (their session), like a pinned command's.
    pub(super) fn apply_send_to(&mut self) {
        let Some((label, targets)) = &self.send_to else {
            return;
        };
        let Some(MenuEntry::Submenu { children, .. }) =
            self.shell_slot.and_then(|ix| self.entries.get_mut(ix))
        else {
            return;
        };
        for entry in children.iter_mut() {
            if let MenuEntry::Submenu {
                label: l,
                children: c,
                lazy,
                ..
            } = entry
                && l == label
            {
                c.clone_from(targets);
                *lazy = None;
            }
        }
    }

    pub(super) fn sync_pinned(&mut self, pinned: &[String]) {
        let Some(slot) = self.shell_slot else {
            return;
        };
        let start = slot - self.pinned_rows;
        let whole_in = self.shell_session.is_some() && !self.whole_partial;
        let mut found: Vec<MenuEntry> = Vec::new();
        if let Some(MenuEntry::Submenu { children, .. }) = self.entries.get(slot) {
            // From the whole Windows menu once it's in, until then from the sources read on
            // their own, and for the ones known to be coming, their row ahead of them. A pinned
            // submenu comes whole, its rows filled the same way as under "More options" (#88).
            for key in pinned {
                if let Some(entry) = find_pinned(children, key).or_else(|| {
                    self.parts
                        .iter()
                        .find_map(|(_, entries)| find_pinned(entries, key))
                }) {
                    remember_pin(key, entry);
                    found.push(entry.clone());
                } else if !whole_in
                    // The whole menu came in partly read: a row drawn ahead stays only where it
                    // may be under a submenu still to fill.
                    && (self.shell_session.is_none() || partly_read_may_have(children, key))
                    && let Some(ix) = self.coming.iter().position(|k| k == key)
                    && let Some(row) = coming_row(key, ix)
                {
                    found.push(row);
                }
            }
        }
        // The pinned rows before, by key, so an open pinned submenu or the highlight stays on
        // its row.
        let before: Vec<Option<String>> = self.entries[start..slot]
            .iter()
            .map(|e| entry_pin(e).map(str::to_owned))
            .collect();
        let after: Vec<Option<String>> = found
            .iter()
            .map(|e| entry_pin(e).map(str::to_owned))
            .collect();
        let added = found.len();
        self.entries.splice(start..slot, found);
        let new_slot = start + added;
        // Where a row now is; `None` for a pinned row that went away.
        let shift = |ix: usize| {
            if ix >= slot {
                Some(ix + new_slot - slot)
            } else if ix >= start {
                let key = before.get(ix - start).cloned().flatten();
                key.and_then(|key| after.iter().position(|k| k.as_ref() == Some(&key)))
                    .map(|at| start + at)
            } else {
                Some(ix)
            }
        };
        if let Some(&first) = self.open.first() {
            if let Some(first) = shift(first) {
                self.open[0] = first;
            } else {
                // Its pinned submenu went away: closed.
                self.open.clear();
                self.highlighted = Some(start);
            }
        } else {
            // Highlight was on a pinned row that went away: on the first pinned row (or "Show
            // more options").
            self.highlighted = self.highlighted.map(|ix| shift(ix).unwrap_or(start));
        }
        self.shell_slot = Some(new_slot);
        self.pinned_rows = added;
        // The keyboard went into a pinned submenu while it still showed "Loading…": its first
        // row once it has one.
        if self.keyboard
            && self.highlighted.is_none()
            && self.open.len() == 1
            && (start..new_slot).contains(&self.open[0])
        {
            self.highlighted = self.level(1).iter().position(MenuEntry::selectable);
        }
    }
}

impl Explorer {
    /// Asks the menu process for the Windows context menu as soon as the menu opens; "Show more
    /// options"
    /// shows "Loading..." until then. If prefetch is off, it's read when the submenu is opened.
    pub(super) fn ensure_shell_menu(&mut self) {
        let Some(mut menu) = self.context_menu.open.take() else {
            return;
        };
        let opened = menu.shell_slot.is_some() && menu.open.first() == menu.shell_slot.as_ref();
        if opened && menu.shell_request.is_none() && menu.shell_session.is_none() {
            self.request_shell_menu(&mut menu);
        }
        self.context_menu.open = Some(menu);
    }

    /// Requests the menu for the selected items, or the folder background menu for empty space.
    pub(super) fn request_shell_menu(&self, menu: &mut ContextMenu) {
        let Some((paths, background)) = self.menu_paths(menu) else {
            return;
        };
        let extended = menu.extended;
        let request = next_request();
        menu.shell_request = Some(request);
        let shell = Arc::clone(&self.services.shell);
        let tx = self.events_tx.clone();
        spawn_thread("more-options", move || {
            let started = Instant::now();
            let result = shell.shell_menu(&paths, background, extended);
            // What a slow menu was waiting on can be named from the log (#278).
            if let Ok(menu) = &result {
                let names: Vec<&str> = menu.filling.iter().map(|(_, l)| l.as_str()).collect();
                log::info!(
                    "more options: {} ms{}{}",
                    started.elapsed().as_millis(),
                    if menu.partial { ", partly read" } else { "" },
                    if names.is_empty() {
                        String::new()
                    } else {
                        format!(", filling after: {}", names.join(", "))
                    }
                );
            }
            let _ = tx.send(AppEvent::ShellMenu(ShellMenuEvent::Whole {
                request,
                result,
            }));
        });
    }

    /// Windows menu is ready: if it's still the same menu (not closed or replaced), put it under
    /// "Show
    /// more options"; otherwise release it.
    pub(in crate::explorer) fn handle_shell_menu(
        &mut self,
        request: u64,
        result: Result<ShellMenu, crate::shell::ShellError>,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self
            .context_menu
            .open
            .as_mut()
            .filter(|m| m.shell_request == Some(request))
        else {
            if let Ok(shell_menu) = result {
                self.services.shell.release_shell_menu(shell_menu.session);
            }
            return;
        };
        menu.shell_request = None;
        menu.whole_request = Some(request);
        let hint = !SettingsStore::global(cx).read(cx).settings.pin_hint_seen;
        let mut filling = Vec::new();
        let children = match result {
            Ok(shell_menu) => {
                filling = shell_menu.filling.iter().map(|(ix, _)| *ix).collect();
                menu.left_filling.clone_from(&filling);
                menu.shell_session = Some(shell_menu.session);
                menu.whole_partial = shell_menu.partial;
                let pinned = &SettingsStore::global(cx).read(cx).settings.menu_pinned;
                let entries: Vec<MenuEntry> =
                    without_duplicates(shell_menu.entries, &menu.entries, pinned)
                        .into_iter()
                        .map(|e| MenuEntry::from_shell_in(e, &[], None))
                        .collect();
                if entries.is_empty() {
                    vec![placeholder(t!("menu.no_more_options"))]
                } else if hint {
                    // Once: what the pins next to the commands do.
                    menu.pin_hint = true;
                    let mut entries = entries;
                    entries.extend([MenuEntry::Separator, placeholder(t!("menu.pin_hint"))]);
                    entries
                } else {
                    entries
                }
            }
            Err(e) => vec![error_line(t!("menu.load_failed", error = e))],
        };
        if let Some(MenuEntry::Submenu { children: c, .. }) =
            menu.shell_slot.and_then(|ix| menu.entries.get_mut(ix))
        {
            *c = children;
        }
        menu.apply_send_to();
        let pinned = SettingsStore::global(cx)
            .read(cx)
            .settings
            .menu_pinned
            .clone();
        menu.sync_pinned(&pinned);
        let slot = menu.shell_slot;
        self.run_pending_pin(cx);
        let Some(menu) = self.context_menu.open.as_mut() else {
            return;
        };
        // Keyboard already entered "Show more options" while it held only the disabled "Loading..."
        // row:
        // select the first item.
        if menu.open.len() == 1
            && menu.open.first() == slot.as_ref()
            && menu.highlighted.is_none()
            && menu.keyboard
        {
            menu.highlighted = menu.level(1).iter().position(MenuEntry::selectable);
        }
        cx.notify();
        if let Some(menu) = self.context_menu.open.as_ref() {
            self.learn_pin_owners(menu, request, cx);
        }
        self.fill_lazy_for_pins(cx);
        self.fill_left_filling(&filling);
    }

    /// A pinned row clicked before its source answered: runs it now that it is in, or forgets it
    /// once the whole Windows menu has come without it.
    pub(super) fn run_pending_pin(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = self.context_menu.open.as_mut() else {
            return;
        };
        let Some(key) = menu.pending.clone() else {
            return;
        };
        let real = menu.entries.iter().find_map(|e| match e {
            MenuEntry::Item(i)
                if i.pin.as_deref() == Some(key.as_str())
                    && !matches!(i.command, MenuCommand::PinPending(_)) =>
            {
                Some((i.command, i.enabled))
            }
            _ => None,
        });
        match real {
            Some((command, enabled)) => {
                menu.pending = None;
                let Some(owner) = menu.owner.filter(|_| enabled) else {
                    return;
                };
                let this = cx.entity();
                cx.defer(move |cx| {
                    let _ = owner.update(cx, |_, window, cx| {
                        this.update(cx, |this, cx| this.run_menu_command(command, window, cx));
                    });
                });
            }
            None if menu.shell_request.is_none() && !menu.whole_partial => menu.pending = None,
            None => {}
        }
    }

    /// Pins or unpins a Windows command (pin icon on rows in "Show more options"); an open menu
    /// updates immediately.
    pub(crate) fn toggle_shell_pin(&mut self, key: &str, cx: &mut Context<Self>) {
        let key = key.to_string();
        let mut added = true;
        let pinned = SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |s| {
                    if let Some(at) = s.menu_pinned.iter().position(|k| *k == key) {
                        added = false;
                        s.menu_pinned.remove(at);
                        s.menu_pin_seen.remove(&key);
                        if let Some(owner) = s.menu_pin_owners.remove(&key)
                            && !s.menu_pin_owners.values().any(|o| *o == owner)
                        {
                            s.menu_pin_types.remove(&owner);
                        }
                    } else {
                        s.menu_pinned.push(key);
                    }
                },
                cx,
            );
            store.settings.menu_pinned.clone()
        });
        if let Some(menu) = self.context_menu.open.as_mut() {
            menu.sync_pinned(&pinned);
        }
        // Pinned from the whole Windows menu, which is in: where it comes from is learned now,
        // so it shows on its own from the very next menu, not the one after.
        if added
            && let Some(menu) = self.context_menu.open.as_ref()
            && let Some(request) = menu.whole_request
        {
            self.learn_pin_owners(menu, request, cx);
        }
        cx.notify();
    }

    /// "Share" of the Windows menu: the system's share panel over this window, and the menu's
    /// `sessions` released, as its command isn't run there ([`SHARE_VERB`]).
    ///
    /// [`SHARE_VERB`]: crate::shell::SHARE_VERB
    pub(super) fn share_files(
        &mut self,
        targets: &[(std::path::PathBuf, bool)],
        sessions: impl Iterator<Item = u64>,
        cx: &mut Context<Self>,
    ) {
        for session in sessions {
            self.services.shell.release_shell_menu(session);
        }
        let files: Vec<std::path::PathBuf> = targets.iter().map(|(path, _)| path.clone()).collect();
        let title = match files.as_slice() {
            [file] => file
                .file_name()
                .map_or_default(|name| name.to_string_lossy().into_owned()),
            files => t!("info.items_other", count = files.len()).into_owned(),
        };
        if let Err(e) = self.services.shell.share(files, &title, self.owner) {
            let text = t!("error.system_menu_failed", error = e).into_owned();
            let _ = self.events_tx.send(AppEvent::Notice(Err(text)));
        }
        cx.notify();
    }

    /// Runs a Windows menu item on a background STA thread; some commands open windows. Then
    /// releases the menu's `others`.
    pub(super) fn invoke_shell_menu(
        &self,
        session: u64,
        id: u32,
        others: Vec<u64>,
        position: Point<Pixels>,
        window: &Window,
    ) {
        let scale = window.scale_factor();
        let client = (
            (f32::from(position.x) * scale).round() as i32,
            (f32::from(position.y) * scale).round() as i32,
        );
        let shell = Arc::clone(&self.services.shell);
        let tx = self.events_tx.clone();
        let owner = self.owner;
        spawn_thread("shell-command", move || {
            if let Err(e) = shell.invoke_shell_menu(session, id, client, owner) {
                let _ = tx.send(AppEvent::Notice(Err(t!(
                    "error.system_menu_failed",
                    error = e
                )
                .into_owned())));
            }
            for other in others {
                shell.release_shell_menu(other);
            }
        });
    }
}

/// Windows menu items that are of no use outside File Explorer. Pinning to Start only works from
/// there: to any other program Windows answers "access denied" (#344), and Files hides it too. A
/// file's "Add to Favorites" adds it to File Explorer's Home, so in Fylix, which has favorites of
/// its own, it looked as if nothing happened (#666).
const EXPLORER_ONLY_VERBS: &[&str] = &["pintostartscreen", "unpinfromstartscreen", "pintohomefile"];

/// Whether `verb` is a packaged app's command (its class id, `{...}`).
fn is_class_id(verb: Option<&str>) -> bool {
    verb.is_some_and(|v| v.len() == 38 && v.starts_with('{') && v.ends_with('}'))
}

/// Whether two menu texts are the same, case and the spaces around them aside.
fn same_label(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The labels of the classic rows (not packaged commands) that can be run among `shell`, which
/// [`repeats_rows`] looks for in a submenu.
fn classic_shell_labels(shell: &[ShellMenuEntry]) -> Vec<String> {
    shell
        .iter()
        .filter_map(|e| match e {
            ShellMenuEntry::Item {
                label,
                verb,
                enabled: true,
                ..
            } if !is_class_id(verb.as_deref()) => Some(label.clone()),
            _ => None,
        })
        .collect()
}

/// The labels of the classic rows among the Windows menu's `rows` as Fylix shows them, which
/// [`repeats_rows`] looks for in a submenu filled after the menu came.
pub(super) fn classic_labels(rows: &[MenuEntry]) -> Vec<String> {
    rows.iter()
        .filter_map(|row| match row {
            MenuEntry::Item(i) if i.enabled && !is_class_id(i.verb.as_deref()) => {
                Some(i.label.to_string())
            }
            _ => None,
        })
        .collect()
}

/// Whether a submenu only repeats rows that are beside it, as Bandizip adds its commands both
/// ways: then the rows are enough. Not when something in it is pinned, which is read from it.
pub(super) fn repeats_rows(
    label: &str,
    children: &[ShellMenuEntry],
    rows: &[String],
    pinned: &[String],
) -> bool {
    let mut items = 0;
    let repeated = children.iter().all(|child| match child {
        ShellMenuEntry::Item { label, .. } => {
            items += 1;
            rows.iter().any(|row| same_label(row, label))
        }
        ShellMenuEntry::Submenu { .. } => false,
        ShellMenuEntry::Separator => true,
    });
    let inside = pin_key(&[label, ""]);
    repeated && items > 0 && !pinned.iter().any(|key| key.starts_with(inside.as_str()))
}

/// Drops items from "Show more options" that Fylix's menu already has (open, cut, copy, delete,
/// ...), matched by standard Windows verbs like Files does, and the ones only File Explorer may
/// run. Only the top level is filtered. A program that adds the same row twice, once the classic
/// way and once as a packaged command (Bandizip's "New folder"), keeps the classic one, and a
/// submenu that only repeats rows beside it goes, unless something in it is `pinned`.
fn without_duplicates(
    shell: Vec<ShellMenuEntry>,
    ours: &[MenuEntry],
    pinned: &[String],
) -> Vec<ShellMenuEntry> {
    use MenuCommand as C;
    let classic = classic_shell_labels(&shell);
    let verbs: Vec<&str> = ours
        .iter()
        // The icon button row holds Fylix commands too.
        .flat_map(|e| match e {
            MenuEntry::Item(i) => vec![i.command],
            MenuEntry::Actions(items) => items.iter().map(|i| i.command).collect(),
            _ => Vec::new(),
        })
        .flat_map(|command| match command {
            C::Open => &["open", "explore"][..],
            C::OpenInNewTab => &["opennewtab"][..],
            C::Cut => &["cut"][..],
            C::Copy => &["copy"][..],
            C::Paste => &["paste"][..],
            C::Refresh => &["refresh"][..],
            C::Rename => &["rename"][..],
            C::Delete => &["delete"][..],
            C::CopyPath => &["copyaspath"][..],
            C::Properties => &["properties"][..],
            C::OpenInNewWindow => &["opennewwindow"][..],
            _ => &[][..],
        })
        .copied()
        .chain(EXPLORER_ONLY_VERBS.iter().copied())
        .collect();
    let kept = shell
        .into_iter()
        .filter(|e| match e {
            ShellMenuEntry::Item {
                verb: Some(verb),
                label,
                ..
            } => {
                let covered = verbs.iter().any(|v| v.eq_ignore_ascii_case(verb));
                let twice = is_class_id(Some(verb)) && classic.iter().any(|l| same_label(l, label));
                !covered && !twice
            }
            ShellMenuEntry::Submenu {
                label, children, ..
            } => !repeats_rows(label, children, &classic, pinned),
            _ => true,
        })
        .collect();
    crate::shell::tidy_separators(merge_twin_submenus(kept))
}

/// A submenu's lowercased name and the names of its rows (lines aside), or `None` for any other
/// entry. No rows means they are not read yet (the extension fills them when it opens).
fn submenu_signature(entry: &ShellMenuEntry) -> Option<(String, Vec<String>)> {
    let ShellMenuEntry::Submenu {
        label, children, ..
    } = entry
    else {
        return None;
    };
    let rows = children
        .iter()
        .filter_map(|child| match child {
            ShellMenuEntry::Item { label, .. } | ShellMenuEntry::Submenu { label, .. } => {
                Some(label.trim().to_lowercase())
            }
            ShellMenuEntry::Separator => None,
        })
        .collect();
    Some((label.trim().to_lowercase(), rows))
}

/// Keeps one of two top-level submenus that have the same name and the same rows: a program that
/// registers its extension under more than one file class (or both ways) is listed once for each
/// by Windows' menu. A submenu not read yet could be either one, so it counts as the same as one
/// of its name, and the read one is kept. Pins are by name, so they find the one left.
fn merge_twin_submenus(entries: Vec<ShellMenuEntry>) -> Vec<ShellMenuEntry> {
    let mut out: Vec<ShellMenuEntry> = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some((label, rows)) = submenu_signature(&entry) else {
            out.push(entry);
            continue;
        };
        let twin = out.iter().position(|kept| {
            submenu_signature(kept)
                .is_some_and(|(l, r)| l == label && (r == rows || r.is_empty() || rows.is_empty()))
        });
        match twin {
            None => out.push(entry),
            Some(at) => {
                let kept_unread = submenu_signature(&out[at]).is_some_and(|(_, r)| r.is_empty());
                if kept_unread && !rows.is_empty() {
                    out[at] = entry;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod duplicate_tests {
    use super::*;

    fn shell_item(label: &str, verb: Option<&str>) -> ShellMenuEntry {
        ShellMenuEntry::Item {
            id: 1,
            verb: verb.map(Into::into),
            label: label.into(),
            access: None,
            enabled: true,
            checked: false,
            default: false,
            icon: None,
        }
    }

    fn shell_submenu(label: &str, children: Vec<ShellMenuEntry>) -> ShellMenuEntry {
        ShellMenuEntry::Submenu {
            label: label.into(),
            access: None,
            enabled: true,
            icon: None,
            children,
            lazy: None,
        }
    }

    fn labels(entries: &[ShellMenuEntry]) -> Vec<&str> {
        entries
            .iter()
            .map(|e| match e {
                ShellMenuEntry::Item { label, .. } | ShellMenuEntry::Submenu { label, .. } => {
                    label.as_str()
                }
                ShellMenuEntry::Separator => "—",
            })
            .collect()
    }

    /// File Explorer's own favorites and Start menu aren't offered (#344, #666); a folder's "Pin
    /// to Quick access" is.
    #[test]
    fn what_only_explorer_shows_goes() {
        let menu = vec![
            shell_item("Pin to Start", Some("pintostartscreen")),
            shell_item("Add to Favorites", Some("pintohomefile")),
            shell_item("Pin to Quick access", Some("pintohome")),
        ];
        let kept = without_duplicates(menu, &[], &[]);
        assert_eq!(labels(&kept), ["Pin to Quick access"]);
    }

    /// Bandizip adds "New folder" both ways: once is enough. Two packaged commands with one name
    /// are two programs' and stay.
    #[test]
    fn a_row_added_both_ways_shows_once() {
        let packaged = "{11111111-2222-3333-4444-555555555555}";
        let other = "{11111111-2222-3333-4444-666666666666}";
        let menu = vec![
            shell_item("New folder", Some(packaged)),
            shell_item("Scan", Some(packaged)),
            shell_item("Scan", Some(other)),
            shell_item("New Folder", None),
        ];
        let kept = without_duplicates(menu, &[], &[]);
        assert_eq!(labels(&kept), ["Scan", "Scan", "New Folder"]);
    }

    /// Bandizip's commands as rows and in its submenu too: the rows are enough. A submenu with
    /// more than the rows have, or with a pinned row in it, stays.
    #[test]
    fn a_submenu_that_only_repeats_rows_goes() {
        let menu = |more: &[&str]| {
            let names = ["Extract here", "Extract to…"];
            let inside = names.iter().chain(more);
            let mut menu: Vec<_> = names.iter().map(|name| shell_item(name, None)).collect();
            menu.push(shell_submenu(
                "Bandizip",
                inside.map(|name| shell_item(name, None)).collect(),
            ));
            menu
        };
        let rows = ["Extract here", "Extract to…"];
        assert_eq!(labels(&without_duplicates(menu(&[]), &[], &[])), rows);
        let kept = without_duplicates(menu(&["Test archive"]), &[], &[]);
        assert!(labels(&kept).contains(&"Bandizip"));
        let pinned = ["Bandizip › Extract here".to_owned()];
        let kept = without_duplicates(menu(&[]), &[], &pinned);
        assert!(labels(&kept).contains(&"Bandizip"));
    }

    /// A program listed twice by Windows' menu, as a submenu with the same name and rows: once
    /// is enough. Another program's submenu of that name, with other rows, stays; a submenu not
    /// read yet gives way to a read one.
    #[test]
    fn a_submenu_listed_twice_shows_once() {
        let rows = |names: &[&str]| {
            names
                .iter()
                .map(|n| shell_item(n, None))
                .collect::<Vec<_>>()
        };
        let menu = vec![
            shell_submenu("Bandizip", rows(&["Open", "Extract"])),
            shell_item("Share", None),
            shell_submenu("bandizip ", rows(&["Open", "Extract"])),
            shell_submenu("Tools", rows(&["A"])),
            shell_submenu("Tools", rows(&["B"])),
        ];
        let kept = without_duplicates(menu, &[], &[]);
        assert_eq!(labels(&kept), ["Bandizip", "Share", "Tools", "Tools"]);
        let menu = vec![
            shell_submenu("Bandizip", Vec::new()),
            shell_submenu("Bandizip", rows(&["Open"])),
            shell_submenu("Zip", Vec::new()),
            shell_submenu("Zip", Vec::new()),
        ];
        let kept = without_duplicates(menu, &[], &[]);
        assert_eq!(labels(&kept), ["Bandizip", "Zip"]);
        assert_eq!(submenu_signature(&kept[0]).map(|(_, r)| r.len()), Some(1));
    }
}

/// Pin key of a Windows menu item: enclosing submenu names and its own, joined with " › ".
/// Quoted parts of a label (usually a file name, as in `Add to "photos.zip"`) become `…` so the
/// key still matches for other files.
pub(crate) fn pin_key(path: &[&str]) -> String {
    path.iter()
        .map(|label| {
            let mut out = String::with_capacity(label.len());
            let mut closing: Option<char> = None;
            for c in label.chars() {
                match closing {
                    Some(end) if c == end => {
                        out.push(c);
                        closing = None;
                    }
                    Some(_) => {}
                    None => {
                        out.push(c);
                        let end = match c {
                            '"' => Some('"'),
                            '“' => Some('”'),
                            // CJK corner brackets, used in localized labels on zh/ja systems.
                            '「' => Some('」'),
                            '『' => Some('』'),
                            _ => None,
                        };
                        if end.is_some() {
                            out.push('…');
                            closing = end;
                        }
                    }
                }
            }
            out.trim().to_string()
        })
        .collect::<Vec<_>>()
        .join(" › ")
}

/// Remembers how pinned row `key` looked, for drawing it ahead next time (`menu_pin_looks`).
fn remember_pin(key: &str, entry: &MenuEntry) {
    let (icon, submenu) = match entry {
        MenuEntry::Item(item) => (item.icon.as_ref().map(MenuIcon::original), false),
        MenuEntry::Submenu { icon, .. } => (icon.as_ref().map(MenuIcon::original), true),
        MenuEntry::Actions(_) | MenuEntry::Separator => return,
    };
    crate::menu_pin_looks::remember(key, icon, submenu);
}

/// Whether pinned row `key` was last seen as a whole submenu: drawn ahead as one
/// (`coming_row`), and in the settings preview.
pub(crate) fn pin_is_submenu(key: &str) -> bool {
    crate::menu_pin_looks::is_submenu(key)
}

/// The row of a pinned command known to show, before its source answers: its label from the
/// pin key (left out when the key shortened a quoted part), its icon as last seen. A pinned
/// submenu shows "Loading…" inside until it is in.
fn coming_row(key: &str, ix: usize) -> Option<MenuEntry> {
    let label = key.rsplit(" › ").next()?.trim();
    if label.is_empty() || label.contains('…') {
        return None;
    }
    let icon = crate::menu_pin_looks::icon(key).map(MenuIcon::new);
    if pin_is_submenu(key) {
        return Some(MenuEntry::Submenu {
            label: label.to_string().into(),
            access: None,
            enabled: true,
            icon,
            glyph: None,
            children: vec![placeholder(t!("menu.loading"))],
            shell: true,
            lazy: None,
            key: None,
            pin: Some(key.to_string()),
        });
    }
    Some(MenuEntry::Item(MenuItem {
        label: label.to_string().into(),
        access: None,
        shortcut: None,
        command: MenuCommand::PinPending(ix),
        enabled: true,
        icon,
        glyph: None,
        checked: false,
        bold: false,
        danger: false,
        pin: Some(key.to_string()),
        verb: None,
    }))
}

/// Pin key of a Windows menu row, an item's or a whole submenu's.
pub(super) fn entry_pin(entry: &MenuEntry) -> Option<&str> {
    match entry {
        MenuEntry::Item(item) => item.pin.as_deref(),
        MenuEntry::Submenu { pin, .. } => pin.as_deref(),
        MenuEntry::Actions(_) | MenuEntry::Separator => None,
    }
}

/// Finds the row with pin key `key` in a Windows menu, an item or a whole submenu, including
/// inside submenus.
pub(super) fn find_pinned<'a>(entries: &'a [MenuEntry], key: &str) -> Option<&'a MenuEntry> {
    entries.iter().find_map(|entry| {
        if entry_pin(entry) == Some(key) {
            return Some(entry);
        }
        match entry {
            MenuEntry::Submenu { children, .. } => find_pinned(children, key),
            _ => None,
        }
    })
}

/// Whether the pinned command `key`, not found in `entries`, a menu read only partly, may still be
/// in it. Where submenus were left to fill (when they open, or still filling when the menu was
/// read), that is what wasn't read: `key` may be there only under one of them, and isn't if it is
/// under one read in full or under none (TortoiseGit's pinned commands stayed in folders that
/// aren't repositories, since its own submenu is filled only on opening and that made every
/// missing command "maybe still there"). With no such submenu the menu was cut short elsewhere
/// (the item limit), so anything may be missing from it (#278).
pub(super) fn partly_read_may_have(entries: &[MenuEntry], key: &str) -> bool {
    may_hold(entries, key) || !has_unread(entries)
}

/// Whether a submenu anywhere in `entries` wasn't read (nothing in it yet).
fn has_unread(entries: &[MenuEntry]) -> bool {
    entries.iter().any(|entry| match entry {
        MenuEntry::Submenu { children, .. } => children.is_empty() || has_unread(children),
        _ => false,
    })
}

/// Whether `key` is under a submenu in `entries` not read yet, at any depth.
fn may_hold(entries: &[MenuEntry], key: &str) -> bool {
    entries.iter().any(|entry| match entry {
        MenuEntry::Submenu {
            children,
            pin: Some(pin),
            ..
        } => {
            key.strip_prefix(pin.as_str())
                .is_some_and(|rest| rest.starts_with(" › "))
                && (children.is_empty() || may_hold(children, key))
        }
        _ => false,
    })
}

#[cfg(test)]
mod submenu_tests {
    use super::super::MenuEntry;

    fn submenu(label: &str, pin: &str, children: Vec<MenuEntry>) -> MenuEntry {
        MenuEntry::Submenu {
            label: label.to_owned().into(),
            access: None,
            enabled: true,
            icon: None,
            glyph: None,
            children,
            shell: true,
            lazy: None,
            key: None,
            pin: Some(pin.to_owned()),
        }
    }

    /// A pinned command missing from a menu read partly may only be under a submenu not read
    /// yet; at the top, or under a submenu read in full, it isn't there.
    #[test]
    fn a_missing_pin_may_only_be_under_a_submenu_still_to_fill() {
        use super::may_hold;
        let unread = submenu("TortoiseGit", "TortoiseGit", Vec::new());
        let read = submenu(
            "7-Zip",
            "7-Zip",
            vec![
                submenu("CRC", "7-Zip › CRC", Vec::new()),
                MenuEntry::Separator,
            ],
        );
        let entries = [unread, read];
        assert!(may_hold(&entries, "TortoiseGit › Git 提交"));
        assert!(!may_hold(&entries, "Git 同步..."), "at the top");
        assert!(
            !may_hold(&entries, "TortoiseGitX › a"),
            "only a whole label counts"
        );
        assert!(
            may_hold(&entries, "7-Zip › CRC › SHA-256"),
            "under one still to fill"
        );
        assert!(
            !may_hold(&entries, "7-Zip › Add to archive..."),
            "under one read in full"
        );
        assert!(!may_hold(&[], "anything"));
        // What callers ask: with nothing left to fill, the menu was cut short elsewhere (the item
        // limit), so anything may be missing from it (#278).
        let may_have = super::partly_read_may_have;
        assert!(!may_have(&entries, "Git 同步..."));
        assert!(may_have(&entries, "TortoiseGit › Git 提交"));
        assert!(may_have(&[], "anything"));
        let full = [submenu("7-Zip", "7-Zip", vec![MenuEntry::Separator])];
        assert!(may_have(&full, "Git 同步..."));
    }
    #[test]
    fn pin_keys_ignore_quoted_file_names() {
        use super::pin_key;
        assert_eq!(
            pin_key(&["7-Zip", "Add to \"photos.zip\""]),
            "7-Zip › Add to \"…\""
        );
        assert_eq!(
            pin_key(&["7-Zip", "Add to \"report.zip\""]),
            pin_key(&["7-Zip", "Add to \"photos.zip\""])
        );
        // zh-TW "Open with Notepad": CJK corner brackets quote the app name.
        assert_eq!(pin_key(&["以「記事本」開啟 "]), "以「…」開啟");
        // zh-CN quotes with curly double quotes: 7-Zip's "Add to photos.zip".
        assert_eq!(
            pin_key(&["7-Zip", "添加到“photos.zip”"]),
            pin_key(&["7-Zip", "添加到“report.zip”"])
        );
        assert_eq!(pin_key(&["添加到“photos.zip”"]), "添加到“…”");
        assert_eq!(pin_key(&["Send to", "Desktop"]), "Send to › Desktop");
    }
}
