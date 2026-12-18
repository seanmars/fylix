//! Adding a folder to the favorites and taking it off them, wherever in the window that is asked:
//! what it says, and Undo, are on the pane's notice.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, Context};
use rust_i18n::t;

use super::{Explorer, NoticeAction};
use crate::settings::SettingsStore;

impl Explorer {
    /// "Add to favorites" or "Remove from favorites" in the menu of `targets`, or of the folder
    /// shown. Several items are their first folder; a file is no favorite.
    pub(super) fn toggle_favorite(&mut self, targets: &[(PathBuf, bool)], cx: &mut Context<Self>) {
        let path = match targets.first() {
            Some((folder, true)) => folder.clone(),
            Some(_) => return,
            None => match self.current_path() {
                Some(folder) => folder.to_path_buf(),
                None => return,
            },
        };
        if self.remove_favorite(&path, cx) {
            return;
        }
        let places = Arc::clone(&self.places);
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| {
                    st.pin(&path, &places);
                },
                cx,
            );
        });
        cx.notify();
    }

    /// Takes `path` off the favorites (tiles or list) and offers Undo on a toast for a while: from
    /// a menu, or dragged off the sidebar. `false` when it isn't one.
    pub(crate) fn remove_favorite(&mut self, path: &Path, cx: &mut Context<Self>) -> bool {
        let places = Arc::clone(&self.places);
        let mut removed = None;
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(|st| removed = st.take_favorite(path, &places), cx);
        });
        let Some(removed) = removed else {
            return false;
        };
        let text = t!("sidebar.favorite_removed").into_owned();
        self.notice.text = Some(text.clone());
        self.notice.action = Some(NoticeAction {
            text,
            label: t!("toast.undo").into_owned().into(),
            run: Rc::new(move |cx: &mut App| {
                SettingsStore::global(cx).update(cx, |s, cx| {
                    s.update(|st| st.put_back_favorite(&removed, &places), cx);
                });
            }),
        });
        cx.notify();
        true
    }
}
