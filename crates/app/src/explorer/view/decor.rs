//! How an item looks, the same whatever view draws it.
//!
//! [`Explorer::decoration`] works one [`Decoration`] out from the item, the display settings and
//! what the view looked up for the items on screen ([`Marks`], once a frame): the name as shown,
//! the icon, the cloud state, and whether the item is dimmed as hidden or faded as cut. A view
//! places these parts and decides none of them, so a mark can't be in one view and missing in
//! another: Details, the column view, the icon views and the search results all draw by it.
//!
//! One is made for every item drawn, in every frame: it only puts together what is known, and
//! reads and asks nothing.

use std::path::Path;
use std::sync::Arc;

use fylix_core::Entry;
use fylix_core::entry::CloudStatus;
use gpui::{
    AnyElement, App, Context, Div, Pixels, RenderImage, SharedString, Stateful, div, prelude::*,
    svg,
};
use rust_i18n::t;

use super::super::Explorer;
use super::super::cloud::States;
use super::super::ops::CutMarks;
use super::cells::{listed_visual, lists_shares};
use crate::assets::Icon;
use crate::media::MediaKey;
use crate::shell::KnownFolder;
use crate::theme;

/// How much of an item cut and not pasted yet shows, like Explorer's.
const FADED: f32 = 0.5;

/// What a view looked up for the items it draws, once a frame, in the order it draws them.
#[derive(Default)]
pub(in crate::explorer) struct Marks {
    /// The folder is a server, and its items are its shares.
    pub(in crate::explorer) shares: bool,
    /// Their thumbnails and own icons, once loaded.
    pub(in crate::explorer) images: Vec<Option<Arc<RenderImage>>>,
    /// Which of them are known folders ([`Explorer::known_folders`]).
    pub(in crate::explorer) known: Vec<Option<KnownFolder>>,
    /// Which of them are cut and not pasted yet.
    pub(in crate::explorer) cut: Vec<bool>,
    pub(in crate::explorer) cloud: CloudMarks,
}

/// Where the items' cloud states come from.
#[derive(Default)]
pub(in crate::explorer) enum CloudMarks {
    /// Nowhere: the column view's parent column, whose folder isn't scanned and whose names have
    /// no room for a badge.
    #[default]
    Unread,
    /// The folder shown: whether it is in a sync root, and what its scan found.
    Listed(bool, States),
    /// The same, for search hits. Only those right in the folder shown were scanned: one from
    /// another folder shows what its attributes alone tell, that it is online-only, and not a
    /// check it may not deserve.
    Found(bool, States),
}

impl CloudMarks {
    fn of(&self, entry: &Entry) -> Option<CloudStatus> {
        let (scanned, states) = match self {
            Self::Unread => return None,
            Self::Listed(in_cloud, states) => (*in_cloud, states),
            Self::Found(in_cloud, states) => (*in_cloud && !is_nested(entry), states),
        };
        entry.cloud_status(scanned, states.get(&entry.name).copied())
    }
}

/// Whether `entry` is named by its path: it is in a folder below the one listed or searched.
fn is_nested(entry: &Entry) -> bool {
    fylix_core::tree::parent(&entry.name).is_some()
}

/// How one item looks (see the module docs).
pub(in crate::explorer) struct Decoration {
    name: SharedString,
    /// A server's share, drawn with the network share icon.
    share: bool,
    /// One of the user's own folders (Desktop, Downloads...), with Fylix's icon for it (#915).
    known: Option<KnownFolder>,
    /// A thumbnail, or an icon of its own: a program's, the one Windows has for its type, the one
    /// the user gave the folder.
    image: Option<Arc<RenderImage>>,
    cloud: Option<CloudStatus>,
    hidden: bool,
    cut: bool,
}

impl Explorer {
    /// What the items `items` of the folder shown (indexes into `entries`, named `names`) are
    /// decorated by; `images` are their pictures.
    pub(super) fn marks(
        &self,
        entries: &[Entry],
        names: &[Arc<str>],
        items: impl Iterator<Item = usize>,
        images: Vec<Option<Arc<RenderImage>>>,
        cx: &App,
    ) -> Marks {
        let here = self.current_path();
        Marks {
            shares: lists_shares(here),
            images,
            known: self.known_folders(here, entries, items, cx),
            cut: self.cut_flags(names, cx),
            cloud: CloudMarks::Listed(
                here.is_some_and(|p| self.in_cloud(p)),
                self.cloud.snapshot(),
            ),
        }
    }

    /// What the search hits `hits`, named by their path below `root`, are decorated by.
    pub(super) fn hit_marks(
        &mut self,
        root: &Path,
        hits: &[Entry],
        cx: &mut Context<Self>,
    ) -> Marks {
        // "Search in this folder" looks in another folder than the one shown, and a search of the
        // whole PC has no root: no hit of theirs was scanned.
        let here = self.current_path() == Some(root);
        Marks {
            images: self.hit_icons(root, hits, cx),
            known: self.known_folders(Some(root), hits, 0..hits.len(), cx),
            cut: self.hits_cut(root, hits, cx),
            cloud: CloudMarks::Found(here && self.in_cloud(root), self.cloud.snapshot()),
            shares: false,
        }
    }

    /// The icons of their own that search hits show once loaded (a program's, the one the user
    /// gave a folder, Windows' for a type), as the rows of their folders do.
    fn hit_icons(
        &mut self,
        root: &Path,
        hits: &[Entry],
        cx: &mut Context<Self>,
    ) -> Vec<Option<Arc<RenderImage>>> {
        let icon_px =
            crate::media::icon_source_px(f32::from(theme::icon()), self.measured.ui_scale);
        // Hits of a search of the whole PC (no root) are on any drive, the others on one.
        let allowed = (!root.as_os_str().is_empty()).then(|| self.media_ok(root, cx));
        let keys: Vec<Option<MediaKey>> = hits
            .iter()
            .map(|hit| {
                let path = root.join(&*hit.name);
                // The index may be behind on which files are only in the cloud, and reading one
                // for its icon would download it: there only the folder shown is sure.
                let sure = !is_nested(hit) || !self.in_cloud(&path);
                let read = sure && allowed.unwrap_or_else(|| self.media_ok(&path, cx));
                let key = if read {
                    MediaKey::at(path, hit, None)
                } else {
                    MediaKey::type_icon(hit)
                };
                key.map(|key| key.with_icon_px(icon_px))
            })
            .collect();
        let wanted: Vec<MediaKey> = keys.iter().flatten().cloned().collect();
        let view = cx.entity_id();
        self.media.update(cx, |m, cx| m.want(view, wanted, cx));
        let media = self.media.read(cx);
        keys.iter()
            .map(|key| key.as_ref().and_then(|key| media.get(key)))
            .collect()
    }

    /// Which of the search hits are cut and not pasted yet: each is asked with its own folder,
    /// which the cut items are marked with. Nothing is, usually, and then none is asked.
    fn hits_cut(&self, root: &Path, hits: &[Entry], cx: &App) -> Vec<bool> {
        if !cx.has_global::<CutMarks>() {
            return Vec::new();
        }
        hits.iter()
            .map(|hit| {
                let name = Arc::from(fylix_core::tree::leaf(&hit.name));
                root.join(&*hit.name)
                    .parent()
                    .is_some_and(|dir| self.cut_flags_in(dir, &[name], cx) == [true])
            })
            .collect()
    }

    /// How `entry`, the `k`th item `marks` are of, looks.
    pub(in crate::explorer) fn decoration(
        &self,
        k: usize,
        entry: &Entry,
        marks: &Marks,
    ) -> Decoration {
        Decoration {
            name: self.shown_name_of(entry),
            share: marks.shares,
            known: marks.known.get(k).copied().flatten(),
            image: marks.images.get(k).cloned().flatten(),
            cloud: marks.cloud.of(entry),
            hidden: entry.dimmed(),
            cut: marks.cut.get(k).copied().unwrap_or(false),
        }
    }
}

impl Decoration {
    /// The name as shown: a folder's localized one (#370), without the extension while they are
    /// hidden, and never a shortcut's (#889).
    pub(in crate::explorer) fn name(&self) -> SharedString {
        self.name.clone()
    }

    /// `el`, the item's row or tile, in a hidden item's color if it is one, and translucent while
    /// it is cut.
    pub(in crate::explorer) fn dress<E: Styled>(&self, el: E) -> E {
        let el = el.text_color(if self.hidden {
            theme::text_subtle()
        } else {
            theme::text()
        });
        if self.cut { el.opacity(FADED) } else { el }
    }

    /// The item's own picture, if it shows one: none for a share or a known folder.
    pub(super) fn picture(&self) -> Option<&Arc<RenderImage>> {
        self.image.as_ref().filter(|_| !self.share)
    }

    /// The item's icon, `icon` wide, or its thumbnail, `image` wide, on a display scaled by
    /// `scale`, with the shortcut arrow of a symlink or junction ([`listed_visual`]).
    pub(in crate::explorer) fn visual(
        &self,
        entry: &Entry,
        image: Pixels,
        icon: Pixels,
        scale: f32,
    ) -> AnyElement {
        listed_visual(
            self.share,
            entry,
            self.known,
            self.image.clone(),
            image,
            icon,
            scale,
        )
    }

    /// The cloud state after the name, like Explorer: a cloud for online-only; inside sync roots a
    /// check for local files, a filled one for "Always keep on this device", arrows while syncing
    /// and a warning for files that aren't synced. Hover names the state. Reads attributes and
    /// placeholder info only, never contents.
    pub(super) fn cloud_badge(&self, ix: usize) -> Option<Stateful<Div>> {
        use CloudStatus as S;
        let (icon, color, tip) = match self.cloud? {
            S::OnlineOnly => (Icon::Cloud, theme::text_subtle(), t!("cloud.online_only")),
            S::Local => (Icon::CloudLocal, theme::synced(), t!("cloud.local")),
            S::Pinned => (Icon::CloudPinned, theme::synced(), t!("cloud.pinned")),
            S::Syncing => (Icon::CloudSyncing, theme::syncing(), t!("cloud.syncing")),
            S::NotSynced => (Icon::CloudError, theme::danger(), t!("cloud.not_synced")),
        };
        Some(
            div()
                .id(("cloud-badge", ix))
                .debug_selector(move || format!("cloud-badge-{ix}"))
                .flex_none()
                .tooltip(crate::workspace::tooltip(tip.into_owned()))
                .child(
                    svg()
                        .path(icon.path())
                        .size(theme::icon())
                        .text_color(color),
                ),
        )
    }

    /// [`Self::cloud_badge`] for a tile, where a picture may lie under it: on a small round
    /// surface of its own, as the play mark is, so it reads on any photo.
    pub(super) fn cloud_on_tile(&self, ix: usize) -> Option<Stateful<Div>> {
        Some(
            self.cloud_badge(ix)?
                .size(theme::s_20())
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::R_FULL)
                .bg(theme::overlay())
                .shadow(theme::elev_tooltip()),
        )
    }
}
