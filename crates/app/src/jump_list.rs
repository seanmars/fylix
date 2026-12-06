//! The taskbar jump list (`fylix_platform::windows::jumplist`) kept in step with the favorites,
//! named as the sidebar names them, and the recent folders.
//!
//! The default favorites (no list of the user's own yet) and the names of known folders and drives
//! come from the places a window loaded last; until a window loads them, those favorites wait and
//! the rest go by their folder's name.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{App, Entity, Global};

use crate::platform::paths;
use crate::settings::{Settings, SettingsStore};
use crate::shell::Place;

/// Recent folders handed to the jump list; Windows shows only about ten anyway.
const RECENT_MAX: usize = 12;

/// The favorites (folder and name, in the sidebar's order) and the recent folders.
type Lists = (Vec<(PathBuf, String)>, Vec<PathBuf>);

/// The places a window loaded last.
struct KnownPlaces(Vec<Place>);

impl Global for KnownPlaces {}

/// A window loaded the places: the jump list follows them if they changed.
pub(crate) fn note_places(places: &[Place], cx: &mut App) {
    if cx
        .try_global::<KnownPlaces>()
        .is_some_and(|known| known.0 == places)
    {
        return;
    }
    cx.set_global(KnownPlaces(places.to_vec()));
}

fn lists(settings: &Settings, places: &[Place]) -> Lists {
    let favorites = settings
        .tiles(places)
        .into_iter()
        .chain(settings.pinned.iter().cloned())
        .map(|path| {
            let name = settings.favorite_label(&path, places);
            (path, name)
        })
        .collect();
    let recent = settings.recent.iter().take(RECENT_MAX).cloned().collect();
    (favorites, recent)
}

/// Keeps the jump list in sync with the favorites and recent folders. One background thread
/// handles only the latest request, so quick folder changes don't queue.
pub(crate) fn follow(store: &Entity<SettingsStore>, cx: &mut App) {
    // The jump list lives in the user's profile; portable mode writes nothing there (#345).
    if paths::is_portable() {
        return;
    }
    let (tx, rx) = flume::unbounded::<Lists>();
    crate::explorer::spawn_thread("jump-list", move || {
        while let Ok(mut lists) = rx.recv() {
            while let Ok(newer) = rx.try_recv() {
                lists = newer;
            }
            if let Err(err) = crate::platform::sys::update_jump_list(&lists.0, &lists.1) {
                log::info!("jump list not updated: {err}");
            }
        }
    });
    let applied: RefCell<Option<Lists>> = RefCell::new(None);
    let watched = store.clone();
    let sync = Rc::new(move |cx: &mut App| {
        let settings = watched.read(cx);
        if !settings.loaded {
            return;
        }
        let places = cx.try_global::<KnownPlaces>().map_or(&[][..], |k| &k.0);
        let lists = lists(&settings.settings, places);
        let mut applied = applied.borrow_mut();
        if applied.as_ref() == Some(&lists) {
            return;
        }
        *applied = Some(lists.clone());
        let _ = tx.send(lists);
    });
    let on_places = Rc::clone(&sync);
    cx.observe_global::<KnownPlaces>(move |cx| on_places(cx))
        .detach();
    cx.observe(store, move |_, cx| sync(cx)).detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::{KnownFolder, PlaceKind};

    fn places() -> Vec<Place> {
        [
            ("Desktop", "桌面", KnownFolder::Desktop),
            ("Downloads", "下載", KnownFolder::Downloads),
        ]
        .into_iter()
        .map(|(folder, label, kind)| Place {
            label: label.into(),
            path: PathBuf::from(r"C:\Users\me").join(folder),
            kind: PlaceKind::Folder(kind),
        })
        .collect()
    }

    #[test]
    fn default_favorites_come_from_the_places_with_their_names() {
        let settings = Settings::default();
        let (favorites, _) = lists(&settings, &places());
        assert_eq!(
            favorites,
            [
                (PathBuf::from(r"C:\Users\me\Desktop"), "桌面".to_owned()),
                (PathBuf::from(r"C:\Users\me\Downloads"), "下載".to_owned()),
            ]
        );
        assert!(lists(&settings, &[]).0.is_empty());
    }

    #[test]
    fn favorites_go_by_the_names_the_user_gave_them() {
        let work = PathBuf::from(r"D:\workspace");
        let listed = PathBuf::from(r"D:\download");
        let mut settings = Settings {
            favorites: Some(vec![PathBuf::from(r"C:\Users\me\Downloads"), work.clone()]),
            pinned: vec![listed.clone()],
            ..Settings::default()
        };
        settings.rename_favorite(&work, "Code", "workspace");
        let (favorites, _) = lists(&settings, &places());
        assert_eq!(
            favorites,
            [
                (PathBuf::from(r"C:\Users\me\Downloads"), "下載".to_owned()),
                (work, "Code".to_owned()),
                (listed, "download".to_owned()),
            ]
        );
    }
}
