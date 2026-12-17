//! How an item looks, the same whatever view draws it.
//!
//! [`Explorer::decoration`] works one [`Decoration`] out from the item, the display settings and
//! what the view looked up for the items on screen ([`Marks`], once a frame): the name as shown,
//! the icon, the cloud state, and whether the item is dimmed as hidden or faded as cut. A view
//! places these parts and decides none of them, so a mark can't be in one view and missing in
//! another: Details, the column view and the icon views all draw by it.
//!
//! One is made for every item drawn, in every frame: it only puts together what is known, and
//! reads and asks nothing.

use std::sync::Arc;

use fylix_core::Entry;
use fylix_core::entry::CloudStatus;
use gpui::{
    AnyElement, App, Div, Pixels, RenderImage, SharedString, Stateful, div, prelude::*, svg,
};
use rust_i18n::t;

use super::super::Explorer;
use super::super::cloud::States;
use super::cells::{listed_visual, lists_shares};
use crate::assets::Icon;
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
}

impl CloudMarks {
    fn of(&self, entry: &Entry) -> Option<CloudStatus> {
        match self {
            Self::Unread => None,
            Self::Listed(in_cloud, states) => {
                entry.cloud_status(*in_cloud, states.get(&entry.name).copied())
            }
        }
    }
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
