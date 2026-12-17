//! Back and forward across tabs (`core::timeline`). Each pane keeps its own folder history; the
//! timeline records the order of navigations (in any pane) and switches between tabs,
//! so back first undoes what happened in the current tab and, past its first folder, returns to
//! the tab you came from. "Within the current tab" in settings turns it off: back and forward
//! then only ever move the pane they act on.
//!
//! Alt+Left/Right, the mouse buttons and the panes' toolbar buttons all come through here when
//! the timeline is on (caught before the panes see them). So does a two-finger swipe on a
//! touchpad (#70).

use std::time::{Duration, Instant};

use fylix_core::NavKind;
use fylix_core::timeline::{Step, Timeline};
use gpui::{
    AnyElement, App, ClickEvent, Context, EntityId, MouseButton, MouseDownEvent, ScrollDelta,
    ScrollEvent, WeakEntity, Window, div, prelude::*,
};

use super::Workspace;
use crate::assets::Icon;
use crate::explorer::{GoBack, GoForward};
use crate::settings::{NavScope, SettingsStore};
use crate::theme;

#[derive(Default)]
pub(super) struct NavState {
    timeline: Timeline<EntityId>,
    /// The active pane when last checked, to notice switches.
    last_active: Option<EntityId>,
    /// Back or forward is switching panes itself: not a new step.
    replaying: bool,
    swipe: Swipe,
}

/// A two-finger swipe across the touchpad, as Windows reports it: through Direct Manipulation, as
/// a precision touchpad does, pixels with a start and an end (#1635); else horizontal wheel
/// messages in fractions of a notch, with no start or end, where messages closer than
/// [`SWIPE_GAP`] are one swipe. Inertia included, one swipe moves one step.
#[derive(Default)]
struct Swipe {
    /// Lines moved sideways so far, positive toward back.
    lines: f32,
    /// Lines moved up or down meanwhile (pixels only): a scroll mostly down the list that drifts
    /// sideways is no swipe.
    down: f32,
    last: Option<Instant>,
    done: bool,
}

/// A row of an open menu, held by a test (`Workspace::menu_row_for_test`).
#[cfg(test)]
pub(crate) struct MenuRow(pub(in crate::workspace) super::sidebar::SidebarAction);

/// A pause longer than this starts a new swipe.
const SWIPE_GAP: Duration = Duration::from_millis(250);
/// How far a swipe goes before it counts, in wheel lines (a notch is three by default).
const SWIPE_LINES: f32 = 6.;
/// Pixels a touchpad's swipe counts as one wheel line: [`SWIPE_LINES`] is then 120 px.
const SWIPE_LINE_PX: f32 = 20.;

impl Workspace {
    /// Whether back and forward follow the timeline across tabs (the default).
    pub(super) fn across_tabs(cx: &mut App) -> bool {
        SettingsStore::global(cx).read(cx).settings.nav_scope == NavScope::AcrossTabs
    }

    fn pane_of(&self, id: EntityId) -> Option<(usize, usize)> {
        self.tabs.iter().enumerate().find_map(|(t, tab)| {
            tab.panes
                .iter()
                .position(|p| p.view.entity_id() == id)
                .map(|p| (t, p))
        })
    }

    /// Records a change of the active pane as a step. Called wherever the active pane may change.
    pub(super) fn note_active(&mut self, cx: &mut Context<Self>) {
        let now = self.active_view().entity_id();
        let before = self.nav.last_active.replace(now);
        // Only a change of tab is a step: moving between the sides of a split view is not.
        if let Some(before) = before
            && before != now
            && !self.nav.replaying
            && self
                .pane_of(before)
                .is_some_and(|(tab, _)| tab != self.active)
        {
            self.nav.timeline.record_switch(before, now);
            self.sync_nav_buttons(cx);
        }
    }

    /// A navigation that `view`'s history recorded.
    pub(super) fn note_navigation(&mut self, view: EntityId, cx: &mut Context<Self>) {
        self.nav.timeline.record_nav(view);
        self.sync_nav_buttons(cx);
    }

    /// `view` went back by itself (a page over it closed onto the folder it was opened from): the
    /// timeline's step for opening the page is undone with it, so Forward can redo both.
    pub(super) fn undo_nav_step(&mut self, view: EntityId, cx: &mut Context<Self>) {
        if self.nav.timeline.behind().next() == Some(&Step::Nav(view)) {
            self.nav.timeline.back();
            self.sync_nav_buttons(cx);
        }
    }

    /// Back (or forward) one step on the timeline. Steps of closed panes, and navigations the
    /// pane can no longer undo, are skipped.
    pub(super) fn step_timeline(
        &mut self,
        back: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        loop {
            let step = if back {
                self.nav.timeline.back()
            } else {
                self.nav.timeline.forward()
            };
            let Some(step) = step else {
                break;
            };
            match step {
                Step::Nav(id) => {
                    let Some((t, p)) = self.pane_of(id) else {
                        continue;
                    };
                    let view = self.tabs[t].panes[p].view.clone();
                    if !Self::pane_can(&view, back, cx) {
                        continue;
                    }
                    self.replay_activate(t, p, window, cx);
                    view.update(cx, |e, cx| {
                        if back {
                            e.go_back(&GoBack, window, cx);
                        } else {
                            e.go_forward(&GoForward, window, cx);
                        }
                    });
                    break;
                }
                Step::Switch { from, to } => {
                    let Some((t, p)) = self.pane_of(if back { from } else { to }) else {
                        continue;
                    };
                    self.replay_activate(t, p, window, cx);
                    break;
                }
            }
        }
        self.sync_nav_buttons(cx);
    }

    /// A sideways scroll anywhere in the window: a two-finger swipe on a precision touchpad goes
    /// back (fingers moving right) or forward, like a browser, once the list can't scroll that
    /// way itself. A mouse wheel tilted sideways sends whole notches and is left alone.
    pub(super) fn on_swipe(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Sideways and down, in lines; `pixels`: a precision touchpad's, which says where its
        // gesture starts.
        let (x, y, pixels) = match event.delta {
            ScrollDelta::Lines(d) => (d.x, d.y, false),
            ScrollDelta::Pixels(d) => (
                f32::from(d.x) / SWIPE_LINE_PX,
                f32::from(d.y) / SWIPE_LINE_PX,
                true,
            ),
        };
        if !SettingsStore::global(cx).read(cx).settings.swipe_nav {
            return;
        }
        // A touchpad's gesture moving only down still counts against it being a swipe.
        if pixels && x == 0. {
            if event.touch_phase == gpui::TouchPhase::Started {
                self.nav.swipe = Swipe::default();
            }
            self.nav.swipe.down += y.abs();
            return;
        }
        if x == 0. || (!pixels && y != 0.) {
            return;
        }
        let now = Instant::now();
        let ongoing = if pixels {
            event.touch_phase != gpui::TouchPhase::Started
        } else {
            self.nav
                .swipe
                .last
                .is_some_and(|last| now.duration_since(last) < SWIPE_GAP)
        };
        if !ongoing {
            // A mouse wheel tilted sideways sends whole notches.
            if !pixels && x.fract() == 0. {
                return;
            }
            self.nav.swipe = Swipe::default();
        }
        let swipe = &mut self.nav.swipe;
        swipe.last = Some(now);
        swipe.down += y.abs();
        let back = x > 0.;
        let list_scrolls =
            self.page_focus(cx).is_none() && self.active_view().read(cx).can_scroll_sideways(back);
        let swipe = &mut self.nav.swipe;
        if list_scrolls || (swipe.lines != 0. && (swipe.lines > 0.) != back) {
            swipe.lines = 0.;
        }
        if list_scrolls {
            return;
        }
        swipe.lines += x;
        // Mostly sideways: a scroll down the list that drifts is none.
        let sideways = swipe.lines.abs() > 2. * swipe.down;
        if swipe.done || swipe.lines.abs() < SWIPE_LINES || !sideways {
            return;
        }
        swipe.done = true;
        self.go_in_history(back, window, cx);
    }

    /// Back or forward from outside a pane (mouse buttons, swipes): follows the timeline or moves
    /// the active pane.
    pub(crate) fn go_in_history(
        &mut self,
        back: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Self::across_tabs(cx) {
            self.step_timeline(back, window, cx);
            return;
        }
        let view = self.active_view().clone();
        view.update(cx, |e, cx| {
            if back {
                e.go_back(&GoBack, window, cx);
            } else {
                e.go_forward(&GoForward, window, cx);
            }
        });
    }

    /// The menu of a back or forward button: the folders of `view`'s own history, nearest first,
    /// as the button moves only its pane (the step across tabs is Alt+Left/Right's and the mouse
    /// buttons'). Nothing opens when there is nothing to list.
    pub(super) fn open_history_menu(
        &mut self,
        view: &gpui::Entity<crate::explorer::Explorer>,
        back: bool,
        position: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        let pane = view.entity_id();
        let items: Vec<_> = view
            .read(cx)
            .history_menu(back)
            .into_iter()
            .enumerate()
            .map(|(ix, loc)| {
                (
                    super::sidebar::location_name(&loc).into(),
                    super::sidebar::SidebarAction::HistoryJump {
                        pane,
                        back,
                        steps: ix + 1,
                        loc,
                    },
                )
            })
            .collect();
        if items.is_empty() {
            self.menu = None;
            cx.notify();
        } else {
            self.open_sidebar_menu(position, items, cx);
        }
    }

    /// Back, forward, up and refresh on a page that replaces the panes (Home, Settings, the
    /// Recycle Bin, What's new), where a folder has the pane row's. Like the pane row's, they
    /// act on the active pane's own history. Back closes a page with nothing before it
    /// (Settings and What's new always) and shows the folder under it. Up and refresh are off: a
    /// page has no parent folder and no listing.
    pub(super) fn page_nav(&self, ws: WeakEntity<Self>, cx: &App) -> AnyElement {
        use crate::explorer::{ghost_button, ghost_button_signal};
        use rust_i18n::t;
        let view = self.active_view().clone();
        let (can_back, can_forward, _) = view.read(cx).nav_state();
        let closes = self.settings_open() || self.whats_new_open() || !can_back;
        let history_menu = |back: bool| {
            let (ws, view) = (ws.clone(), view.clone());
            move |e: &MouseDownEvent, _: &mut Window, cx: &mut App| {
                let _ = ws.update(cx, |this, cx| {
                    this.open_history_menu(&view, back, e.position, cx);
                });
            }
        };
        let back = if closes {
            let ws = ws.clone();
            ghost_button(
                "back",
                Icon::ArrowLeft,
                true,
                t!("nav.back"),
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    let _ = ws.update(cx, |this, cx| this.close_pages(window, cx));
                },
            )
            .into_any_element()
        } else {
            let to = view.clone();
            div()
                .on_mouse_down(MouseButton::Right, history_menu(true))
                .child(crate::spring::back_target(
                    "page",
                    crate::spring::Target::Workspace(ws.clone()),
                    can_back,
                    ghost_button(
                        "back",
                        Icon::ArrowLeft,
                        can_back,
                        view.read(cx).nav_tip(true),
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            to.update(cx, |e, cx| e.go_back(&GoBack, window, cx));
                        },
                    ),
                    cx,
                ))
                .into_any_element()
        };
        let to = view.clone();
        let forward = div()
            .on_mouse_down(MouseButton::Right, history_menu(false))
            .child(ghost_button(
                "forward",
                Icon::ArrowRight,
                can_forward,
                view.read(cx).nav_tip(false),
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    to.update(cx, |e, cx| e.go_forward(&GoForward, window, cx));
                },
            ));
        let off = |_: &ClickEvent, _: &mut Window, _: &mut App| {};
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_2())
            .child(back)
            .child(forward)
            .child(ghost_button("up", Icon::ArrowUp, false, t!("nav.up"), off))
            .child(ghost_button_signal(
                "refresh",
                Icon::Refresh,
                false,
                false,
                t!("nav.refresh"),
                off,
            ))
            .into_any_element()
    }

    /// Back on a page with nothing before it: closes the page and shows the folder under it.
    fn close_pages(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_settings(&super::settings_panel::CloseSettings, window, cx);
        self.close_recycle(window, cx);
        self.close_home(window, cx);
        self.close_whats_new(window, cx);
    }

    /// The step back (or forward) on the timeline would take, skipping the ones it skips.
    fn next_step(&self, back: bool, cx: &App) -> Option<Step<EntityId>> {
        let usable = |step: &&Step<EntityId>| match **step {
            Step::Nav(id) => self
                .pane_of(id)
                .is_some_and(|(t, p)| Self::pane_can(&self.tabs[t].panes[p].view, back, cx)),
            Step::Switch { from, to } => self.pane_of(if back { from } else { to }).is_some(),
        };
        if back {
            self.nav.timeline.behind().find(usable).copied()
        } else {
            self.nav.timeline.ahead().find(usable).copied()
        }
    }

    /// Chose a folder in a history menu: goes there in one step. The history may have changed
    /// since the menu opened (a folder finished loading, Back with the keyboard): the folder is
    /// looked up again, and nothing happens if it is no longer on that side. The timeline's steps
    /// for the folders passed over are used up once the folder opens ([`Self::history_landed`]),
    /// so Back and Forward stay in line.
    pub(super) fn jump_in_history(
        &mut self,
        pane: EntityId,
        back: bool,
        steps: usize,
        target: &fylix_core::Location,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((t, p)) = self.pane_of(pane) else {
            return;
        };
        let view = self.tabs[t].panes[p].view.clone();
        let Some(steps) = view.read(cx).history_steps_to(back, steps, target) else {
            return;
        };
        if !view.update(cx, |e, cx| e.go_to_history(back, steps, cx)) {
            return;
        }
        if (t, p) != (self.active, self.tabs[t].active_pane) {
            self.replay_activate(t, p, window, cx);
        }
        self.sync_nav_buttons(cx);
    }

    /// A pane arrived somewhere. After a jump from a history menu, the timeline's steps for the
    /// folders passed over are used up; a jump that never arrived (the folder is gone) leaves
    /// the timeline as it was. Its history menu, if open, would list stale folders: it closes.
    pub(super) fn history_landed(&mut self, pane: EntityId, kind: NavKind, cx: &mut Context<Self>) {
        if let NavKind::Jump { back, steps } = kind {
            self.nav.timeline.shift(pane, steps, back);
            self.sync_nav_buttons(cx);
        }
        if kind != NavKind::Refresh && self.menu_lists_history_of(pane) {
            self.menu = None;
            cx.notify();
        }
    }

    /// Chooses a row taken earlier with [`Self::menu_row_for_test`].
    #[cfg(test)]
    pub(crate) fn run_menu_row_for_test(
        &mut self,
        row: MenuRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.run_sidebar_action(row.0, window, cx);
    }

    fn pane_can(view: &gpui::Entity<crate::explorer::Explorer>, back: bool, cx: &App) -> bool {
        view.read(cx).can_go(back)
    }

    fn replay_activate(&mut self, t: usize, p: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.nav.replaying = true;
        self.activate_pane(t, p, window, cx);
        self.nav.replaying = false;
    }

    /// Whether back or forward has a step it can take.
    fn can_step(&self, back: bool, cx: &App) -> bool {
        self.next_step(back, cx).is_some()
    }

    /// The panes' back and forward buttons show what the timeline can do when it is on, and the
    /// pane's own history when it is off.
    pub(super) fn sync_nav_buttons(&self, cx: &mut Context<Self>) {
        let global =
            Self::across_tabs(cx).then(|| (self.can_step(true, cx), self.can_step(false, cx)));
        let views: Vec<_> = self
            .tabs
            .iter()
            .flat_map(|t| t.panes.iter().map(|p| p.view.clone()))
            .collect();
        for view in views {
            view.update(cx, |e, cx| {
                if e.global_nav != global {
                    e.global_nav = global;
                    cx.notify();
                }
            });
        }
    }
}
