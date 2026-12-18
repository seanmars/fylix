//! Settings > About > Report a problem: collects version, Windows build, main settings and recent log
//! lines into text that can be copied, saved, or used to open a prefilled GitHub issue.
//!
//! - Opening an issue needs a GitHub account; without one, copy or save and send it another way.
//! - Personal details are taken out first (`fylix_core::scrub`): the profile folder becomes
//!   `%USERPROFILE%`, the account and computer names `<user>` and `<pc>`, servers `<server>`, and
//!   by default the names of files and folders `***`. The card shows the exact text that is copied
//!   or saved; saving it as a file is the way to edit it before sending.
//! - The URL only carries environment and settings (GitHub limits URL length). The full report goes
//!   to the clipboard for the user to paste.
//! - Log reading, file writes and clipboard access run on background threads.

use gpui::{App, Context, SharedString, div, prelude::*, svg};
use rust_i18n::t;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use super::Workspace;
use super::settings_panel::{SettingsEvent, SettingsPanel, expander};
use super::update_page::{button, open_url};
use crate::assets::Icon;
use crate::build_info;
use crate::settings::{Settings, SettingsStore};
use crate::theme;

/// Most bytes of recent log to include (a few minutes of a busy session; the issue URL keeps
/// fewer, see `issue_url`). The log files hold 512 KB each.
const LOG_BYTES: usize = 128 * 1024;

/// Result of the last action, shown in the card: a message or the error text.
#[derive(Clone, Default)]
pub(crate) struct ReportNote(pub(super) Option<Result<String, String>>);

/// The report as it will be sent, prepared in the background and shown in the card.
#[derive(Clone)]
pub(crate) struct ReportDraft {
    /// Replace file and folder names with `***`.
    mask_names: bool,
    include_log: bool,
    /// `None` before the card was first opened.
    text: Option<String>,
    /// Bumped by every refresh so an older preparation can't overwrite a newer one.
    generation: u64,
    loading: bool,
}

impl Default for ReportDraft {
    fn default() -> Self {
        Self {
            mask_names: true,
            include_log: true,
            text: None,
            generation: 0,
            loading: false,
        }
    }
}

impl gpui::Global for ReportDraft {}

fn draft(cx: &App) -> ReportDraft {
    cx.try_global::<ReportDraft>().cloned().unwrap_or_default()
}

/// Who the report must not name: from the environment.
fn identity() -> fylix_core::scrub::Identity {
    let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
    fylix_core::scrub::Identity {
        profile: var("USERPROFILE"),
        user: var("USERNAME"),
        computer: var("COMPUTERNAME"),
    }
}

/// The report as sent: composed, then scrubbed. Runs on a background thread.
fn prepare(s: &Settings, with_log: bool, mask_names: bool) -> String {
    fylix_core::scrub::scrub(&compose(s, with_log, true), &identity(), mask_names)
}

/// Why copying or saving the report failed.
#[derive(Debug, thiserror::Error)]
enum ReportError {
    /// There is no Downloads folder to save into.
    #[error("{}", t!("backup.no_folder"))]
    NoFolder,
    /// The report file could not be written.
    #[error("{0}")]
    Write(#[source] std::io::Error),
    /// The clipboard could not be set.
    #[error(transparent)]
    Clipboard(#[from] crate::shell::ShellError),
}

impl gpui::Global for ReportNote {}

/// Version, Windows build and language.
fn environment() -> String {
    let windows = crate::platform::sys::windows_version()
        .map_or_else(String::new, |(a, b, c)| format!("{a}.{b} (build {c})"));
    format!(
        "- Fylix: {}\n- Windows: {windows}\n- Locale: {}\n",
        build_info::describe(),
        &*rust_i18n::locale()
    )
}

/// Main settings, excluding paths, recent folders and accounts.
fn settings_summary(s: &Settings) -> String {
    format!(
        "- theme {:?}, material {:?}, density {:?}, tabs {:?}\n\
         - view {:?}, sort {:?}{}, folders {:?}, groups {}, per-folder views {}\n\
         - hidden {}, protected {}, extensions {}, thumbnails {} (network {}), folder sizes {}\n\
         - single click {} (point to select {}), check boxes {}, status chip {}, preview {}, \
         search this PC {}\n\
         - keep running {}, start {:?}\n",
        s.theme,
        s.material,
        s.density,
        s.tab_layout,
        s.default_view,
        s.sort_by,
        if s.sort_descending {
            " (descending)"
        } else {
            ""
        },
        s.folders,
        s.group_rows,
        s.remember_folder_views,
        s.show_hidden,
        s.show_protected,
        s.show_extensions,
        s.show_thumbnails,
        s.network_thumbnails,
        s.folder_sizes,
        s.single_click,
        s.point_to_select,
        s.show_checkboxes,
        s.status_chip,
        s.preview_pane,
        s.global_search,
        s.keep_running,
        s.start_location,
    )
}

/// "Open folders in Fylix" and Win+E: the settings, and who the registry says handles folders and
/// Win+E now (read only). `with_registry` is false on the UI thread (the issue URL).
fn shell_integration(s: &Settings, with_registry: bool) -> String {
    let mut out = format!(
        "- open folders in Fylix {}, Win+E too {}, single window {}\n",
        s.open_folders_in_fylix, s.win_e_opens_fylix, s.single_window
    );
    if with_registry {
        for line in crate::platform::takeover::describe_registration() {
            out.push_str(&line);
            out.push('\n');
        }
    }
    out
}

/// The end of the log: whole lines from the previous log (what the log held before it last
/// restarted) and the current one, the newest `max_bytes` at most. Everything is scrubbed
/// afterwards like the rest of the report.
fn log_tail(previous: &str, current: &str, max_bytes: usize) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut bytes = 0;
    for line in current.lines().rev().chain(previous.lines().rev()) {
        bytes += line.len() + 1;
        if bytes > max_bytes {
            break;
        }
        kept.push(line);
    }
    kept.reverse();
    kept.join("\n")
}

/// The latest log lines, from the previous log file too. Runs on a background thread.
fn recent_log() -> String {
    let Some(path) = crate::crashlog::log_path() else {
        return t!("report.no_log").into_owned();
    };
    let Ok(current) = std::fs::read_to_string(path) else {
        return t!("report.no_log").into_owned();
    };
    // Missing (the log hasn't rotated yet) or unreadable: the current log alone.
    let previous = crate::crashlog::previous_log_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    log_tail(&previous, &current, LOG_BYTES)
}

/// Full report text. Runs on a background thread, except for the issue URL, which leaves out what
/// needs reading (`with_registry`).
fn compose(s: &Settings, with_log: bool, with_registry: bool) -> String {
    let mut out = format!(
        "## {}\n\n{}\n## {}\n\n{}\n## {}\n\n{}",
        t!("report.environment"),
        environment(),
        t!("report.settings"),
        settings_summary(s),
        t!("report.shell"),
        shell_integration(s, with_registry)
    );
    if with_log {
        use std::fmt::Write as _;
        let _ = write!(
            out,
            "\n## {}\n\n```\n{}\n```\n",
            t!("report.log"),
            recent_log()
        );
    }
    out
}

/// Where the log's lines begin in a report's `lines`: past its heading, an empty line and the
/// fence. The end when there is no log.
fn log_start(lines: &[&str]) -> usize {
    let heading = format!("## {}", t!("report.log"));
    let at = lines.iter().position(|line| *line == heading);
    at.map_or(lines.len(), |at| (at + 3).min(lines.len()))
}

/// A log line kept however old it is: a crash, or the panic before it.
fn says_crash(line: &str) -> bool {
    line.starts_with("[crash]") || line.contains("] panic (thread ")
}

/// Everything but letters, digits and `-_.~` is escaped in a URL query value.
const QUERY_VALUE: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// Percent-encodes a URL query value.
fn encode(text: &str) -> String {
    percent_encoding::utf8_percent_encode(text, QUERY_VALUE).to_string()
}

/// GitHub turns away longer new-issue URLs.
const MAX_URL: usize = 7_500;

/// New-issue URL on the bug report form, filled in: version, system (the form's Windows field) and
/// build in their fields, and in Log the report itself (already scrubbed) with the log lines that
/// help most that the URL can hold (`pick_for_url`). The whole report is on the clipboard as well.
pub(super) fn issue_url(repo: &str, report: &str) -> String {
    let windows = crate::platform::sys::windows_version()
        .map_or_else(String::new, |(a, b, c)| format!("{a}.{b} (build {c})"));
    let arch = if cfg!(target_arch = "aarch64") {
        "ARM64"
    } else {
        "x64"
    };
    let url = |log: &str| {
        format!(
            "https://github.com/{repo}/issues/new?template=bug_report.yml&title={}&version={}&windows={}&arch={}&log={}",
            encode(&t!("report.default_title")),
            encode(build_info::VERSION),
            encode(&windows),
            arch,
            encode(log)
        )
    };
    let whole = url(report);
    if whole.len() <= MAX_URL {
        return whole;
    }
    // What is left out is some of the log's lines (between its heading with the fence and the
    // closing fence): the ones that help stay, see `pick_for_url`.
    let lines: Vec<&str> = report.lines().collect();
    let start = log_start(&lines);
    let end = lines[start..]
        .iter()
        .rposition(|line| *line == "```")
        .map_or(lines.len(), |at| start + at);
    let (head, log, tail) = (&lines[..start], &lines[start..end], &lines[end..]);
    // Escaping is per byte, so the address grows by exactly what each line encodes to and a line
    // break (`%0A`): what is left over once the rest is in can be handed out line by line.
    let rest: Vec<&str> = head.iter().chain(tail).copied().collect();
    let room = MAX_URL.saturating_sub(url(&rest.join("\n")).len());
    let kept = pick_for_url(log, room);
    let mut text: Vec<&str> = head.to_vec();
    let mut in_gap = false;
    for (line, keep) in log.iter().zip(kept) {
        if keep {
            text.push(line);
        } else if !in_gap {
            text.push(GAP);
        }
        in_gap = !keep;
    }
    text.extend(tail);
    url(&text.join("\n"))
}

/// Marks where log lines are left out.
const GAP: &str = "…";

/// The line's level (`WARN`, `ERROR`...) in `[time LEVEL origin] message`.
fn level(line: &str) -> Option<&str> {
    line.strip_prefix('[')?
        .split_once(' ')?
        .1
        .split_whitespace()
        .next()
}

/// A log line that tells of a fault: an error or a crash.
fn says_error(line: &str) -> bool {
    says_crash(line) || level(line) == Some("ERROR")
}

/// A log line at the warning level.
fn says_warning(line: &str) -> bool {
    level(line) == Some("WARN")
}

/// Lines kept before and after the latest error, for what led to it and what followed.
const BEFORE_ERROR: usize = 4;
const AFTER_ERROR: usize = 6;

/// Which of the log's `lines` the new-issue address keeps (flags, in the lines' order) when `room`
/// bytes of it are left. First what helps: the lines around the latest error, then the crashes,
/// errors and warnings, the newest of each first; a quarter of the room is kept back for the
/// newest lines, which show what Fylix was doing last. A line is kept whole or not at all, so no
/// character or escape is cut, and a mark is reserved for every place lines may be missing.
fn pick_for_url(lines: &[&str], room: usize) -> Vec<bool> {
    // What a line adds to the address: its escaped text and the escaped line break.
    let cost = |line: &str| encode(line).len() + 3;
    let gap = cost(GAP);
    let mut room = room.saturating_sub(gap);
    let newest = room / 4;
    let mut kept = vec![false; lines.len()];
    let mut keep = |at: usize, reserve: usize, room: &mut usize| {
        let needs = cost(lines[at]) + reserve;
        if !kept[at] && needs + newest <= *room {
            kept[at] = true;
            *room -= needs;
        }
    };
    let latest = lines
        .iter()
        .rposition(|line| says_error(line))
        .or_else(|| lines.iter().rposition(|line| says_warning(line)));
    if let Some(latest) = latest {
        // The error itself first, so the lines around it can't crowd it out.
        keep(latest, gap, &mut room);
        let from = latest.saturating_sub(BEFORE_ERROR);
        let to = (latest + AFTER_ERROR).min(lines.len() - 1);
        for at in (from..=to).filter(|at| *at != latest) {
            keep(at, 0, &mut room);
        }
    }
    let kinds: [fn(&str) -> bool; 3] = [says_crash, says_error, says_warning];
    for kind in kinds {
        for at in (0..lines.len()).rev().filter(|at| kind(lines[*at])) {
            keep(at, gap, &mut room);
        }
    }
    // The rest of the room: the newest lines, in a row.
    for at in (0..lines.len()).rev() {
        if kept[at] {
            continue;
        }
        let needs = cost(lines[at]);
        if needs > room {
            break;
        }
        room -= needs;
        kept[at] = true;
    }
    kept
}

/// Prepares the report again in the background (card opened, an option changed, Refresh).
fn refresh_draft(cx: &mut App) {
    let mut d = draft(cx);
    d.generation += 1;
    d.loading = true;
    let (generation, with_log, mask) = (d.generation, d.include_log, d.mask_names);
    cx.set_global(d);
    let settings = SettingsStore::global(cx).read(cx).settings.clone();
    let (tx, rx) = flume::bounded::<String>(1);
    crate::explorer::spawn_thread("report-prepare", move || {
        let _ = tx.send(prepare(&settings, with_log, mask));
    });
    cx.spawn(async move |cx| {
        if let Ok(text) = rx.recv_async().await {
            cx.update(|cx| {
                let mut d = draft(cx);
                if d.generation == generation {
                    d.text = Some(text);
                    d.loading = false;
                    cx.set_global(d);
                }
            });
        }
    })
    .detach();
}

/// What to copy or save: the text the card shows when it is ready, plus the options to prepare
/// the same text if it isn't.
fn text_to_send(cx: &App) -> (Option<String>, bool, bool) {
    let d = draft(cx);
    (d.text.filter(|_| !d.loading), d.include_log, d.mask_names)
}

/// What a "Report a problem" button asks of the window: they use its shell and folders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReportAction {
    /// Copy the report; with a repository, also open a new issue there.
    Copy(Option<&'static str>),
    /// Save the report to Downloads.
    Save,
}

impl Workspace {
    /// A "Report a problem" button on the Settings page.
    pub(super) fn report(&mut self, action: ReportAction, cx: &mut Context<Self>) {
        match action {
            ReportAction::Copy(repo) => self.copy_report(repo, cx),
            ReportAction::Save => self.save_report(cx),
        }
    }

    /// Copies the full report to the clipboard, then, with `repo`, opens a new issue there filled
    /// in with it ([`issue_url`]).
    fn copy_report(&mut self, repo: Option<&'static str>, cx: &mut Context<Self>) {
        let settings = SettingsStore::global(cx).read(cx).settings.clone();
        let shell = Arc::clone(&self.active_view().read(cx).services.shell);
        let (shown, with_log, mask) = text_to_send(cx);
        let (tx, rx) = flume::bounded::<(Result<String, ReportError>, Option<String>)>(1);
        crate::explorer::spawn_thread("report-copy", move || {
            let text = shown.unwrap_or_else(|| prepare(&settings, with_log, mask));
            let result = shell
                .set_clipboard_text(&text)
                .map(|()| t!("report.copied").into_owned())
                .map_err(ReportError::from);
            let url = repo.map(|repo| issue_url(repo, &text));
            let _ = tx.send((result, url));
        });
        cx.spawn(async move |_, cx| {
            if let Ok((result, url)) = rx.recv_async().await {
                cx.update(|cx| {
                    let ok = result.is_ok();
                    cx.set_global(ReportNote(Some(result.map_err(|e| e.to_string()))));
                    if ok && let Some(url) = &url {
                        open_url(url, cx);
                    }
                });
            }
        })
        .detach();
    }

    /// Saves a timestamped report `.txt` to Downloads and selects it in the file list (in Fylix,
    /// not File Explorer).
    fn save_report(&mut self, cx: &mut Context<Self>) {
        let settings = SettingsStore::global(cx).read(cx).settings.clone();
        let explorer = self.active_view().read(cx);
        let shell = Arc::clone(&explorer.services.shell);
        let folder = explorer
            .places
            .iter()
            .find(|p| {
                matches!(
                    p.kind,
                    crate::shell::PlaceKind::Folder(crate::shell::KnownFolder::Downloads)
                )
            })
            .map(|p| p.path.clone());
        let (shown, with_log, mask) = text_to_send(cx);
        let (tx, rx) = flume::bounded::<Result<PathBuf, ReportError>>(1);
        crate::explorer::spawn_thread("report-save", move || {
            let result = (|| {
                let folder = folder.ok_or(ReportError::NoFolder)?;
                let stamp = shell
                    .local_parts(std::time::SystemTime::now())
                    .map_or_else(String::new, |[y, m, d, h, mi, _]| {
                        format!(" {y}-{m:02}-{d:02} {h:02}{mi:02}")
                    });
                let path = folder.join(format!("{}{stamp}.txt", t!("report.file_stem")));
                let text = shown.unwrap_or_else(|| prepare(&settings, with_log, mask));
                std::fs::write(&path, text).map_err(ReportError::Write)?;
                Ok(path)
            })();
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            if let Ok(result) = rx.recv_async().await {
                cx.update(|cx| {
                    // The saved report is waiting, selected, in the active tab once Settings
                    // closes; the note says where it went meanwhile.
                    if let Ok(path) = &result
                        && let (Some(dir), Some(name)) = (path.parent(), path.file_name())
                    {
                        let name = Arc::from(name.to_string_lossy().as_ref());
                        let dir = dir.to_path_buf();
                        let _ = this.update(cx, |ws, cx| {
                            ws.active_view().clone().update(cx, |v, cx| {
                                v.navigate_selecting(dir, fylix_core::NavKind::New, Some(name), cx);
                            });
                        });
                    }
                    let note = result
                        .map(|path| {
                            t!("report.saved", path = path.display().to_string()).into_owned()
                        })
                        .map_err(|e| e.to_string());
                    cx.set_global(ReportNote(Some(note)));
                });
            }
        })
        .detach();
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "The card reads top to bottom: what is sent, the options, the exact text, the actions"
)]
pub(super) fn report_card(
    open: bool,
    scroll: &gpui::ScrollHandle,
    scrollbar: &crate::scrollbar::ScrollbarDrag,
    cx: &mut Context<SettingsPanel>,
) -> gpui::AnyElement {
    let repo = build_info::RELEASES_REPO;
    let note = cx.try_global::<ReportNote>().cloned().unwrap_or_default().0;
    let mut actions = div().flex().flex_wrap().gap(theme::s_8());
    if !repo.is_empty() {
        actions = actions.child(button(
            "report-github",
            t!("report.github"),
            true,
            cx.listener(move |_, _: &gpui::ClickEvent, _, cx| {
                cx.emit(SettingsEvent::Report(ReportAction::Copy(Some(repo))));
            }),
        ));
    }
    actions = actions.child(button(
        "report-copy",
        t!("report.copy"),
        repo.is_empty(),
        cx.listener(|_, _: &gpui::ClickEvent, _, cx| {
            cx.emit(SettingsEvent::Report(ReportAction::Copy(None)));
        }),
    ));
    actions = actions.child(button(
        "report-save",
        t!("report.save"),
        false,
        cx.listener(|_, _: &gpui::ClickEvent, _, cx| {
            cx.emit(SettingsEvent::Report(ReportAction::Save));
        }),
    ));
    // Only when logging to a file (not in a debug build, which logs to the console).
    if crate::crashlog::log_path().is_some() {
        actions = actions.child(button(
            "report-log-file",
            t!("report.open_log"),
            false,
            // Settings closes and the log shows, selected, in the active tab.
            cx.listener(|_, _: &gpui::ClickEvent, _, cx| {
                if let Some(path) = crate::crashlog::log_path() {
                    cx.emit(SettingsEvent::Reveal(path.to_path_buf()));
                }
            }),
        ));
    }
    let d = draft(cx);
    // Prepared when the card is first opened; Refresh picks up newer log lines.
    if open && d.text.is_none() && !d.loading {
        cx.defer(refresh_draft);
    }
    let options = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme::s_16())
        .child(check_row(
            "report-mask",
            t!("report.mask_names"),
            d.mask_names,
            |cx| {
                let mut d = draft(cx);
                d.mask_names = !d.mask_names;
                cx.set_global(d);
                refresh_draft(cx);
            },
        ))
        .child(check_row(
            "report-log",
            t!("report.include_log"),
            d.include_log,
            |cx| {
                let mut d = draft(cx);
                d.include_log = !d.include_log;
                cx.set_global(d);
                refresh_draft(cx);
            },
        ))
        .child(div().flex_1())
        .child(button(
            "report-refresh",
            t!("report.refresh"),
            false,
            |_, _, cx: &mut App| refresh_draft(cx),
        ));
    let preview = d
        .text
        .clone()
        .filter(|_| !d.loading)
        .unwrap_or_else(|| t!("report.preview_loading").into_owned());
    let body = div()
        .flex()
        .flex_col()
        .gap(theme::s_12())
        .child(
            div()
                .text_size(theme::fs_12())
                .text_color(theme::text_subtle())
                .child(t!("report.what").to_string()),
        )
        .children((!repo.is_empty()).then(|| {
            div()
                .text_size(theme::fs_12())
                .text_color(theme::text_subtle())
                .child(t!("report.paste_hint").into_owned())
        }))
        .child(options)
        .child(crate::scrollbar::nested(
            div()
                .id("report-preview")
                .debug_selector(|| "report-preview".to_owned())
                .max_h(crate::theme::scaled_px(280.))
                .overflow_y_scroll()
                .track_scroll(scroll)
                .px(theme::s_12())
                .py(theme::s_8())
                .rounded(theme::r_8())
                .bg(theme::wash())
                .font_family(theme::MONO_FONT)
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(SharedString::from(preview)),
            scroll,
            Rc::clone(scrollbar),
        ))
        .child(actions)
        .children(note.map(|note| {
            let (icon, color, text) = match note {
                Ok(text) => (Icon::Check, theme::signal(), text),
                Err(e) => (Icon::Close, theme::danger(), e),
            };
            div()
                .flex()
                .items_center()
                .gap(theme::s_8())
                .min_h(crate::theme::scaled_px(28.))
                .child(
                    svg()
                        .path(icon.path())
                        .size(theme::icon_sm())
                        .text_color(color),
                )
                .child(div().text_size(theme::fs_12()).child(text))
        }))
        .into_any_element();
    expander(
        "report",
        Icon::Feedback,
        t!("report.title"),
        t!("report.desc"),
        div().into_any_element(),
        open,
        body,
        cx,
    )
}

#[cfg(test)]
impl Workspace {
    /// Shows `text` as the prepared report, so a test needn't wait for the log.
    pub(crate) fn set_report_text_for_test(text: String, cx: &mut App) {
        let mut d = draft(cx);
        // Newer than any preparation still running.
        d.generation += 1;
        d.text = Some(text);
        d.loading = false;
        cx.set_global(d);
    }
}

/// A check box with its label, like the "Remember" box in the network dialog.
pub(super) fn check_row(
    id: &'static str,
    label: std::borrow::Cow<'static, str>,
    on: bool,
    toggle: impl Fn(&mut App) + 'static,
) -> gpui::AnyElement {
    crate::components::Checkbox::new(id, label.into_owned(), on)
        .key_stop()
        .text_size(theme::fs_13())
        .on_toggle(move |_, _, cx| toggle(cx))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{MAX_URL, compose, encode, issue_url, log_tail};
    use rust_i18n::t;

    #[test]
    fn issue_urls_are_encoded_and_short_enough() {
        // Multi-byte UTF-8 is percent-encoded byte by byte.
        assert_eq!(encode("a b/中"), "a%20b%2F%E4%B8%AD");
        let report = compose(&crate::settings::Settings::default(), false, false);
        assert!(
            report.contains(", start Home\n"),
            "the start location (#116)"
        );
        assert!(
            report.contains(", per-folder views true\n"),
            "whether folders remember their views (#124)"
        );
        let url = issue_url("me/fylix-releases", &report);
        assert!(url.starts_with(
            "https://github.com/me/fylix-releases/issues/new?template=bug_report.yml&title="
        ));
        assert!(url.contains(&format!("&version={}", encode(crate::build_info::VERSION))));
        assert!(url.contains("&arch=x64") || url.contains("&arch=ARM64"));
        assert!(
            url.contains(&format!("&log={}", &encode(&report)[..40])),
            "the report goes in Log"
        );
        assert!(!url.contains(' '));
    }

    /// A log that just restarted still has its earlier lines in the report: the previous log's
    /// newest lines come before the current log's, and only whole lines are kept.
    #[test]
    fn the_log_tail_continues_into_the_previous_log() {
        let previous = "p1\np2\np3\n";
        let current = "c1\nc2\n";
        assert_eq!(log_tail(previous, current, 1000), "p1\np2\np3\nc1\nc2");
        // Room for three lines of three bytes: the newest ones, none cut in half.
        assert_eq!(log_tail(previous, current, 11), "p3\nc1\nc2");
        assert_eq!(log_tail("", current, 1000), "c1\nc2");
        assert_eq!(log_tail(previous, "", 1000), "p1\np2\np3");
    }

    /// A log tail far longer than a URL still comes out with its newest lines and fast.
    #[test]
    fn a_very_long_log_still_fits_the_url() {
        let lines: Vec<String> = (0..3000)
            .map(|i| format!("[2026-11-16T00:00:00Z INFO  fylix] line number {i} with some words"))
            .collect();
        let report = format!(
            "## Environment\n\n- Fylix: x\n\n## {}\n\n```\n{}\n```\n",
            t!("report.log"),
            lines.join("\n")
        );
        let url = issue_url("me/fylix", &report);
        assert!(url.len() <= MAX_URL, "{}", url.len());
        assert!(url.contains(&encode("line number 2999 ")));
    }

    /// A long log is cut from the oldest lines: the report's sections and the newest lines stay.
    #[test]
    fn a_long_log_keeps_its_newest_lines() {
        let lines: Vec<String> = (0..400)
            .map(|i| format!("[2026-11-16T00:00:00Z INFO  fylix] line number {i} with some words"))
            .collect();
        let report = format!(
            "## Environment\n\n- Fylix: x\n\n## {}\n\n```\n{}\n```\n",
            t!("report.log"),
            lines.join("\n")
        );
        let url = issue_url("me/fylix", &report);
        assert!(url.len() <= MAX_URL, "{}", url.len());
        assert!(
            url.contains(&encode("line number 399 ")),
            "newest line kept"
        );
        assert!(
            !url.contains(&encode("line number 0 ")),
            "oldest line dropped"
        );
        assert!(url.contains(&encode("## Environment")), "sections kept");
    }

    /// An old error and a crash stay in the address with the lines around the error, though the
    /// lines between them and the newest ones are left out, a gap marked where they were.
    #[test]
    fn a_long_log_keeps_its_errors_and_their_surroundings() {
        let lines: Vec<String> = (0..3000)
            .map(|i| match i {
                100 => "[2026-11-16T00:00:00Z ERROR fylix] the copy failed".to_owned(),
                50 => "[crash] panic (thread main) at x".to_owned(),
                _ => format!("[2026-11-16T00:00:00Z INFO  fylix] line number {i} with some words"),
            })
            .collect();
        let report = format!(
            "## Environment\n\n- Fylix: x\n\n## {}\n\n```\n{}\n```\n",
            t!("report.log"),
            lines.join("\n")
        );
        let url = issue_url("me/fylix", &report);
        assert!(url.len() <= MAX_URL, "{}", url.len());
        assert!(url.contains(&encode("the copy failed")), "the error kept");
        assert!(url.contains(&encode("line number 99 ")), "what led to it");
        assert!(url.contains(&encode("line number 101 ")), "what followed");
        assert!(url.contains(&encode("[crash] panic")), "the crash kept");
        assert!(
            url.contains(&encode("line number 2999 ")),
            "the newest line kept"
        );
        assert!(
            !url.contains(&encode("line number 75 ")),
            "between them left out"
        );
        assert!(url.contains(&encode(super::GAP)), "the gap marked");
    }
}
