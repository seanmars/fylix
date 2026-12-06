//! Taskbar jump list: favorite and recent folders that open in Fylix, plus a "New window" task.
//! The favorites go by the names the app gives them; the recent folders by their own.
//!
//! Uses `ICustomDestinationList`; Windows stores the list in the Recent folder, no registry
//! writes. Each entry is a shortcut to fylix.exe with the folder as argument. Entries the user
//! removed from the list are never added back.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use fylix_core::wide;
use windows::Win32::Foundation::VARIANT_TRUE;
use windows::Win32::Storage::EnhancedStorage::{PKEY_AppUserModel_IsDestListSeparator, PKEY_Title};
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemAlloc};
use windows::Win32::System::Variant::{VT_BOOL, VT_LPWSTR};
use windows::Win32::UI::Shell::Common::{IObjectArray, IObjectCollection};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    DestinationList, EnumerableObjectCollection, ICustomDestinationList, IShellLinkW, ShellLink,
};
use windows::core::{Interface, PCWSTR, PWSTR};

/// Max recent folders; Windows shows only about ten by default anyway. The favorites all go in:
/// the user chose each one, and Windows leaves out what doesn't fit.
const RECENT_MAX: usize = 8;

/// Shortcut arguments: the quoted folder path.
fn args_for(folder: &Path) -> String {
    format!("\"{}\"", folder.display())
}

/// Display title: folder name, or the full path for drive roots.
fn title_for(folder: &Path) -> String {
    folder.file_name().map_or_else(
        || folder.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// VT_LPWSTR PROPVARIANT. The string is CoTaskMemAlloc'd and freed by PropVariantClear on drop.
pub(crate) fn string_variant(text: &str) -> Option<PROPVARIANT> {
    let units = wide(text);
    let bytes = units.len() * 2;
    // SAFETY: allocates `bytes`, fully written below and then owned by the PROPVARIANT.
    let ptr = unsafe { CoTaskMemAlloc(bytes) }.cast::<u16>();
    if ptr.is_null() {
        return None;
    }
    // SAFETY: ptr points to freshly allocated memory of sufficient size.
    unsafe { std::ptr::copy_nonoverlapping(units.as_ptr(), ptr, units.len()) };
    Some(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_LPWSTR,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 {
                    pwszVal: PWSTR(ptr),
                },
            }),
        },
    })
}

/// Builds one jump list shortcut to `exe` with the given arguments, title, tooltip and icon.
///
/// # Safety
/// COM must be initialized on this thread.
unsafe fn link(
    exe: &Path,
    args: &str,
    title: &str,
    tip: &str,
    icon: (&str, i32),
) -> Option<IShellLinkW> {
    // SAFETY: COM is initialized per the contract.
    let link: IShellLinkW =
        unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let exe_w = wide(exe.as_os_str());
    // SAFETY: a COM call on the link made above; the string outlives it.
    unsafe { link.SetPath(PCWSTR(exe_w.as_ptr())) }.ok()?;
    let args_w = wide(args);
    // SAFETY: as above.
    unsafe { link.SetArguments(PCWSTR(args_w.as_ptr())) }.ok()?;
    let tip_w = wide(tip);
    // Ignored: a link without its tooltip works the same.
    // SAFETY: as above.
    let _ = unsafe { link.SetDescription(PCWSTR(tip_w.as_ptr())) };
    let icon_w = wide(icon.0);
    // Ignored: a link without its icon shows the exe's.
    // SAFETY: as above.
    let _ = unsafe { link.SetIconLocation(PCWSTR(icon_w.as_ptr()), icon.1) };
    let store: IPropertyStore = link.cast().ok()?;
    let value = string_variant(title)?;
    let key = PKEY_Title;
    // SAFETY: a COM call on the link's property store; key and value outlive it.
    unsafe { store.SetValue(&raw const key, &raw const value) }.ok()?;
    // SAFETY: a COM call on the link's property store.
    unsafe { store.Commit() }.ok()?;
    Some(link)
}

/// Arguments of entries the user removed; these must not be added back.
///
/// # Safety
/// COM must be initialized on this thread.
unsafe fn removed_args(removed: &IObjectArray) -> HashSet<String> {
    let mut out = HashSet::new();
    // SAFETY: COM is initialized per the contract; `removed` is a valid interface.
    let count = unsafe { removed.GetCount() }.unwrap_or(0);
    for i in 0..count {
        // SAFETY: as above; `i` is below the count.
        let Ok(link) = (unsafe { removed.GetAt::<IShellLinkW>(i) }) else {
            continue;
        };
        let mut buf = [0u16; 1024];
        // SAFETY: a COM call on a link from the array; buf is writable for the call.
        if unsafe { link.GetArguments(&mut buf) }.is_ok() {
            let end = buf.iter().position(|&u| u == 0).unwrap_or(buf.len());
            out.insert(String::from_utf16_lossy(&buf[..end]));
        }
    }
    out
}

/// The words of the jump list, in the user's language, and how a new window is asked for.
pub struct Labels<'a> {
    /// The favorites' category (named so it doesn't clash with Windows' own "Pinned").
    pub favorites: &'a str,
    /// The recent folders' category.
    pub recent: &'a str,
    /// The task that opens a new window.
    pub new_window: &'a str,
    /// The arguments that task starts fylix.exe with.
    pub new_window_args: &'a str,
}

/// A line between tasks, for the favorites put there ([`update`]).
///
/// # Safety
/// COM must be initialized on this thread.
unsafe fn separator() -> Option<IShellLinkW> {
    // SAFETY: COM is initialized per the contract.
    let link: IShellLinkW =
        unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let store: IPropertyStore = link.cast().ok()?;
    let value = PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_BOOL,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 {
                    boolVal: VARIANT_TRUE,
                },
            }),
        },
    };
    let key = PKEY_AppUserModel_IsDestListSeparator;
    // SAFETY: a COM call on the link's property store; key and value outlive it.
    unsafe { store.SetValue(&raw const key, &raw const value) }.ok()?;
    // SAFETY: a COM call on the link's property store.
    unsafe { store.Commit() }.ok()?;
    Some(link)
}

/// The links as the array a category or the tasks are given.
///
/// # Safety
/// COM must be initialized on this thread.
unsafe fn collection(links: &[IShellLinkW]) -> windows::core::Result<IObjectArray> {
    // SAFETY: COM is initialized per the contract.
    let col: IObjectCollection =
        unsafe { CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER) }?;
    for link in links {
        // Ignored: the entry is left out; the rest of the list still goes in.
        // SAFETY: a COM call on the collection made above.
        let _ = unsafe { col.AddObject(link) };
    }
    col.cast()
}

/// Replaces the jump list with the favorites (folder and name, in order) and the recent folders.
/// Call from a background thread; initializes COM.
///
/// With "Show recently opened items in Start, Jump Lists and File Explorer" turned off, Windows
/// refuses every category, but still shows the tasks: the favorites then go above the "New
/// window" task, apart from it by a line, and the recent folders stay out as the user asked.
pub fn update(
    favorites: &[(PathBuf, String)],
    recent: &[PathBuf],
    labels: &Labels<'_>,
) -> Result<(), crate::error::PlatformError> {
    let exe = std::env::current_exe()?;
    let _com = crate::windows::fileops::Com::init()?;
    let folder_icon = (r"%SystemRoot%\System32\imageres.dll", 3);
    // Every COM call below runs on this thread, where COM is initialized; all interfaces are
    // created and used here.
    // SAFETY: as above.
    let list: ICustomDestinationList =
        unsafe { CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER) }?;
    let mut slots = 0u32;
    // SAFETY: as above; slots is a valid out pointer.
    let removed: IObjectArray = unsafe { list.BeginList(&raw mut slots) }?;
    // SAFETY: as above.
    let skip = unsafe { removed_args(&removed) };
    let links = |items: Vec<(&Path, String)>, max: usize| -> Vec<IShellLinkW> {
        items
            .into_iter()
            .filter(|(folder, _)| !skip.contains(&args_for(folder)))
            .filter_map(|(folder, title)| {
                let args = args_for(folder);
                let tip = folder.display().to_string();
                // SAFETY: as above.
                unsafe { link(&exe, &args, &title, &tip, folder_icon) }
            })
            .take(max)
            .collect()
    };
    let append = |name: &str, items: &[IShellLinkW]| -> bool {
        if items.is_empty() {
            return true;
        }
        // SAFETY: as above.
        let Ok(arr) = (unsafe { collection(items) }) else {
            return false;
        };
        let name = wide(name);
        // A removed entry makes the whole category fail. They are skipped above; if it
        // still fails, the category is left out.
        // SAFETY: as above; name outlives the call.
        unsafe { list.AppendCategory(PCWSTR(name.as_ptr()), &arr) }.is_ok()
    };
    let favorite_links = links(
        favorites
            .iter()
            .map(|(folder, name)| (folder.as_path(), name.clone()))
            .collect(),
        usize::MAX,
    );
    let mut tasks = Vec::new();
    if append(labels.favorites, &favorite_links) {
        let recent_links = links(
            recent
                .iter()
                .filter(|folder| !favorites.iter().any(|(favorite, _)| favorite == *folder))
                .map(|folder| (folder.as_path(), title_for(folder)))
                .collect(),
            RECENT_MAX,
        );
        // Ignored: as above, a category that fails is left out.
        let _ = append(labels.recent, &recent_links);
    } else {
        log::info!("jump list categories refused (recent items off): favorites go in the tasks");
        tasks.extend(favorite_links);
        // SAFETY: as above.
        tasks.extend(unsafe { separator() });
    }
    // Task: new window (handed to the running instance when Fylix stays resident), a window
    // even in single window mode.
    let exe_icon = exe.display().to_string();
    let title = labels.new_window;
    // SAFETY: as above.
    tasks.extend(unsafe { link(&exe, labels.new_window_args, title, title, (&exe_icon, 0)) });
    // SAFETY: as above.
    let tasks = unsafe { collection(&tasks) }?;
    // Ignored: the list goes in without its tasks.
    // SAFETY: as above.
    let _ = unsafe { list.AddUserTasks(&tasks) };
    // SAFETY: as above.
    Ok(unsafe { list.CommitList() }?)
}

/// Removes Fylix's jump list (uninstall): the one of the AppUserModelID `app_id`
/// (`windows/app_id.rs`), and the one Windows kept under the ID it derived from the exe path, which
/// versions before 0.11 had. Call from a background thread; initializes COM.
pub fn clear(app_id: &str) -> Result<(), crate::error::PlatformError> {
    let _com = crate::windows::fileops::Com::init()?;
    // SAFETY: COM is initialized; the list is created and used on this thread.
    let list: ICustomDestinationList =
        unsafe { CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER) }?;
    // Ignored: there may be no list under the derived ID. A null ID is this process's own: the
    // derived one, as the uninstaller starts Fylix before it takes its ID.
    // SAFETY: as above.
    let _ = unsafe { list.DeleteList(PCWSTR::null()) };
    let id = wide(app_id);
    // SAFETY: as above; id is NUL-terminated and outlives the call.
    Ok(unsafe { list.DeleteList(PCWSTR(id.as_ptr())) }?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_and_titles() {
        assert_eq!(
            args_for(Path::new(r"C:\Users\me\My Photos")),
            r#""C:\Users\me\My Photos""#
        );
        assert_eq!(title_for(Path::new(r"C:\Users\me\My Photos")), "My Photos");
        assert_eq!(title_for(Path::new(r"D:\")), r"D:\");
    }

    #[test]
    fn makes_a_titled_link() {
        let _com = crate::windows::fileops::Com::init().unwrap();
        // SAFETY: COM is initialized above.
        let made = unsafe {
            link(
                Path::new(r"C:\Windows\notepad.exe"),
                r#""C:\Temp""#,
                "Temp",
                r"C:\Temp",
                (r"%SystemRoot%\System32\imageres.dll", 3),
            )
        };
        assert!(made.is_some());
    }

    #[test]
    fn makes_a_separator() {
        let _com = crate::windows::fileops::Com::init().unwrap();
        // SAFETY: COM is initialized above.
        assert!(unsafe { separator() }.is_some());
    }
}
