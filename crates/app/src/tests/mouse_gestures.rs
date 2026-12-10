//! GPUI tests for mouse gestures (`explorer/gesture.rs`): real right-button events in the file
//! list, with `Settings::mouse_gestures` on.

use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point, point, px};

use super::*;

/// `C:\g` and then `C:\g\sub` opened in one tab, gestures on; returns the centre of `b.txt`'s row
/// in `sub`.
fn gesture_folder(
    cx: &mut TestAppContext,
) -> (Entity<Explorer>, &mut VisualTestContext, Point<Pixels>) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\g", vec![dir("sub"), file("a.txt", 1)]);
    fs.insert_dir(r"C:\g\sub", vec![file("b.txt", 1)]);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\g");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\g"));
    view.update(cx, |e, cx| {
        e.navigate(PathBuf::from(r"C:\g\sub"), NavKind::New, cx);
    });
    wait_until(cx, &view, "sub", loaded(r"C:\g\sub"));
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .update(cx, |s, cx| s.update(|st| st.mouse_gestures = true, cx));
    });
    cx.run_until_parked();
    let (bounds, row) = view.update(cx, |v, _| (v.list_bounds_for_test(), v.row_height()));
    let on_b = point(bounds.left() + px(160.), bounds.top() + row * 0.5);
    (view, cx, on_b)
}

fn right_down(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_event(MouseDownEvent {
        position: at,
        modifiers: Modifiers::none(),
        button: MouseButton::Right,
        click_count: 1,
        first_mouse: false,
    });
    cx.run_until_parked();
}

fn right_up(cx: &mut VisualTestContext, at: Point<Pixels>, click_count: usize) {
    cx.simulate_event(MouseUpEvent {
        position: at,
        modifiers: Modifiers::none(),
        button: MouseButton::Right,
        click_count,
    });
    cx.run_until_parked();
}

fn right_move(cx: &mut VisualTestContext, to: Point<Pixels>) {
    cx.simulate_mouse_move(to, Some(MouseButton::Right), Modifiers::none());
    cx.run_until_parked();
}

/// Presses the right button at `from`, moves through `by` (offsets from `from`, in steps of a
/// few pixels) and returns where it ended, the button still down.
fn draw(cx: &mut VisualTestContext, from: Point<Pixels>, by: &[(f32, f32)]) -> Point<Pixels> {
    right_down(cx, from);
    let mut at = from;
    for &(dx, dy) in by {
        let target = at + point(px(dx), px(dy));
        let steps = (dx.abs().max(dy.abs()) / 5.).ceil().max(1.);
        for i in 1..=steps as usize {
            let t = i as f32 / steps;
            right_move(cx, at + point(px(dx * t), px(dy * t)));
        }
        at = target;
    }
    at
}

fn menu_open(view: &Entity<Explorer>, cx: &mut VisualTestContext) -> bool {
    view.update(cx, |v, _| v.context_menu.open.is_some())
}

fn dragging(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| cx.has_active_drag() || cx.has_global::<crate::explorer::RightDrag>())
}

fn folder(view: &Entity<Explorer>, cx: &mut VisualTestContext) -> Option<PathBuf> {
    view.update(cx, |e, _| e.current_path().map(Path::to_path_buf))
}

/// ← drawn from an item goes back: no drag starts on the way, and no menu opens on release.
#[gpui::test]
fn a_left_gesture_on_an_item_goes_back(cx: &mut TestAppContext) {
    let (view, cx, on_b) = gesture_folder(cx);
    let end = draw(cx, on_b, &[(-80., 0.)]);
    assert!(!dragging(cx), "no right drag while gestures are on");
    right_up(cx, end, 1);
    wait_until(cx, &view, "back", loaded(r"C:\g"));
    assert!(!menu_open(&view, cx), "a gesture opens no menu");
    assert!(!dragging(cx));
    assert!(view.update(cx, |v, _| v.right_press.is_none()));
}

/// A right click that stays in place still opens the item's menu on release.
#[gpui::test]
fn a_right_click_in_place_still_opens_the_menu(cx: &mut TestAppContext) {
    let (view, cx, on_b) = gesture_folder(cx);
    right_down(cx, on_b);
    right_move(cx, on_b + point(px(1.), px(1.)));
    right_up(cx, on_b + point(px(1.), px(1.)), 1);
    assert!(menu_open(&view, cx));
}

/// A gesture whose release went to another window ends without a command or a menu.
#[gpui::test]
fn a_cancelled_gesture_does_nothing(cx: &mut TestAppContext) {
    let (view, cx, on_b) = gesture_folder(cx);
    draw(cx, on_b, &[(-80., 0.)]);
    right_up(cx, point(px(-100_000.), px(-100_000.)), 0);
    cx.run_until_parked();
    assert_eq!(folder(&view, cx), Some(PathBuf::from(r"C:\g\sub")));
    assert!(!menu_open(&view, cx));
    assert!(!dragging(cx));
    assert!(view.update(cx, |v, _| v.right_press.is_none()));
}

/// Empty space below the rows of `C:\g\sub`.
fn blank(view: &Entity<Explorer>, cx: &mut VisualTestContext) -> Point<Pixels> {
    let (bounds, row) = view.update(cx, |v, _| (v.list_bounds_for_test(), v.row_height()));
    point(bounds.left() + px(160.), bounds.top() + row * 4.)
}

/// A gesture can start on empty space.
#[gpui::test]
fn a_gesture_from_empty_space_goes_back(cx: &mut TestAppContext) {
    let (view, cx, _) = gesture_folder(cx);
    let from = blank(&view, cx);
    let end = draw(cx, from, &[(-80., 0.)]);
    right_up(cx, end, 1);
    wait_until(cx, &view, "back", loaded(r"C:\g"));
    assert!(!menu_open(&view, cx));
}

/// With gestures on, the folder menu opens on release, so the press can still become a gesture.
#[gpui::test]
fn the_folder_menu_opens_on_release(cx: &mut TestAppContext) {
    let (view, cx, _) = gesture_folder(cx);
    let at = blank(&view, cx);
    right_down(cx, at);
    assert!(!menu_open(&view, cx), "not on the press");
    right_up(cx, at, 1);
    assert!(menu_open(&view, cx));
    assert!(
        view.update(cx, |v, _| v.selection.is_empty()),
        "the folder's menu, not an item's"
    );
}

/// Two panes in one tab: the left on `C:\l\x`, the right on `C:\r\y` (after `C:\r`), the left
/// active, gestures on and back and forward set to `scope`. Returns both panes.
fn two_panes(
    cx: &mut TestAppContext,
    scope: crate::settings::NavScope,
) -> (Entity<Explorer>, Entity<Explorer>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\l", vec![dir("x")]);
    fs.insert_dir(r"C:\l\x", vec![file("lx.txt", 1)]);
    fs.insert_dir(r"C:\r", vec![dir("y")]);
    fs.insert_dir(r"C:\r\y", vec![file("ry.txt", 1)]);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\l");
    let left = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &left, "l", loaded(r"C:\l"));
    left.update(cx, |e, cx| {
        e.navigate(PathBuf::from(r"C:\l\x"), NavKind::New, cx);
    });
    wait_until(cx, &left, "l\\x", loaded(r"C:\l\x"));
    left.update(cx, |_, cx| cx.emit(ExplorerEvent::ToggleSplit));
    cx.run_until_parked();
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    wait_until(cx, &right, "the new side's first folder", |v| {
        v.model.as_ref().is_some_and(|m| m.complete)
    });
    for path in [r"C:\r", r"C:\r\y"] {
        right.update(cx, |e, cx| {
            e.navigate(PathBuf::from(path), NavKind::New, cx);
        });
        wait_until(cx, &right, path, loaded(path));
    }
    left.update(cx, |_, cx| cx.emit(ExplorerEvent::Activated));
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| {
                    st.mouse_gestures = true;
                    st.nav_scope = scope;
                },
                cx,
            );
        });
    });
    cx.run_until_parked();
    (left, right, cx)
}

fn on_first_row(view: &Entity<Explorer>, cx: &mut VisualTestContext) -> Point<Pixels> {
    let (bounds, row) = view.update(cx, |v, _| (v.list_bounds_for_test(), v.row_height()));
    point(bounds.left() + px(120.), bounds.top() + row * 0.5)
}

/// In two panes, ← drawn in the side that is not active goes back in that side only.
#[gpui::test]
fn a_gesture_acts_in_the_pane_it_was_drawn_in(cx: &mut TestAppContext) {
    let (left, right, cx) = two_panes(cx, crate::settings::NavScope::WithinTab);
    let from = on_first_row(&right, cx);
    let end = draw(cx, from, &[(-80., 0.)]);
    right_up(cx, end, 1);
    wait_until(cx, &right, "right goes back", loaded(r"C:\r"));
    assert_eq!(folder(&left, cx), Some(PathBuf::from(r"C:\l\x")));
}

/// Back and forward across tabs (the default): ← does what Alt+Left does, stepping back through
/// the window's history wherever it leads.
#[gpui::test]
fn a_back_gesture_follows_the_history_across_tabs_like_alt_left(cx: &mut TestAppContext) {
    let (left, right, cx) = two_panes(cx, crate::settings::NavScope::AcrossTabs);
    left.update(cx, |e, cx| {
        e.navigate(PathBuf::from(r"C:\l"), NavKind::New, cx);
    });
    wait_until(cx, &left, "l", loaded(r"C:\l"));
    let panes = |cx: &mut VisualTestContext| (folder(&left, cx), folder(&right, cx));

    let from = on_first_row(&right, cx);
    let end = draw(cx, from, &[(-80., 0.)]);
    right_up(cx, end, 1);
    wait_until(
        cx,
        &left,
        "the left side was last: it goes back",
        loaded(r"C:\l\x"),
    );
    let by_gesture = panes(cx);

    cx.simulate_keystrokes("alt-right");
    wait_until(cx, &left, "forward again", loaded(r"C:\l"));
    cx.simulate_keystrokes("alt-left");
    wait_until(cx, &left, "Alt+Left", loaded(r"C:\l\x"));
    assert_eq!(panes(cx), by_gesture);
    assert_eq!(folder(&right, cx), Some(PathBuf::from(r"C:\r\y")));
}

/// While drawing, the command the gesture would run is named by the pointer; a drawing that is
/// no gesture names nothing, and the name goes on release.
#[gpui::test]
fn the_command_is_named_while_drawing(cx: &mut TestAppContext) {
    let (_view, cx, on_b) = gesture_folder(cx);
    let hint = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        cx.debug_bounds("gesture-hint").is_some()
    };
    let end = draw(cx, on_b, &[(0., 60.)]);
    assert!(!hint(cx), "↓ is no gesture");
    right_up(cx, end, 1);

    let end = draw(cx, on_b, &[(-80., 0.)]);
    assert!(hint(cx), "← names going back");
    right_up(cx, end, 1);
    assert!(!hint(cx), "the name goes on release");
}

/// Gives anything a stray command started time to show.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..10 {
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn turn_on(cx: &mut VisualTestContext, change: impl FnOnce(&mut crate::settings::Settings)) {
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| s.update(change, cx));
    });
    cx.run_until_parked();
}

/// → goes forward again after ←.
#[gpui::test]
fn a_right_gesture_goes_forward(cx: &mut TestAppContext) {
    let (view, cx, on_b) = gesture_folder(cx);
    let end = draw(cx, on_b, &[(-80., 0.)]);
    right_up(cx, end, 1);
    wait_until(cx, &view, "back", loaded(r"C:\g"));
    let from = blank(&view, cx);
    let end = draw(cx, from, &[(80., 0.)]);
    right_up(cx, end, 1);
    wait_until(cx, &view, "forward", loaded(r"C:\g\sub"));
}

/// →↑ opens the folder above. The tab opened on `sub` itself, so there is nothing to go back to:
/// reaching `C:\g` is the way up, not back.
#[gpui::test]
fn right_then_up_opens_the_folder_above(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\g", vec![dir("sub")]);
    fs.insert_dir(r"C:\g\sub", vec![file("b.txt", 1)]);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\g\sub");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "sub", loaded(r"C:\g\sub"));
    turn_on(cx, |st| st.mouse_gestures = true);
    let from = blank(&view, cx);
    let end = draw(cx, from, &[(60., 0.), (0., -60.)]);
    right_up(cx, end, 1);
    wait_until(cx, &view, "up", loaded(r"C:\g"));
    assert!(!menu_open(&view, cx));
}

/// ↑↓ refreshes the folder.
#[gpui::test]
fn up_then_down_refreshes(cx: &mut TestAppContext) {
    let (view, cx, _) = gesture_folder(cx);
    let from = blank(&view, cx);
    assert_eq!(view.update(cx, |v, _| v.refresh_flash_for_test().0), 0);
    let end = draw(cx, from, &[(0., -60.), (0., 60.)]);
    right_up(cx, end, 1);
    wait_until(cx, &view, "the refresh lands", |v| {
        v.refresh_flash_for_test().0 == 1
    });
    assert_eq!(folder(&view, cx), Some(PathBuf::from(r"C:\g\sub")));
}

/// ↑→ and ↑← move to the next and the previous tab, ↓→ closes the tab.
#[gpui::test]
fn tab_gestures_switch_and_close_tabs(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for path in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(path, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    for path in [r"C:\b", r"C:\c"] {
        ws.update_in(cx, |ws, window, cx| {
            let at = ws.tab_views().count();
            ws.open_tab(PathBuf::from(path), at, true, window, cx);
        });
        let view = ws.update(cx, |ws, _| ws.active_view().clone());
        wait_until(cx, &view, path, loaded(path));
    }
    turn_on(cx, |st| st.mouse_gestures = true);
    cx.simulate_keystrokes("ctrl-2");
    cx.run_until_parked();
    let active = |cx: &mut VisualTestContext| ws.update(cx, |ws, _| ws.active);
    let gesture = |cx: &mut VisualTestContext, by: &[(f32, f32)]| {
        let view = ws.update(cx, |ws, _| ws.active_view().clone());
        let middle = view.update(cx, |v, _| v.list_bounds_for_test()).center();
        let end = draw(cx, middle, by);
        right_up(cx, end, 1);
        settle(cx);
    };
    assert_eq!(active(cx), 1);

    gesture(cx, &[(0., -60.), (60., 0.)]);
    assert_eq!(active(cx), 2, "↑→: the next tab");
    gesture(cx, &[(0., -60.), (-60., 0.)]);
    assert_eq!(active(cx), 1, "↑←: the previous tab");
    gesture(cx, &[(0., 60.), (60., 0.)]);
    assert_eq!(
        ws.update(cx, |ws, _| ws.tab_views().count()),
        2,
        "↓→: the tab closes"
    );
}

/// A gesture turned off in Settings does nothing; the others still work.
#[gpui::test]
fn a_gesture_turned_off_does_nothing(cx: &mut TestAppContext) {
    let (view, cx, on_b) = gesture_folder(cx);
    turn_on(cx, |st| st.toggle_gesture("go_back"));
    let end = draw(cx, on_b, &[(-80., 0.)]);
    right_up(cx, end, 1);
    settle(cx);
    assert_eq!(folder(&view, cx), Some(PathBuf::from(r"C:\g\sub")));
    assert!(
        !menu_open(&view, cx),
        "a gesture turned off opens no menu either"
    );
}

/// Gestures are only for the file list: drawn over the sidebar, Settings or Home they do
/// nothing.
#[gpui::test]
fn no_gesture_outside_the_file_list(cx: &mut TestAppContext) {
    let (view, cx, _) = gesture_folder(cx);
    let list = view.update(cx, |v, _| v.list_bounds_for_test());
    let stays = |cx: &mut VisualTestContext, what: &str| {
        settle(cx);
        assert_eq!(
            folder(&view, cx),
            Some(PathBuf::from(r"C:\g\sub")),
            "{what}: no back"
        );
        assert!(view.update(cx, |v, _| v.right_press.is_none()), "{what}");
    };

    let beside = point(px(8.), list.top() + px(10.));
    assert!(beside.x < list.left(), "the test point is outside the list");
    let end = draw(cx, beside, &[(0., 80.), (40., 0.)]);
    right_up(cx, end, 1);
    stays(cx, "sidebar");
    cx.simulate_keystrokes("escape");

    cx.dispatch_action(crate::workspace::OpenSettings);
    cx.run_until_parked();
    let end = draw(cx, list.center(), &[(-80., 0.)]);
    right_up(cx, end, 1);
    stays(cx, "Settings");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();

    open_home(cx, false);
    let end = draw(cx, list.center(), &[(-80., 0.)]);
    right_up(cx, end, 1);
    stays(cx, "Home");
}

/// With gestures on there is no right drag; Alt with the left button still asks what to do.
#[gpui::test]
fn alt_and_the_left_button_drag_still_asks(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\d", vec![dir("sub"), file("a.txt", 1)]);
    fs.insert_dir(r"C:\d\sub", vec![]);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\d");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\d"));
    turn_on(cx, |st| st.mouse_gestures = true);
    let (bounds, row) = view.update(cx, |v, _| (v.list_bounds_for_test(), v.row_height()));
    let on_a = point(bounds.left() + px(60.), bounds.top() + row * 1.5);
    let on_sub = point(bounds.left() + px(200.), bounds.top() + row * 0.5);
    let alt = Modifiers {
        alt: true,
        ..Modifiers::default()
    };
    cx.simulate_modifiers_change(alt);
    cx.simulate_mouse_down(on_a, MouseButton::Left, alt);
    cx.simulate_mouse_move(on_a + point(px(30.), px(4.)), Some(MouseButton::Left), alt);
    cx.run_until_parked();
    cx.simulate_mouse_move(on_sub, Some(MouseButton::Left), alt);
    cx.simulate_mouse_up(on_sub, MouseButton::Left, alt);
    cx.run_until_parked();
    let pending = view.update(cx, |v, _| {
        v.pending_drop
            .as_ref()
            .map(|p| (p.sources.clone(), p.dest.clone()))
    });
    assert_eq!(
        pending,
        Some((
            vec![PathBuf::from(r"C:\d\a.txt")],
            Some(PathBuf::from(r"C:\d\sub"))
        ))
    );
    assert_eq!(menu_labels(&view, cx).map(|l| l.len()), Some(5), "it asks");
}

/// Single-click mode selects the item the pointer rests on, but not while a gesture is drawn
/// over it.
#[gpui::test]
fn resting_while_drawing_selects_nothing(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\s", vec![file("a.txt", 1), file("b.txt", 1)]);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\s");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\s"));
    turn_on(cx, |st| {
        st.mouse_gestures = true;
        st.single_click = true;
    });
    cx.update(|_, cx| {
        crate::prefs::apply(
            &crate::settings::SettingsStore::global(cx)
                .read(cx)
                .settings
                .clone(),
            cx,
        );
    });
    let (bounds, row) = view.update(cx, |v, _| (v.list_bounds_for_test(), v.row_height()));
    let on_b = point(bounds.left() + px(60.), bounds.top() + row * 1.5);
    let on_a = point(bounds.left() + px(60.), bounds.top() + row * 0.5);
    right_down(cx, on_b);
    right_move(cx, on_b - point(px(0.), px(8.)));
    right_move(cx, on_a);
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert_eq!(view.update(cx, |v, _| selected_names(v)), ["b.txt"]);
    right_up(cx, point(px(-100_000.), px(-100_000.)), 0);

    cx.simulate_mouse_move(on_a + point(px(2.), px(0.)), None, Modifiers::none());
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert_eq!(
        view.update(cx, |v, _| selected_names(v)),
        ["a.txt"],
        "resting with no button down does select"
    );
    cx.update(|_, cx| {
        crate::prefs::apply(&crate::settings::Settings::default(), cx);
    });
}

/// A drawing that is no gesture (↓ alone) does nothing: no command, no menu, no drag.
#[gpui::test]
fn a_drawing_that_is_no_gesture_does_nothing(cx: &mut TestAppContext) {
    let (view, cx, on_b) = gesture_folder(cx);
    let end = draw(cx, on_b, &[(0., 60.)]);
    right_up(cx, end, 1);
    cx.run_until_parked();
    assert_eq!(folder(&view, cx), Some(PathBuf::from(r"C:\g\sub")));
    assert!(!menu_open(&view, cx));
    assert!(!dragging(cx));
}
