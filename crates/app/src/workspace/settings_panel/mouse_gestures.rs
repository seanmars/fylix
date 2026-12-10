//! Settings › Mouse gestures: the switch for all of them, and one for each gesture
//! (`explorer/gesture.rs`), dimmed while gestures are off.

use gpui::{AnyElement, Context, SharedString, div, prelude::*};
use rust_i18n::t;

use super::rows::{card, group, needs, sub_row_with, switch};
use super::{Page, SettingsPanel};
use crate::assets::Icon;
use crate::explorer::gesture::GESTURES;

pub(super) fn draw(p: &Page<'_>, _cx: &mut Context<SettingsPanel>) -> Vec<AnyElement> {
    let s = p.s;
    let all = card(
        Icon::Mouse,
        t!("settings.mouse_gestures"),
        Some(t!("settings.mouse_gestures_desc")),
        switch("mouse-gestures", s.mouse_gestures, |st| {
            st.mouse_gestures = !st.mouse_gestures;
        }),
    );
    let each = GESTURES.iter().filter_map(|g| {
        let command = crate::commands::find(g.command)?;
        let id = g.command;
        Some(sub_row_with(
            command.label().into(),
            Some(g.arrows().into()),
            switch(
                SharedString::from(format!("gesture-{id}")),
                !s.gesture_off(id),
                move |st| st.toggle_gesture(id),
            ),
        ))
    });
    let rows = div()
        .flex()
        .flex_col()
        .child(all)
        .child(needs(
            s.mouse_gestures,
            div().flex().flex_col().children(each).into_any_element(),
        ))
        .into_any_element();
    vec![group(None, vec![rows])]
}
