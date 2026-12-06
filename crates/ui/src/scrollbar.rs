//! List scrollbar: a thin line that widens and shows its track when the cursor approaches (or while
//! dragging), then shrinks back, like Files and Windows 11. Drag the thumb or click the track to
//! page. Discrete mouse-wheel scrolls and track-click paging glide smoothly to their target (like
//! Windows 11 Settings), respecting Windows' "Animation effects" setting while leaving precision
//! touchpad, touch and thumb dragging 1:1.
//!
//! GPUI's `uniform_list` has no scrollbar, so a `canvas` is overlaid on the right (and along the
//! bottom for Details columns wider than the pane). It reads the
//! scroll position at paint time (so wheel scrolling moves it without rebuilding the view) and
//! registers mouse events during paint, the usual approach for custom GPUI elements. Not drawn when
//! content fits one page.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use gpui::{
    Along as _, App, Axis, Bounds, DispatchPhase, Div, EntityId, Hsla, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, ScrollEvent, ScrollHandle, Stateful, Styled, Window, canvas, div, point, px,
};

use crate::theme;

/// Hover-sensitive width (the thumb is drawn at its right edge)
fn track_w() -> gpui::Pixels {
    crate::theme::scaled_px(12.)
}
/// Thumb width: thin at rest, subtly emphasized while scrolling, widened on hover/drag.
const THUMB_THIN: f32 = 2.;
const THUMB_ACTIVE: f32 = 3.;
const THUMB_WIDE: f32 = 6.;
/// Shortest thumb, along the track.
fn thumb_min_h() -> gpui::Pixels {
    crate::theme::scaled_px(24.)
}
/// Exponential decay rate (1/s) for smooth wheel and track-page scrolling:
/// crisp first-frame response (~26% in 16 ms at 60 Hz), settling smoothly in ~250 ms.
const SCROLL_DECAY: f32 = 18.;
/// Exponential decay rate (1/s) for thumb width and rail hover transitions.
const GROW_DECAY: f32 = 24.;
/// Exponential decay rate (1/s) for active-scroll thumb emphasis fading back to rest.
const ACTIVITY_DECAY: f32 = 10.;
/// Remaining distance (logical px) below which smooth scrolling snaps to its exact target.
const SCROLL_EPSILON: f32 = 0.5;
/// Threshold below which normalized visual transitions (0..1) snap to their target.
const VISUAL_EPSILON: f32 = 0.004;
/// Tolerance (logical px) when checking whether the scroll offset was changed externally.
const EXTERNAL_CHANGE_TOLERANCE: f32 = 0.05;

/// Windows shows scrollbars all the time ("Always show scrollbars", and always on Windows 10):
/// the resting thumb is then drawn as wide as the hovered one.
static ALWAYS_SHOWN: AtomicBool = AtomicBool::new(false);

/// Records the Windows scrollbar setting (see [`always_shown`]), which the app reads at startup and
/// whenever a window is activated, like the animation setting.
pub fn set_system_setting(always_shown: bool) {
    ALWAYS_SHOWN.store(always_shown, Ordering::Relaxed);
}

/// Whether the setting makes scrollbars permanent: Windows 10 (build under 22000) has no dynamic
/// scrollbars; Windows 11 hides them unless `DynamicScrollbars` (HKCU\Control
/// Panel\Accessibility) is 0. An unreadable value means the default, dynamic.
pub const fn always_shown(build: Option<u32>, dynamic_scrollbars: Option<u32>) -> bool {
    matches!(build, Some(b) if b < 22000) || matches!(dynamic_scrollbars, Some(0))
}

/// How wide the thumb rests at the next step: 1 is fully widened, 0 the thin line.
const fn target_grow(active: bool, always_shown: bool) -> f32 {
    if active || always_shown { 1. } else { 0. }
}

/// One frame-rate-independent exponential-decay step from `current` toward `target` over `dt`
/// seconds. Returns `(next, still_moving)` without ever overshooting `target`.
fn smooth_step(current: f32, target: f32, dt: f32, decay: f32, epsilon: f32) -> (f32, bool) {
    let remaining = target - current;
    if remaining.abs() <= epsilon {
        return (target, false);
    }
    if dt <= 0. {
        return (current, true);
    }
    let factor = 1. - (-decay * dt).exp();
    let next = current + remaining * factor;
    if (target - next).abs() <= epsilon {
        (target, false)
    } else {
        (next, true)
    }
}

/// Next target when a scroll delta of `delta` arrives at visual position `current` while a smooth
/// glide may already be targeting `existing`.
///
/// Same-direction inputs accumulate on top of `existing` so rapid wheel spins build smoothly;
/// opposite-direction inputs immediately reverse from `current` instead of fighting leftover
/// momentum.
fn next_smooth_target(current: f32, existing: Option<f32>, delta: f32, max: f32) -> f32 {
    let base = match existing {
        Some(target) if (target - current) * delta >= 0. => target.clamp(-max, 0.),
        _ => current,
    };
    (base + delta).clamp(-max, 0.)
}

/// Active smooth-scroll glide along one axis.
#[derive(Clone, Copy, Debug)]
struct SmoothScroll {
    /// Offset last written to the `ScrollHandle` along this axis (logical px).
    current: f32,
    /// Target offset along this axis (logical px, clamped to `[-max, 0]`).
    target: f32,
    /// Timestamp of the last step.
    last_tick: Instant,
    /// Whether an `on_next_frame` callback is already queued.
    scheduled: bool,
}

/// Scrollbar state across frames, kept in the view that owns the list.
#[derive(Default)]
pub struct ScrollbarState {
    /// While dragging: cursor offset from the thumb top at press
    drag: Cell<Option<Pixels>>,
    /// Current width transition: 0 thin, 1 fully widened
    grow: Cell<f32>,
    /// Scroll-activity emphasis: 1 while scrolling, smoothly fades to 0 at rest
    activity: Cell<f32>,
    /// Last painted scroll offset along this axis, to detect scrolling from any input source
    last_offset: Cell<Option<f32>>,
    /// Last paint time (to advance visual transitions)
    painted: Cell<Option<Instant>>,
    /// Active smooth-scroll glide for mouse wheel and track-click paging
    smooth: Cell<Option<SmoothScroll>>,
    /// Offset recorded in `Capture` for a discrete wheel event, consumed by its deferred callback
    pending_before: Cell<Option<f32>>,
}

impl ScrollbarState {
    /// Stop any active smooth scroll (e.g., on thumb drag or when content fits one page).
    fn cancel_smooth(&self) {
        self.smooth.set(None);
        self.pending_before.set(None);
    }

    /// Whether a smooth scroll glide is currently running.
    fn is_scrolling(&self) -> bool {
        self.smooth.get().is_some()
    }

    /// Advance hover-width (`grow`) and scroll-activity (`activity`) transitions.
    /// Returns `(grow, activity, keep_painting)`.
    fn step(&self, wide: bool, scrolling: bool) -> (f32, f32, bool) {
        let grow_target = target_grow(wide, ALWAYS_SHOWN.load(Ordering::Relaxed));
        if !crate::motion::enabled() {
            self.grow.set(grow_target);
            self.activity.set(0.);
            self.painted.set(None);
            return (grow_target, 0., false);
        }
        let now = Instant::now();
        let elapsed = self
            .painted
            .replace(Some(now))
            .map_or(0., |last| now.duration_since(last).as_secs_f32());
        let (next_grow, grow_moving) = smooth_step(
            self.grow.get(),
            grow_target,
            elapsed,
            GROW_DECAY,
            VISUAL_EPSILON,
        );
        self.grow.set(next_grow);

        // When the thumb is already fully widened (hovered / dragging / always shown), `activity`
        // has no separate visual effect, so avoid scheduling invisible fade-out frames.
        let (next_activity, activity_moving) = if scrolling {
            (1., next_grow < 1. - VISUAL_EPSILON)
        } else if next_grow >= 1. - VISUAL_EPSILON && grow_target >= 1. {
            (0., false)
        } else {
            smooth_step(
                self.activity.get(),
                0.,
                elapsed,
                ACTIVITY_DECAY,
                VISUAL_EPSILON,
            )
        };
        self.activity.set(next_activity);

        let moving = grow_moving || activity_moving;
        if !moving {
            // Settled: don't count the idle gap next time it moves.
            self.painted.set(None);
        }
        (next_grow, next_activity, moving)
    }

    /// Called at the end of a discrete wheel event's dispatch (after GPUI's scroll listener ran):
    /// converts the instant jump GPUI applied into a smooth glide from `before` to the target.
    fn finish_wheel_intercept(
        self: &Rc<Self>,
        handle: &ScrollHandle,
        axis: Axis,
        view: EntityId,
        window: &mut Window,
    ) {
        let Some(before) = self.pending_before.take() else {
            return;
        };
        if !crate::motion::enabled() || self.drag.get().is_some() {
            self.smooth.set(None);
            return;
        }
        let max = f32::from(handle.max_offset().along(axis));
        if max <= 0. {
            self.smooth.set(None);
            return;
        }
        let offset = handle.offset();
        let after = f32::from(offset.along(axis));
        let delta = after - before;
        if delta.abs() <= f32::EPSILON {
            // This scroll container didn't handle the event (pointer elsewhere, nested inner scroll
            // consumed it, or Ctrl+wheel zoom stopped propagation).
            return;
        }
        let clamped_before = before.clamp(-max, 0.);
        let existing = self
            .smooth
            .get()
            .filter(|s| (before - s.current).abs() <= EXTERNAL_CHANGE_TOLERANCE)
            .map(|s| s.target);
        let target = next_smooth_target(clamped_before, existing, delta, max);
        if (target - clamped_before).abs() <= SCROLL_EPSILON {
            handle.set_offset(offset.apply_along(axis, |_| px(target)));
            self.smooth.set(None);
            return;
        }
        // Restore the pre-event visual position so the upcoming draw doesn't jump to `after`;
        // `tick_smooth` runs in `on_next_frame` right before `window.draw`.
        handle.set_offset(offset.apply_along(axis, |_| px(clamped_before)));
        self.start_or_retarget(handle, axis, clamped_before, target, view, window);
    }

    /// Smoothly scroll by `delta` logical pixels along `axis` (used for track-click paging).
    fn scroll_by(
        self: &Rc<Self>,
        handle: &ScrollHandle,
        axis: Axis,
        delta: f32,
        max: f32,
        view: EntityId,
        window: &mut Window,
    ) {
        let current = f32::from(handle.offset().along(axis)).clamp(-max, 0.);
        let existing = self
            .smooth
            .get()
            .filter(|s| (current - s.current).abs() <= EXTERNAL_CHANGE_TOLERANCE)
            .map(|s| s.target);
        let target = next_smooth_target(current, existing, delta, max);
        if (target - current).abs() <= SCROLL_EPSILON {
            let offset = handle.offset();
            handle.set_offset(offset.apply_along(axis, |_| px(target)));
            self.smooth.set(None);
            return;
        }
        self.start_or_retarget(handle, axis, current, target, view, window);
    }

    fn start_or_retarget(
        self: &Rc<Self>,
        handle: &ScrollHandle,
        axis: Axis,
        current: f32,
        target: f32,
        view: EntityId,
        window: &mut Window,
    ) {
        let now = Instant::now();
        let (last_tick, already_scheduled) = match self.smooth.get() {
            Some(s) if s.scheduled => (s.last_tick, true),
            _ => (now, false),
        };
        self.smooth.set(Some(SmoothScroll {
            current,
            target,
            last_tick,
            scheduled: true,
        }));
        self.activity.set(1.);
        if !already_scheduled {
            self.schedule_tick(handle.clone(), axis, view, window);
        }
    }

    fn schedule_tick(
        self: &Rc<Self>,
        handle: ScrollHandle,
        axis: Axis,
        view: EntityId,
        window: &mut Window,
    ) {
        let state = Rc::clone(self);
        window.on_next_frame(move |window, cx| {
            state.tick_smooth(&handle, axis, view, window, cx);
        });
    }

    fn tick_smooth(
        self: &Rc<Self>,
        handle: &ScrollHandle,
        axis: Axis,
        view: EntityId,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(mut s) = self.smooth.get() else {
            return;
        };
        s.scheduled = false;
        if !crate::motion::enabled() || self.drag.get().is_some() {
            self.smooth.set(None);
            return;
        }
        let max = f32::from(handle.max_offset().along(axis));
        if max <= 0. {
            self.smooth.set(None);
            return;
        }
        let offset = handle.offset();
        let actual = f32::from(offset.along(axis));
        // Yield immediately if something else moved the scroll handle (folder switch, keyboard
        // navigation, touchpad/touch gesture, or resize clamping).
        if (actual - s.current).abs() > EXTERNAL_CHANGE_TOLERANCE {
            self.smooth.set(None);
            return;
        }
        let target = s.target.clamp(-max, 0.);
        let now = Instant::now();
        let dt = now.saturating_duration_since(s.last_tick).as_secs_f32();
        let (next, moving) = smooth_step(s.current, target, dt, SCROLL_DECAY, SCROLL_EPSILON);
        handle.set_offset(offset.apply_along(axis, |_| px(next)));
        cx.notify(view);
        if moving {
            self.smooth.set(Some(SmoothScroll {
                current: next,
                target,
                last_tick: now,
                scheduled: true,
            }));
            self.activity.set(1.);
            self.schedule_tick(handle.clone(), axis, view, window);
        } else {
            self.smooth.set(None);
        }
    }
}

/// A scrollbar's state, shared between its owner and the element that draws it.
pub type ScrollbarDrag = Rc<ScrollbarState>;

/// Thumb start and length along `axis` in the track, and the scroll range; `None` when no
/// scrolling is needed.
fn thumb(
    track: Bounds<Pixels>,
    handle: &ScrollHandle,
    axis: Axis,
) -> Option<(Pixels, Pixels, Pixels)> {
    let max = handle.max_offset().along(axis);
    let viewport = handle.bounds().size.along(axis);
    if max <= px(0.) || viewport <= px(0.) {
        return None;
    }
    let room = track.size.along(axis);
    let length = (room * (viewport / (viewport + max)))
        .max(thumb_min_h())
        .min(room);
    let progress = (-handle.offset().along(axis) / max).clamp(0., 1.);
    let start = track.origin.along(axis) + (room - length) * progress;
    Some((start, length, max))
}

/// Scroll offset that puts the thumb's start at `start` (window coordinates).
fn scroll_to(
    track: Bounds<Pixels>,
    handle: &ScrollHandle,
    axis: Axis,
    (length, max): (Pixels, Pixels),
    start: Pixels,
) {
    let room = track.size.along(axis) - length;
    let progress = if room > px(0.) {
        ((start - track.origin.along(axis)) / room).clamp(0., 1.)
    } else {
        0.
    };
    let offset = handle.offset();
    handle.set_offset(offset.apply_along(axis, |_| -(max * progress)));
}

/// Scrollbar overlaid on the right of a list. Place it in a `relative()` container after the list;
/// its edge can be moved (`right`) to sit in a gutter beside the rows.
pub fn scrollbar(handle: ScrollHandle, drag: ScrollbarDrag) -> gpui::Canvas<Bounds<Pixels>> {
    bar(handle, drag, Axis::Vertical)
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .w(track_w())
}

/// Sideways scrollbar along the bottom of a list whose rows are wider than it (Details columns),
/// stopping short of the vertical scrollbar's corner. Place it in a `relative()` container after
/// the list.
pub fn hscrollbar(handle: ScrollHandle, drag: ScrollbarDrag) -> impl IntoElement {
    bar(handle, drag, Axis::Horizontal)
        .absolute()
        .left_0()
        .right(track_w())
        .bottom_0()
        .h(track_w())
}

/// A scroll area inside a scrolling page (the report text in Settings), with its scrollbar.
///
/// GPUI hands a wheel event to every scroll area under the pointer, so the page would move along
/// with the inner area. Here the wheel stops at the inner area while it still moves, and reaches the
/// page only once the inner area is at its end, like a browser. `inner` must track `handle`.
pub fn nested(inner: Stateful<Div>, handle: &ScrollHandle, drag: ScrollbarDrag) -> Div {
    // The inner offset before this event, recorded in the capture phase, which runs before any
    // scroll area applies the event.
    let before = Rc::new(Cell::new(px(0.)));
    let clamped = |h: &ScrollHandle| h.offset().y.clamp(-h.max_offset().y, px(0.));
    let (h, b) = (handle.clone(), Rc::clone(&before));
    let record = canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            let (h, b) = (h.clone(), Rc::clone(&b));
            window.on_mouse_event(move |_: &ScrollEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    b.set(clamped(&h));
                }
            });
        },
    )
    // No hitbox, so it doesn't take the pointer from the text.
    .absolute()
    .size_full();
    let h = handle.clone();
    // Runs after the area has applied the event: a div adds this listener before its own scroll
    // handler, and GPUI runs bubble listeners last-added first.
    let inner = inner.on_scroll(move |e: &ScrollEvent, _, cx| {
        // Sideways swipes stay with the window (back and forward).
        if e.delta.pixel_delta(px(1.)).y != px(0.) && clamped(&h) != before.get() {
            cx.stop_propagation();
        }
    });
    div()
        .relative()
        .child(inner)
        .child(record)
        .child(scrollbar(handle.clone(), drag))
}

/// The thumb as drawn `width` thick, its hit area across the track, and the rail behind it, for a
/// thumb at `start` and `length` long along `axis`.
fn parts(
    axis: Axis,
    track: Bounds<Pixels>,
    (start, length): (Pixels, Pixels),
    width: Pixels,
) -> (Bounds<Pixels>, Bounds<Pixels>, Bounds<Pixels>) {
    match axis {
        Axis::Vertical => {
            let right = track.origin.x + track.size.width - px(2.);
            (
                Bounds::new(point(right - width, start), gpui::size(width, length)),
                Bounds::new(
                    point(track.origin.x, start),
                    gpui::size(track.size.width, length),
                ),
                Bounds::new(
                    point(right - px(THUMB_WIDE) - px(2.), track.origin.y),
                    gpui::size(
                        px(THUMB_WIDE) + crate::theme::scaled_px(4.),
                        track.size.height,
                    ),
                ),
            )
        }
        Axis::Horizontal => {
            let bottom = track.origin.y + track.size.height - px(2.);
            (
                Bounds::new(point(start, bottom - width), gpui::size(length, width)),
                Bounds::new(
                    point(start, track.origin.y),
                    gpui::size(length, track.size.height),
                ),
                Bounds::new(
                    point(track.origin.x, bottom - px(THUMB_WIDE) - px(2.)),
                    gpui::size(
                        track.size.width,
                        px(THUMB_WIDE) + crate::theme::scaled_px(4.),
                    ),
                ),
            )
        }
    }
}

/// Intercept discrete mouse-wheel scrolling and convert GPUI's instant jump into a smooth glide;
/// precision touchpad and touch gestures stay 1:1.
fn register_wheel_intercept(
    handle: &ScrollHandle,
    drag: &ScrollbarDrag,
    axis: Axis,
    view: EntityId,
    window: &mut Window,
) {
    let (h, d) = (handle.clone(), Rc::clone(drag));
    window.on_mouse_event(move |e: &ScrollEvent, phase, window, cx| {
        if phase != DispatchPhase::Capture
            || !crate::motion::enabled()
            || e.delta.precise()
            || d.drag.get().is_some()
            || d.pending_before.get().is_some()
        {
            return;
        }
        let before = f32::from(h.offset().along(axis));
        d.pending_before.set(Some(before));
        let (h, d) = (h.clone(), Rc::clone(&d));
        window.defer(cx, move |window, _| {
            d.finish_wheel_intercept(&h, axis, view, window);
        });
    });
}

/// Paint the track rail (when widened) and thumb, returning the thumb's hit bounds.
fn paint_bar(
    axis: Axis,
    track: Bounds<Pixels>,
    span: (Pixels, Pixels),
    (grow, activity, dragging): (f32, f32, bool),
    window: &mut Window,
) -> Bounds<Pixels> {
    // Thumb hugs the outer edge (right, or bottom when sideways), subtly thickens while scrolling
    // and widens on hover/drag; the hit area is always the full track.
    let thin = THUMB_THIN + (THUMB_ACTIVE - THUMB_THIN) * activity;
    let width = px(thin + (THUMB_WIDE - thin) * grow);
    let (thumb_bounds, hit_bounds, rail) = parts(axis, track, span, width);
    if grow > 0. {
        let rail_color: Hsla = theme::blend(theme::clear(), theme::wash(), grow).into();
        let thickness = rail.size.along(axis.invert());
        window.paint_quad(gpui::fill(rail, rail_color).corner_radii(thickness / 2.));
    }
    let emphasis = grow.max(activity);
    let color: Hsla = if dragging {
        theme::text_muted().into()
    } else {
        theme::blend(theme::line_strong(), theme::text_subtle(), emphasis).into()
    };
    window.paint_quad(gpui::fill(thumb_bounds, color).corner_radii(width / 2.));
    hit_bounds
}

fn bar(handle: ScrollHandle, drag: ScrollbarDrag, axis: Axis) -> gpui::Canvas<Bounds<Pixels>> {
    canvas(
        |bounds, _, _| bounds,
        move |_, track: Bounds<Pixels>, window, _| {
            let Some((start, length, max)) = thumb(track, &handle, axis) else {
                drag.drag.set(None);
                drag.cancel_smooth();
                drag.last_offset.set(None);
                return;
            };
            let view = window.current_view();
            let mouse = window.mouse_position();
            let dragging = drag.drag.get().is_some();
            let active = dragging || track.contains(&mouse);
            let current_offset = f32::from(handle.offset().along(axis));
            let offset_changed = drag
                .last_offset
                .replace(Some(current_offset))
                .is_some_and(|prev| (prev - current_offset).abs() > EXTERNAL_CHANGE_TOLERANCE);
            let scrolling = drag.is_scrolling() || offset_changed;
            let (grow, activity, moving) = drag.step(active, scrolling);
            if moving {
                window.request_animation_frame();
            }
            let hit_bounds = paint_bar(
                axis,
                track,
                (start, length),
                (grow, activity, dragging),
                window,
            );
            register_wheel_intercept(&handle, &drag, axis, view, window);

            // Press on the thumb starts a drag; on the track pages toward the cursor.
            let (h, d) = (handle.clone(), Rc::clone(&drag));
            window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || e.button != MouseButton::Left
                    || !track.contains(&e.position)
                {
                    return;
                }
                cx.stop_propagation();
                let at = e.position.along(axis);
                if hit_bounds.contains(&e.position) {
                    d.cancel_smooth();
                    d.drag.set(Some(at - start));
                    window.refresh();
                } else {
                    let page = h.bounds().size.along(axis);
                    let dir = if at < start { 1. } else { -1. };
                    if crate::motion::enabled() {
                        d.scroll_by(
                            &h,
                            axis,
                            f32::from(page * dir),
                            f32::from(max),
                            view,
                            window,
                        );
                    } else {
                        let offset = h.offset();
                        let to = (offset.along(axis) + page * dir).clamp(-max, px(0.));
                        h.set_offset(offset.apply_along(axis, |_| to));
                        window.refresh();
                    }
                }
            });
            let (h, d) = (handle.clone(), Rc::clone(&drag));
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                match d.drag.get() {
                    Some(grab) if e.pressed_button == Some(MouseButton::Left) => {
                        d.cancel_smooth();
                        scroll_to(
                            track,
                            &h,
                            axis,
                            (length, max),
                            e.position.along(axis) - grab,
                        );
                        cx.stop_propagation();
                        window.refresh();
                    }
                    Some(_) => d.drag.set(None),
                    // Darken the thumb while hovering the track.
                    None if track.contains(&e.position) != active => window.refresh(),
                    None => {}
                }
            });
            let d = drag;
            window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && d.drag.take().is_some() {
                    cx.stop_propagation();
                    window.refresh();
                }
            });
        },
    )
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;
    use std::time::Duration;

    use gpui::{
        Context, InteractiveElement as _, Modifiers, MouseButton, ParentElement as _, Render,
        ScrollDelta, ScrollEvent, ScrollHandle, StatefulInteractiveElement as _, Styled as _,
        TestAppContext, VisualTestContext, Window, div, point, px,
    };

    use super::{
        SCROLL_DECAY, SCROLL_EPSILON, ScrollbarDrag, always_shown, next_smooth_target, scrollbar,
        smooth_step, target_grow,
    };

    /// Restores `motion::force_for_test(false)` on drop so a failing test never leaks state.
    struct ForceMotion;
    impl ForceMotion {
        fn on() -> Self {
            crate::motion::force_for_test(true);
            Self
        }
    }
    impl Drop for ForceMotion {
        fn drop(&mut self) {
            crate::motion::force_for_test(false);
        }
    }

    struct ScrollTestView {
        scroll: ScrollHandle,
        drag: ScrollbarDrag,
    }

    impl Render for ScrollTestView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
            div()
                .relative()
                .size(px(300.))
                .child(
                    div()
                        .id("test-scroll-body")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .child(div().w_full().h(px(2400.))),
                )
                .child(scrollbar(self.scroll.clone(), Rc::clone(&self.drag)))
        }
    }

    fn open_scroll_view(
        cx: &mut TestAppContext,
    ) -> (ScrollHandle, ScrollbarDrag, &mut VisualTestContext) {
        let scroll = ScrollHandle::new();
        let drag = ScrollbarDrag::default();
        let (s, d) = (scroll.clone(), Rc::clone(&drag));
        let (_, cx) = cx.add_window_view(move |_, _| ScrollTestView { scroll: s, drag: d });
        cx.run_until_parked();
        (scroll, drag, cx)
    }

    /// Windows 10 has no dynamic scrollbars; Windows 11 follows "Always show scrollbars"
    /// (`DynamicScrollbars` = 0), and a missing value keeps the dynamic default.
    #[test]
    fn the_windows_setting_decides_whether_scrollbars_rest_wide() {
        assert!(always_shown(Some(19045), None), "Windows 10");
        assert!(
            always_shown(Some(19045), Some(1)),
            "Windows 10, value ignored"
        );
        assert!(
            always_shown(Some(26100), Some(0)),
            "Windows 11, always show"
        );
        assert!(!always_shown(Some(26100), Some(1)), "Windows 11, dynamic");
        assert!(!always_shown(Some(26100), None), "Windows 11, no value");
        assert!(!always_shown(None, None), "unknown version, dynamic");
    }

    /// The thumb grows to full width on hover, and rests there when scrollbars are always shown.
    #[test]
    fn the_resting_thumb_is_wide_only_when_scrollbars_are_always_shown() {
        assert!((target_grow(false, false) - 0.).abs() < f32::EPSILON);
        assert!((target_grow(true, false) - 1.).abs() < f32::EPSILON);
        assert!((target_grow(false, true) - 1.).abs() < f32::EPSILON);
        assert!((target_grow(true, true) - 1.).abs() < f32::EPSILON);
    }

    /// Exponential decay produces the same trajectory at 60 Hz, 120 Hz and 240 Hz, never
    /// overshoots, and snaps cleanly once within `SCROLL_EPSILON`.
    #[test]
    fn smooth_step_is_frame_rate_independent_and_monotonic() {
        let (one_60, moving_60) = smooth_step(0., -100., 1. / 60., SCROLL_DECAY, SCROLL_EPSILON);
        assert!(moving_60);
        assert!(one_60 < 0. && one_60 > -100., "partway: {one_60}");

        // Two 120 Hz steps equal one 60 Hz step.
        let (half, _) = smooth_step(0., -100., 1. / 120., SCROLL_DECAY, SCROLL_EPSILON);
        let (two_120, _) = smooth_step(half, -100., 1. / 120., SCROLL_DECAY, SCROLL_EPSILON);
        assert!(
            (one_60 - two_120).abs() < 1e-4,
            "60 Hz ({one_60}) vs 120 Hz ({two_120})"
        );

        // Zero elapsed time does not snap prematurely.
        let (zero_dt, still_moving) = smooth_step(0., -100., 0., SCROLL_DECAY, SCROLL_EPSILON);
        assert!(still_moving);
        assert!((zero_dt - 0.).abs() < f32::EPSILON);

        // Large elapsed time finishes cleanly without overshooting.
        let (done, moving_done) = smooth_step(0., -100., 1.0, SCROLL_DECAY, SCROLL_EPSILON);
        assert!(!moving_done);
        assert!((done - -100.).abs() < f32::EPSILON);
    }

    /// Same-direction inputs accumulate on top of the active target; reversing direction responds
    /// immediately from the current visual position instead of fighting stale momentum.
    #[test]
    fn retargeting_accumulates_same_direction_and_reverses_immediately() {
        assert!((next_smooth_target(-20., Some(-60.), -60., 500.) - -120.).abs() < f32::EPSILON);
        assert!((next_smooth_target(-450., Some(-480.), -60., 500.) - -500.).abs() < f32::EPSILON);
        assert!((next_smooth_target(-20., Some(-10.), 60., 500.) - 0.).abs() < f32::EPSILON);
        // Reversing upward while gliding down toward -180 starts from visual -40, not -180.
        assert!((next_smooth_target(-40., Some(-180.), 60., 500.) - 0.).abs() < f32::EPSILON);
        assert!((next_smooth_target(-100., Some(-240.), 60., 500.) - -40.).abs() < f32::EPSILON);
    }

    /// Discrete mouse-wheel scrolls glide smoothly to their target when animations are enabled,
    /// then settle cleanly without scheduling further smooth-scroll frames.
    #[gpui::test]
    fn wheel_scroll_glides_smoothly_when_motion_is_enabled(cx: &mut TestAppContext) {
        let _motion = ForceMotion::on();
        let (scroll, drag, cx) = open_scroll_view(cx);
        let line_h = cx.update(|window, _| f32::from(window.line_height()));
        let expected_target = -3. * line_h;

        cx.simulate_event(ScrollEvent {
            position: point(px(100.), px(100.)),
            delta: ScrollDelta::Lines(point(0., -3.)),
            ..ScrollEvent::default()
        });
        // Intercepted before draw: visual offset hasn't jumped yet, glide is active.
        assert!(
            f32::from(scroll.offset().y).abs() < 0.01,
            "should not jump immediately: {:?}",
            scroll.offset().y
        );
        assert!(drag.is_scrolling(), "smooth scroll should be active");

        // Advance one frame: strictly between start (0) and target.
        std::thread::sleep(Duration::from_millis(20));
        let ran = cx.update(Window::simulate_next_frame);
        cx.run_until_parked();
        assert!(ran > 0, "smooth scroll should run on next frame");
        let mid = f32::from(scroll.offset().y);
        assert!(
            mid < -1. && mid > expected_target + 1.,
            "expected intermediate offset between 0 and {expected_target}, got {mid}"
        );

        // Step until settled.
        for _ in 0..30 {
            if !drag.is_scrolling() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
            cx.update(Window::simulate_next_frame);
            cx.run_until_parked();
        }
        assert!(!drag.is_scrolling(), "smooth scroll should settle");
        assert!(
            (f32::from(scroll.offset().y) - expected_target).abs() <= 0.5,
            "expected final offset {expected_target}, got {:?}",
            scroll.offset().y
        );
    }

    /// With reduced motion (and default tests), wheel scrolling stays instant.
    #[gpui::test]
    fn wheel_scroll_is_instant_when_motion_is_disabled(cx: &mut TestAppContext) {
        let (scroll, drag, cx) = open_scroll_view(cx);
        let line_h = cx.update(|window, _| f32::from(window.line_height()));
        cx.simulate_event(ScrollEvent {
            position: point(px(100.), px(100.)),
            delta: ScrollDelta::Lines(point(0., -3.)),
            ..ScrollEvent::default()
        });
        assert!(!drag.is_scrolling());
        assert!((f32::from(scroll.offset().y) - (-3. * line_h)).abs() < 0.01);
    }

    /// Precision touchpad / touch pixel deltas stay 1:1 and are not double-smoothed.
    #[gpui::test]
    fn precise_touchpad_scroll_stays_immediate(cx: &mut TestAppContext) {
        let _motion = ForceMotion::on();
        let (scroll, drag, cx) = open_scroll_view(cx);
        cx.simulate_event(ScrollEvent {
            position: point(px(100.), px(100.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(-75.))),
            ..ScrollEvent::default()
        });
        assert!(!drag.is_scrolling());
        assert!((f32::from(scroll.offset().y) - -75.).abs() < 0.01);
    }

    /// An external `set_offset` (folder navigation, keyboard scroll) cancels an active glide
    /// immediately rather than letting the glide pull the view back.
    #[gpui::test]
    fn external_offset_change_cancels_smooth_scroll(cx: &mut TestAppContext) {
        let _motion = ForceMotion::on();
        let (scroll, drag, cx) = open_scroll_view(cx);
        cx.simulate_event(ScrollEvent {
            position: point(px(100.), px(100.)),
            delta: ScrollDelta::Lines(point(0., -6.)),
            ..ScrollEvent::default()
        });
        std::thread::sleep(Duration::from_millis(20));
        cx.update(Window::simulate_next_frame);
        cx.run_until_parked();
        assert!(drag.is_scrolling());

        // External reset (like navigating to a new folder).
        scroll.set_offset(point(px(0.), px(0.)));
        std::thread::sleep(Duration::from_millis(20));
        cx.update(Window::simulate_next_frame);
        cx.run_until_parked();
        assert!(!drag.is_scrolling(), "external change should cancel glide");
        assert!(
            f32::from(scroll.offset().y).abs() < 0.01,
            "offset should remain at 0, got {:?}",
            scroll.offset().y
        );
    }

    /// Clicking the scrollbar track smoothly pages toward the cursor, and dragging the thumb
    /// cancels any glide and moves 1:1 immediately.
    #[gpui::test]
    fn track_click_glides_and_thumb_drag_cancels_glide(cx: &mut TestAppContext) {
        let _motion = ForceMotion::on();
        let (scroll, drag, cx) = open_scroll_view(cx);
        // Click near the bottom of the vertical track (x=295, y=250) to page down smoothly.
        cx.simulate_mouse_down(
            point(px(295.), px(250.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        cx.simulate_mouse_up(
            point(px(295.), px(250.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        assert!(
            drag.is_scrolling(),
            "track click should start smooth page glide"
        );
        assert!(
            f32::from(scroll.offset().y).abs() < 0.01,
            "track click should glide instead of jumping immediately"
        );

        std::thread::sleep(Duration::from_millis(20));
        cx.update(Window::simulate_next_frame);
        cx.run_until_parked();
        let mid = f32::from(scroll.offset().y);
        assert!(
            mid < -10. && mid > -290.,
            "expected partial page glide, got {mid}"
        );

        // Press on the thumb (near the top of the track) and drag: cancels glide and moves immediately.
        let thumb_y = px(20.);
        cx.simulate_mouse_down(
            point(px(295.), thumb_y),
            MouseButton::Left,
            Modifiers::none(),
        );
        assert!(
            !drag.is_scrolling(),
            "pressing the thumb should cancel glide"
        );
        cx.simulate_mouse_move(
            point(px(295.), thumb_y + px(120.)),
            Some(MouseButton::Left),
            Modifiers::none(),
        );
        let dragged = f32::from(scroll.offset().y);
        assert!(
            dragged < mid - 100.,
            "dragging thumb should move scroll immediately: dragged={dragged}, mid={mid}"
        );
        cx.simulate_mouse_up(
            point(px(295.), thumb_y + px(120.)),
            MouseButton::Left,
            Modifiers::none(),
        );
    }
}
