//! Mouse gestures: the right button held in the file list and moved in one or two directions runs
//! a command when it is let go (`Settings::mouse_gestures`).

use gpui::{
    AnyElement, App, PathBuilder, Pixels, Point, Window, anchored, canvas, deferred, div, point,
    prelude::*, px,
};

use super::Explorer;
use crate::settings::{Settings, SettingsStore};
use crate::theme::{self, UiFont as _};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub(crate) const fn arrow(self) -> char {
        match self {
            Self::Up => '↑',
            Self::Down => '↓',
            Self::Left => '←',
            Self::Right => '→',
        }
    }

    /// How far `p` is in this direction.
    fn reach(self, p: Point<Pixels>) -> f32 {
        match self {
            Self::Up => -f32::from(p.y),
            Self::Down => f32::from(p.y),
            Self::Left => -f32::from(p.x),
            Self::Right => f32::from(p.x),
        }
    }
}

/// A gesture: the directions drawn, in order, and the command (`commands.rs` id) it runs. The id
/// is also what `Settings::gestures_off` stores.
pub(crate) struct Gesture {
    pub(crate) strokes: &'static [Dir],
    pub(crate) command: &'static str,
}

impl Gesture {
    pub(crate) fn arrows(&self) -> String {
        self.strokes.iter().map(|d| d.arrow()).collect()
    }
}

/// The shortest move, in logical pixels, that counts as a stroke: shorter hooks and jitter at the
/// end of a stroke are ignored.
const MIN_STROKE: f32 = 16.;
/// A move counts toward an axis only within 40° of it (tan 40°); one nearer the diagonal counts as
/// no direction.
const MOVE_SLOPE: f32 = 0.84;
/// In a gesture of more strokes, each stroke as a whole must stay within 30° of its axis (tan
/// 30°): a shaky diagonal reads as strokes that each lean 45°, and is no gesture.
const STROKE_SLOPE: f32 = 0.58;

/// `(dx, dy)` as `(along the nearer axis, across it)`, both positive.
fn along_across(from: Point<Pixels>, to: Point<Pixels>) -> (f32, f32) {
    let (ax, ay) = (
        f32::from(to.x - from.x).abs(),
        f32::from(to.y - from.y).abs(),
    );
    (ax.max(ay), ax.min(ay))
}

/// The directions `trail` went in, in order, a repeated direction once.
pub(crate) fn directions(trail: &[Point<Pixels>]) -> Vec<Dir> {
    let mut strokes: Vec<(Dir, usize, usize)> = Vec::new();
    let mut anchor = 0;
    for (ix, &p) in trail.iter().enumerate().skip(1) {
        let from = trail[anchor];
        let (along, across) = along_across(from, p);
        if along < MIN_STROKE || across > along * MOVE_SLOPE {
            continue;
        }
        let (dx, dy) = (p.x - from.x, p.y - from.y);
        let dir = match (dx.abs() >= dy.abs(), dx < px(0.), dy < px(0.)) {
            (true, true, _) => Dir::Left,
            (true, false, _) => Dir::Right,
            (false, _, true) => Dir::Up,
            (false, _, false) => Dir::Down,
        };
        match strokes.last_mut() {
            Some((last, _, end)) if *last == dir => *end = ix,
            Some((last, _, end)) => {
                let last = *last;
                let corner = (anchor..=ix)
                    .max_by(|&a, &b| last.reach(trail[a]).total_cmp(&last.reach(trail[b])))
                    .unwrap_or(anchor);
                *end = corner;
                strokes.push((dir, corner, ix));
            }
            None => strokes.push((dir, anchor, ix)),
        }
        anchor = ix;
    }
    let straight = |&(_, from, to): &(Dir, usize, usize)| {
        let (along, across) = along_across(trail[from], trail[to]);
        across <= along * STROKE_SLOPE
    };
    if strokes.len() > 1 && !strokes.iter().all(straight) {
        return Vec::new();
    }
    strokes.into_iter().map(|(dir, ..)| dir).collect()
}

/// The gestures, as browsers have them, and →↑ for the folder above.
pub(crate) const GESTURES: [Gesture; 7] = [
    Gesture {
        strokes: &[Dir::Left],
        command: "go_back",
    },
    Gesture {
        strokes: &[Dir::Right],
        command: "go_forward",
    },
    Gesture {
        strokes: &[Dir::Right, Dir::Up],
        command: "go_up",
    },
    Gesture {
        strokes: &[Dir::Down, Dir::Right],
        command: "close_tab",
    },
    Gesture {
        strokes: &[Dir::Up, Dir::Down],
        command: "refresh",
    },
    Gesture {
        strokes: &[Dir::Up, Dir::Left],
        command: "prev_tab",
    },
    Gesture {
        strokes: &[Dir::Up, Dir::Right],
        command: "next_tab",
    },
];

/// The right button let go after a gesture: its command runs from where the keyboard focus is,
/// the pane it was drawn in (D3); a drawing that is no gesture does nothing.
pub(super) fn run(trail: &[Point<Pixels>], window: &mut Window, cx: &mut App) {
    let settings = &SettingsStore::global(cx).read(cx).settings;
    let command = recognize(&directions(trail), settings).and_then(crate::commands::find);
    if let Some(command) = command {
        let action = command.action();
        window.defer(cx, move |window, cx| window.dispatch_action(action, cx));
    }
}

impl Explorer {
    /// While a gesture is drawn: its trail, and by the pointer the name of the command it would
    /// run (none while it is no gesture).
    pub(super) fn render_gesture(&self, cx: &mut App) -> Option<AnyElement> {
        let trail = self.right_press.as_ref()?.trail.clone()?;
        let end = *trail.last()?;
        let settings = &SettingsStore::global(cx).read(cx).settings;
        let label = recognize(&directions(&trail), settings)
            .and_then(crate::commands::find)
            .map(crate::commands::Command::label);
        let line = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let mut path = PathBuilder::stroke(theme::scaled_px(3.));
                path.move_to(trail[0]);
                for &p in &trail[1..] {
                    path.line_to(p);
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, theme::signal_line());
                }
            },
        )
        .absolute()
        .size_full();
        let hint = label.map(|label| {
            deferred(
                anchored()
                    .position(end + point(theme::s_12(), theme::POINTER_CLEARANCE))
                    .snap_to_window_with_margin(theme::s_8())
                    .child(
                        div()
                            .debug_selector(|| "gesture-hint".to_owned())
                            .px(theme::s_8())
                            .py(theme::s_4())
                            .rounded(theme::r_8())
                            .bg(theme::overlay())
                            .shadow(theme::elev_tooltip())
                            .ui_font()
                            .text_size(theme::fs_12())
                            .text_color(theme::text())
                            .child(label),
                    ),
            )
            .with_priority(1)
        });
        Some(
            div()
                .absolute()
                .size_full()
                .child(line)
                .children(hint)
                .into_any_element(),
        )
    }
}

/// The command of the gesture drawn as `dirs`, unless that gesture is turned off; `None` for a
/// drawing that is no gesture.
pub(crate) fn recognize(dirs: &[Dir], settings: &Settings) -> Option<&'static str> {
    GESTURES
        .iter()
        .find(|g| g.strokes == dirs)
        .map(|g| g.command)
        .filter(|id| !settings.gesture_off(id))
}

#[cfg(test)]
mod tests {
    use gpui::{point, px};

    use super::*;
    use Dir::{Down, Left, Right, Up};

    #[test]
    fn each_gesture_runs_its_command() {
        let s = Settings::default();
        let read = |dirs: &[Dir]| recognize(dirs, &s);
        assert_eq!(read(&[Left]), Some("go_back"));
        assert_eq!(read(&[Right]), Some("go_forward"));
        assert_eq!(read(&[Down, Right]), Some("close_tab"));
        assert_eq!(read(&[Up, Down]), Some("refresh"));
        assert_eq!(read(&[Up, Left]), Some("prev_tab"));
        assert_eq!(read(&[Up, Right]), Some("next_tab"));
        assert_eq!(read(&[Right, Up]), Some("go_up"));
        for g in &GESTURES {
            assert!(
                crate::commands::find(g.command).is_some(),
                "{} is a command",
                g.command
            );
        }
    }

    #[test]
    fn a_gesture_turned_off_or_no_gesture_runs_nothing() {
        let mut s = Settings::default();
        s.toggle_gesture("close_tab");
        assert_eq!(recognize(&[Down, Right], &s), None);
        assert_eq!(recognize(&[Left], &s), Some("go_back"));
        assert_eq!(recognize(&[], &s), None);
        assert_eq!(recognize(&[Down], &s), None);
        assert_eq!(recognize(&[Right, Down], &s), None);
        assert_eq!(
            recognize(&[Up, Down, Up], &s),
            None,
            "more than two strokes"
        );
        assert_eq!(recognize(&[Down, Right, Left], &s), None);
    }

    /// Points every `step` px along lines of `(degrees, length)` (0° right, 90° down), each
    /// pushed up to `jitter` px to a side at random (a fixed seed), as a hand that does not hold
    /// still.
    fn walk(lines: &[(f32, f32)], step: f32, jitter: f32) -> Vec<Point<Pixels>> {
        walk_from(7, lines, step, jitter)
    }

    fn walk_from(
        mut seed: u32,
        lines: &[(f32, f32)],
        step: f32,
        jitter: f32,
    ) -> Vec<Point<Pixels>> {
        let (mut x, mut y) = (500f32, 500f32);
        let mut trail = vec![point(px(x), px(y))];
        for &(deg, len) in lines {
            let (sin, cos) = deg.to_radians().sin_cos();
            let mut done = 0.;
            while done < len {
                done = (done + step).min(len);
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let off =
                    (f32::from(u16::try_from((seed >> 8) % 2001).unwrap()) / 1000. - 1.) * jitter;
                trail.push(point(
                    px(x + cos * done - sin * off),
                    px(y + sin * done + cos * off),
                ));
            }
            x += cos * len;
            y += sin * len;
        }
        trail
    }

    fn read(lines: &[(f32, f32)], jitter: f32) -> [Vec<Dir>; 2] {
        [2., 10.].map(|step| directions(&walk(lines, step, jitter)))
    }

    #[test]
    fn a_line_near_an_axis_is_one_stroke() {
        for jitter in [0., 3., 8.] {
            assert_eq!(read(&[(180., 80.)], jitter), [[Left], [Left]], "{jitter}");
        }
        for off in [20., 35.] {
            assert_eq!(read(&[(180. + off, 80.)], 2.), [[Left], [Left]], "{off}°");
        }
        assert_eq!(read(&[(50., 80.)], 2.), [[Down], [Down]]);
    }

    #[test]
    fn a_diagonal_is_not_two_strokes() {
        assert_eq!(read(&[(45., 80.)], 2.), [vec![], vec![]]);
    }

    #[test]
    fn a_turn_starts_the_second_stroke() {
        assert_eq!(
            read(&[(90., 60.), (0., 60.)], 2.),
            [[Down, Right], [Down, Right]]
        );
        let rounded = [(90., 50.), (67.5, 8.), (45., 8.), (22.5, 8.), (0., 50.)];
        assert_eq!(read(&rounded, 4.), [[Down, Right], [Down, Right]]);
        assert_eq!(
            read(&[(260., 60.), (100., 60.)], 3.),
            [[Up, Down], [Up, Down]]
        );
        assert_eq!(
            read(&[(270., 60.), (0., 18.)], 1.),
            [[Up, Right], [Up, Right]],
            "a short second stroke still counts"
        );
    }

    #[test]
    fn a_hook_at_the_end_is_ignored() {
        assert_eq!(read(&[(180., 80.), (90., 15.)], 1.), [[Left], [Left]]);
        assert_eq!(read(&[(180., 80.), (0., 6.)], 1.), [[Left], [Left]]);
    }

    /// Before strokes were checked whole, about 2.5% of shaky diagonals read as ↓→ (close the
    /// tab).
    #[test]
    fn a_shaky_diagonal_is_never_two_strokes() {
        for seed in 1..100 {
            for jitter in [1., 2., 4.] {
                for step in [2., 4., 10.] {
                    for deg in [42., 45., 48.] {
                        let read = directions(&walk_from(seed, &[(deg, 100.)], step, jitter));
                        assert!(read.len() < 2, "{seed} {jitter} {step} {deg}°: {read:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn no_trail_is_no_stroke() {
        assert!(directions(&[]).is_empty());
        assert!(directions(&walk(&[(0., 10.)], 2., 0.)).is_empty());
    }
}
