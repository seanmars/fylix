//! Settings › Sorting: what new tabs show, the folders' own views, and the details columns.

use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use gpui::{AnyElement, App, ClickEvent, Context, SharedString, Window, div, prelude::*, svg};
use rust_i18n::t;

use super::rows::{Ui, card, choice, regroup, set, switch, text_button, wrapping_card};
use super::{Page, SettingsPanel};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::explorer::{IconSize, ViewMode};
use crate::keynav::KeyStop as _;
use crate::settings::{FolderOrder, Settings, SortBy};
use crate::theme;

#[expect(
    clippy::too_many_lines,
    reason = "the page's cards, in the order shown"
)]
pub(super) fn draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> Vec<AnyElement> {
    let Page { s, ui, panel, .. } = *p;
    let sorting = vec![
        wrapping_card(
            "columns-card",
            Icon::ViewColumns,
            t!("settings.columns"),
            Some(t!("settings.columns_desc")),
            column_toggles(s),
        ),
        card(
            Icon::Info,
            t!("settings.dates"),
            None,
            choice(
                "dates",
                &[
                    (false, crate::prefs::dates_label(false)),
                    (true, crate::prefs::dates_label(true)),
                ],
                s.full_dates,
                |st, v| st.full_dates = v,
                ui,
            ),
        ),
        card(
            Icon::Drive,
            t!("settings.size_units"),
            None,
            choice(
                "size-units",
                &[
                    (false, t!("settings.size_units_binary")),
                    (true, t!("settings.size_units_decimal")),
                ],
                s.decimal_sizes,
                |st, v| st.decimal_sizes = v,
                ui,
            ),
        ),
        card(
            Icon::ViewList,
            t!("settings.default_view"),
            None,
            choice(
                "default-view",
                &[
                    (ViewMode::Details, t!("settings.view_details")),
                    (ViewMode::Icons, t!("settings.view_icons")),
                    (ViewMode::Columns, t!("settings.view_columns")),
                ],
                s.default_view,
                |st, v| st.default_view = v,
                ui,
            ),
        ),
        card(
            Icon::ViewGrid,
            t!("view.icon_size"),
            Some(t!("settings.default_icon_size_desc")),
            icon_size_slider(s.default_icon_size, Rc::clone(&panel.icon_size_drag)),
        ),
        card(
            Icon::Sort,
            t!("settings.sort_by"),
            // With per-folder memory on, the default reaches folders, not tabs
            Some(if s.remember_folder_views {
                t!("settings.sort_by_desc_folders")
            } else {
                t!("settings.sort_by_desc")
            }),
            choice(
                "sort-by",
                &[
                    (SortBy::Name, t!("col.name")),
                    (SortBy::Modified, t!("col.modified")),
                    (SortBy::Type, t!("col.type")),
                    (SortBy::Size, t!("col.size")),
                    (SortBy::Created, t!("col.created")),
                ],
                s.sort_by,
                |st, v| {
                    st.sort_by = v;
                    // The same column twice is no second sort
                    if st.then_by == Some(v) {
                        st.then_by = None;
                    }
                },
                ui,
            ),
        ),
        card(
            Icon::ArrowUp,
            t!("settings.sort_direction"),
            None,
            choice(
                "sort-direction",
                &[
                    (false, t!("settings.ascending")),
                    (true, t!("settings.descending")),
                ],
                s.sort_descending,
                |st, v| st.sort_descending = v,
                ui,
            ),
        ),
        card(
            Icon::Sort,
            t!("settings.then_by"),
            Some(t!("settings.then_by_desc")),
            then_by_controls(s, ui),
        ),
        card(
            Icon::ViewList,
            t!("settings.group_rows"),
            Some(t!("settings.group_rows_desc")),
            switch("group-rows", s.group_rows, |st| {
                st.group_rows = !st.group_rows;
            }),
        ),
        card(
            Icon::Subfolders,
            t!("settings.details_tree"),
            Some(t!("settings.details_tree_desc")),
            switch("details-tree", s.details_tree, |st| {
                st.details_tree = !st.details_tree;
            }),
        ),
        card(
            Icon::Subfolders,
            t!("settings.folders"),
            None,
            choice(
                "folders",
                &folder_order_options(),
                s.folders,
                |st, v| st.folders = v,
                ui,
            ),
        ),
        folder_views_card(s, cx),
    ];
    regroup(
        sorting,
        &[
            (Some(t!("settings.group_new_tabs")), &[3, 4, 5, 6, 7, 10]),
            (Some(t!("settings.group_folder_views")), &[11]),
            (Some(t!("settings.group_details")), &[0, 1, 2, 8, 9]),
        ],
    )
}

/// The second sort: its column (or none), and its direction once a column is picked.
fn then_by_controls(s: &Settings, ui: &Ui) -> AnyElement {
    let current = s.second_sort();
    div()
        .flex()
        .items_center()
        .gap(theme::s_8())
        .when(current.is_some(), |d| {
            d.child(choice(
                "then-direction",
                &[
                    (false, t!("settings.ascending")),
                    (true, t!("settings.descending")),
                ],
                s.then_descending,
                |st, v| st.then_descending = v,
                ui,
            ))
        })
        .child(choice(
            "then-by",
            &then_by_options(s.sort_by),
            current,
            |st, v| st.then_by = v,
            ui,
        ))
        .into_any_element()
}

/// The "Then by" dropdown's options: none, then every column the first sort doesn't use.
fn then_by_options(first: SortBy) -> Vec<(Option<SortBy>, Cow<'static, str>)> {
    let columns = [
        (SortBy::Name, t!("col.name")),
        (SortBy::Modified, t!("col.modified")),
        (SortBy::Type, t!("col.type")),
        (SortBy::Size, t!("col.size")),
        (SortBy::Created, t!("col.created")),
    ];
    std::iter::once((None, t!("settings.then_by_none")))
        .chain(
            columns
                .into_iter()
                .filter(|(by, _)| *by != first)
                .map(|(by, label)| (Some(by), label)),
        )
        .collect()
}

/// The default icon size: the slider of the view options flyout, between a small and a large grid
/// glyph, after the size it is at. The setting (and the tabs following it) changes while dragging.
fn icon_size_slider(size: IconSize, dragging: Rc<Cell<bool>>) -> AnyElement {
    let track = crate::slider::slider(
        size.fraction(),
        dragging,
        Rc::new(|fraction: f32, _: &mut Window, cx: &mut App| {
            set_default_icon_size(IconSize::from_fraction(fraction), cx);
        }),
    )
    .w(theme::scaled_px(200.));
    let glyph = |edge: gpui::Pixels| {
        svg()
            .path(Icon::ViewGrid.path())
            .size(edge)
            .flex_none()
            .text_color(theme::text_subtle())
    };
    let label = size.label().into_owned();
    // A tab stop of its own: Left and Right move through the Ctrl+wheel stops, Home and End to
    // either end, as a Windows slider (#322).
    div()
        .id("default-icon-size")
        .debug_selector(|| "default-icon-size".to_owned())
        .a11y(gpui::Role::Slider, t!("view.icon_size").into_owned())
        .when(crate::a11y::active(), |d| d.aria_value(label.clone()))
        .key_stop()
        .rounded(theme::r_8())
        .on_key_down(move |event: &gpui::KeyDownEvent, _, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            let to = match event.keystroke.key.as_str() {
                "left" | "down" => size.smaller(),
                "right" | "up" => size.larger(),
                "home" => Some(IconSize::SMALL),
                "end" => Some(IconSize::LARGEST),
                _ => return,
            };
            cx.stop_propagation();
            if let Some(to) = to {
                set_default_icon_size(to, cx);
            }
        })
        .flex()
        .items_center()
        .gap(theme::s_8())
        .child(
            div()
                .min_w(theme::scaled_px(72.))
                .text_right()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(label),
        )
        .child(glyph(theme::icon_sm()))
        .child(track)
        .child(glyph(theme::icon()))
        .into_any_element()
}

fn set_default_icon_size(size: IconSize, cx: &mut App) {
    if crate::settings::SettingsStore::global(cx)
        .read(cx)
        .settings
        .default_icon_size
        != size
    {
        set(cx, |st| st.default_icon_size = size);
    }
}

/// The "Folders" dropdown's options (#499): before files (File Explorer), always first, mixed.
fn folder_order_options() -> [(FolderOrder, Cow<'static, str>); 3] {
    [
        (FolderOrder::First, t!("settings.folders_first")),
        (
            FolderOrder::AlwaysFirst,
            t!("settings.folders_always_first"),
        ),
        (FolderOrder::Mixed, t!("settings.folders_mixed")),
    ]
}

/// Visible columns: independently toggled chips (accent colored when on). The header's right-click
/// menu flips the same settings.
fn column_toggles(s: &Settings) -> AnyElement {
    use crate::prefs::Col;
    let chip = |col: Col| {
        let on = col.enabled_in(s);
        div()
            .id(("col-chip", col as usize))
            .a11y_toggle(col.label().into_owned(), on)
            .key_stop()
            .h(theme::s_24())
            .px(theme::s_12())
            .flex()
            .items_center()
            .rounded(theme::R_FULL)
            .border_1()
            .cursor_pointer()
            .text_size(theme::fs_12())
            .when(on, |d| {
                d.bg(theme::signal_wash())
                    .border_color(theme::signal_line())
                    .text_color(theme::text())
            })
            .when(!on, |d| {
                d.border_color(theme::line_strong())
                    .text_color(theme::text_subtle())
                    .hover(|s| s.bg(theme::wash()))
            })
            .child(SharedString::from(col.label().into_owned()))
            .on_click(move |_, _, cx| {
                set(cx, |st| {
                    if let Some(on) = col.setting(st) {
                        *on = !*on;
                    }
                });
            })
    };
    div()
        .debug_selector(|| "column-chips".to_owned())
        .flex()
        .flex_wrap()
        .justify_end()
        .gap(theme::s_6())
        .children(
            Col::ALL
                .into_iter()
                .filter(|c| Col::MOVABLE.contains(c))
                .map(chip),
        )
        .into_any_element()
}

/// "Remember view for each folder": the switch, and next to it a way to forget every folder.
/// The button only shows while something is remembered, so pressing it visibly does something.
fn folder_views_card(s: &Settings, cx: &mut App) -> AnyElement {
    let remembered = crate::folder_views::FolderViewStore::global(cx)
        .read(cx)
        .len();
    let reset = if remembered > 0 {
        text_button(
            "reset-folder-views",
            t!("settings.folder_views_reset"),
            |_: &ClickEvent, _, cx: &mut App| {
                let store = crate::folder_views::FolderViewStore::global(cx);
                store.update(cx, crate::folder_views::FolderViewStore::clear);
            },
        )
    } else {
        div()
            .text_size(theme::fs_12())
            .text_color(theme::text_subtle())
            .child(t!("settings.folder_views_none").to_string())
            .into_any_element()
    };
    card(
        Icon::Folder,
        t!("settings.folder_views"),
        Some(t!("settings.folder_views_desc")),
        div()
            .flex()
            .items_center()
            .gap(theme::s_12())
            .child(reset)
            .child(switch("folder-views", s.remember_folder_views, |st| {
                st.remember_folder_views = !st.remember_folder_views;
            }))
            .into_any_element(),
    )
}

#[cfg(test)]
mod folder_order_tests {
    use super::*;

    /// #499: the Folders dropdown has three choices, each with its own words and value.
    #[test]
    fn the_folders_dropdown_has_three_options() {
        let options = folder_order_options();
        let values: Vec<FolderOrder> = options.iter().map(|(v, _)| *v).collect();
        assert_eq!(
            values,
            [
                FolderOrder::First,
                FolderOrder::AlwaysFirst,
                FolderOrder::Mixed
            ]
        );
        let mut labels: Vec<String> = options.iter().map(|(_, l)| l.to_string()).collect();
        assert!(labels.iter().all(|l| !l.is_empty()));
        labels.sort();
        labels.dedup();
        assert_eq!(labels.len(), 3, "three different labels");
    }
}
