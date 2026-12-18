//! fylix-core: platform-independent directory model, sorting, filtering, search,
//! thumbnail decoding and the background directory service.
//! No UI framework and no direct Windows API calls (only std and notify), with two exceptions:
//! - `archive` loads Windows' own libarchive (archiveint.dll) or runs its tar.exe for RAR and
//!   compressed tars, so RAR support comes from the copy Windows ships instead of a decoder linked
//!   into Fylix.
//! - `winfs`, behind `RealFs`: the folder watcher (`ReadDirectoryChangesW`, see there for why not
//!   notify), folder listings and the folder size walk (`FindFirstFileExW` with large fetches), and
//!   telling network drives apart (`GetDriveTypeW`).

// Tests may unwrap / panic.
#![cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::unwrap_in_result,
        clippy::panic,
        reason = "a failing test should stop right there"
    )
)]

// Translations for user-facing text (type names, error messages). The app picks the
// locale with rust_i18n::set_locale.
rust_i18n::i18n!("locales", fallback = "en");

/// Tests: the largest single block a piece of code allocates. Counted for the whole process, since
/// decoders allocate on worker threads too, so it is exact only with no other test running at the
/// same time, as under nextest.
///
/// The largest block and not the total: decoders hand rows to worker threads through queues with
/// no limit, so the total at any moment depends on how the threads are scheduled (a slow, busy CI
/// runner queues many rows). The size of one block does not.
#[cfg(test)]
pub(crate) mod alloc_largest {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static LARGEST: AtomicUsize = AtomicUsize::new(0);

    struct Counting;

    #[global_allocator]
    static COUNTING: Counting = Counting;

    // SAFETY: every call goes straight to the system allocator; only the counter is updated.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            LARGEST.fetch_max(layout.size(), Ordering::Relaxed);
            // SAFETY: the caller's layout, passed on.
            unsafe { System.alloc(layout) }
        }

        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            LARGEST.fetch_max(layout.size(), Ordering::Relaxed);
            // SAFETY: as above.
            unsafe { System.alloc_zeroed(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            // SAFETY: the caller's pointer and layout, from `alloc` above.
            unsafe { System.dealloc(ptr, layout) };
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            LARGEST.fetch_max(new_size, Ordering::Relaxed);
            // SAFETY: as above.
            unsafe { System.realloc(ptr, layout, new_size) }
        }
    }

    /// Runs `f` and returns its result with the size in bytes of the largest block allocated
    /// while it ran.
    pub(crate) fn during<T>(f: impl FnOnce() -> T) -> (T, usize) {
        LARGEST.store(0, Ordering::Relaxed);
        let out = f();
        (out, LARGEST.load(Ordering::Relaxed))
    }
}
// File formats live in fylix-formats; they keep their paths here (`fylix_core::office`, ...).
pub use fylix_formats::{
    design, exif, highlight, markdown, office, photo_header, raw, text, text_lines,
};

pub mod archive;
pub mod collate;
pub mod compare;
pub mod content;
pub mod dirsize;
pub mod entry;
pub mod failure;
#[cfg(any(test, feature = "test-support"))]
pub mod fake;
pub mod filetype;
pub mod filter;
pub mod folder_handler;
pub mod folder_shortcut;
pub mod format;
pub mod frecency;
pub mod fs;
pub mod git;
pub mod gzip;
pub mod hash;
pub mod history;
pub mod index;
pub mod index_query;
pub mod index_service;
pub mod journal;
pub mod link;
pub mod loader;
pub mod media_info;
pub mod model;
pub mod net;
pub mod once;
pub mod path;
pub mod pdf_text;
mod pinyin;
pub mod rank;
pub mod remote;
pub mod scrub;
pub mod search;
pub mod selection;
pub mod service;
pub mod sort;
pub mod takeover;
pub mod thumb_cache;
pub mod thumbs;
pub mod time;
pub mod timeline;
pub mod tree;
pub mod typeahead;
pub mod url_shortcut;
pub mod verify;
pub mod watches;
#[cfg(windows)]
mod wide;
#[cfg(windows)]
mod winfs;

pub use entry::{Entry, EntryKind};
pub use fs::{Fs, RealFs};
pub use history::{History, Location, NavKind, NavPage};
pub use model::{Delta, DeltaOutcome, DirModel};
pub use search::{RootListing, SearchHit, SearchResults, SearchService};
pub use selection::Selection;
pub use service::{DirService, Gen, IoEvent, ListOptions, ListTiming};
pub use sort::{
    DateSection, DayBuckets, SearchColumn, SearchSort, SortColumn, SortKey, SortSpec,
    sort_search_hits,
};
pub use typeahead::TypeAhead;
#[cfg(windows)]
pub use wide::wide;
