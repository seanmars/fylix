//! Saved passwords: Windows Credential Manager, generic credential `Fylix:<origin>`
//! (`Fylix:sftp://user@host:2222`), written only when the user ticks "Remember". Never in
//! settings or any file of Fylix's.
//!
//! One per origin (scheme, user, host and port), as everything else the hub keeps per server.
//! Fylix 0.1.0 wrote `Fylix:<host>`: two users of one host replaced each other's password, and
//! the password of one port (an SSH tunnel on `localhost`) was sent to another. Those entries
//! are not read any more, because they don't say which server they were saved for. They are
//! deleted when the server is forgotten and at uninstall.

use fylix_core::remote::RemoteUrl;
#[cfg(windows)]
use fylix_core::wide;

/// Where remembered secrets live.
pub trait SecretStore: Send + Sync + 'static {
    /// The secret saved for this server and user.
    fn load(&self, url: &RemoteUrl) -> Option<String>;
    /// Saves (replaces) the secret; failures are only logged.
    fn save(&self, url: &RemoteUrl, secret: &str);
    /// Removes a saved secret.
    fn forget(&self, url: &RemoteUrl);
}

/// Remembers nothing (tests, benchmarks).
pub struct NoSecrets;

impl SecretStore for NoSecrets {
    fn load(&self, _: &RemoteUrl) -> Option<String> {
        None
    }
    fn save(&self, _: &RemoteUrl, _: &str) {}
    fn forget(&self, _: &RemoteUrl) {}
}

/// Credential Manager target name: one per origin, so another user, port or protocol of the
/// same host has its own password.
pub fn target_name(url: &RemoteUrl) -> String {
    format!("{TARGET_PREFIX}{}", url.origin())
}

/// The target name Fylix 0.1.0 wrote (`Fylix:<host>`). Only deleted, never read for signing in.
fn legacy_target_name(url: &RemoteUrl) -> String {
    format!("{TARGET_PREFIX}{}", url.host)
}

/// Prefix of every target name Fylix writes (`Fylix:<origin>`, once `Fylix:<host>`).
pub const TARGET_PREFIX: &str = "Fylix:";

/// Whether a Credential Manager target name is one of Fylix's (case as Windows compares them).
#[must_use]
pub fn is_fylix_target(name: &str) -> bool {
    name.get(..TARGET_PREFIX.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(TARGET_PREFIX))
        && name.len() > TARGET_PREFIX.len()
}

/// Deletes every saved Fylix password (uninstall). Returns how many were removed.
///
/// # Errors
/// Listing the saved credentials failed (other than there being none).
#[cfg(windows)]
pub fn forget_all() -> windows::core::Result<usize> {
    use windows::Win32::Foundation::ERROR_NOT_FOUND;
    use windows::Win32::Security::Credentials::{
        CRED_ENUMERATE_FLAGS, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredEnumerateW, CredFree,
    };
    use windows::core::PCWSTR;
    let filter = wide(format!("{TARGET_PREFIX}*"));
    let mut count = 0u32;
    let mut list: *mut *mut CREDENTIALW = std::ptr::null_mut();
    // SAFETY: filter is NUL-terminated; on success `list` points to `count` entries freed below.
    let listed = unsafe {
        CredEnumerateW(
            PCWSTR(filter.as_ptr()),
            Some(CRED_ENUMERATE_FLAGS(0)),
            &raw mut count,
            &raw mut list,
        )
    };
    match listed {
        Ok(()) => {}
        Err(err) if err.code() == ERROR_NOT_FOUND.to_hresult() => return Ok(0),
        Err(err) => return Err(err),
    }
    let mut targets = Vec::new();
    // SAFETY: CredEnumerateW succeeded: `list` holds `count` valid pointers until CredFree.
    let entries = unsafe { raw_slice(list.cast_const(), count as usize) };
    for &entry in entries {
        // SAFETY: each entry points to a CREDENTIALW that is valid until CredFree.
        let cred = unsafe { &*entry };
        if cred.Type != CRED_TYPE_GENERIC {
            continue;
        }
        // SAFETY: TargetName is a NUL-terminated string inside the list, valid until CredFree.
        let name = unsafe { cred.TargetName.to_string() };
        if let Ok(name) = name
            && is_fylix_target(&name)
        {
            targets.push(name);
        }
    }
    // SAFETY: the list CredEnumerateW allocated; nothing points into it after this.
    unsafe { CredFree(list.cast()) };
    let mut removed = 0;
    for name in targets {
        let target = wide(&name);
        // SAFETY: target is NUL-terminated.
        if unsafe { CredDeleteW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, None) }.is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}

/// Windows Credential Manager.
#[cfg(windows)]
pub struct CredentialManager;

/// `len` items at `ptr`, or none when `ptr` is null or `len` is 0.
///
/// Credential Manager hands back a null `CredentialBlob` for an empty secret, and
/// `from_raw_parts` needs a non-null, aligned pointer even for an empty slice.
///
/// # Safety
/// When `ptr` is non-null and `len` is not 0, `ptr` must be aligned and point to `len`
/// initialized items that stay valid and unchanged for `'a`.
#[cfg(windows)]
unsafe fn raw_slice<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if ptr.is_null() || len == 0 {
        return &[];
    }
    // SAFETY: ptr is non-null; the caller guarantees it is aligned and points to `len` items
    // valid for 'a.
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

#[cfg(windows)]
impl CredentialManager {
    /// The user name and secret saved under this target name.
    fn read(target: &str) -> Option<(String, String)> {
        use windows::Win32::Security::Credentials::{
            CRED_TYPE_GENERIC, CREDENTIALW, CredFree, CredReadW,
        };
        use windows::core::PCWSTR;
        let target = wide(target);
        let mut found: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: target is NUL-terminated; on success `found` points to a buffer we free below.
        unsafe {
            CredReadW(
                PCWSTR(target.as_ptr()),
                CRED_TYPE_GENERIC,
                None,
                &raw mut found,
            )
        }
        .ok()?;
        // SAFETY: CredReadW succeeded, so `found` is a valid CREDENTIALW until CredFree.
        let cred = unsafe { &*found };
        // A credential written by another program may have no user name: to_string would read
        // through the null pointer.
        let user = if cred.UserName.is_null() {
            String::new()
        } else {
            // SAFETY: UserName is a non-null, NUL-terminated string inside the credential.
            unsafe { cred.UserName.to_string() }.unwrap_or_default()
        };
        // SAFETY: when not null, the blob is CredentialBlobSize bytes inside the credential,
        // valid until CredFree.
        let blob = unsafe {
            raw_slice(
                cred.CredentialBlob.cast_const(),
                cred.CredentialBlobSize as usize,
            )
        };
        let units: Vec<u16> = blob
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let secret = String::from_utf16(&units).ok();
        // SAFETY: the buffer CredReadW allocated; `cred` and `blob` are not used after this.
        unsafe { CredFree(found.cast()) };
        secret.map(|secret| (user, secret))
    }

    /// Deletes the credential under this target name. Logged, not returned: forgetting is a
    /// best effort, as saving is.
    fn delete(target: &str, host: &str) {
        use windows::Win32::Security::Credentials::{CRED_TYPE_GENERIC, CredDeleteW};
        use windows::core::PCWSTR;
        let target = wide(target);
        // SAFETY: target is NUL-terminated.
        let deleted = unsafe { CredDeleteW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, None) };
        if let Err(err) = deleted {
            log::warn!("Credential Manager did not delete the credentials for {host}: {err}");
        }
    }

    /// Whether the credential under this target name is this URL's user's.
    fn is_users(target: &str, url: &RemoteUrl) -> bool {
        Self::read(target).is_some_and(|(user, _)| url.user.as_deref() == Some(user.as_str()))
    }
}

#[cfg(windows)]
impl SecretStore for CredentialManager {
    fn load(&self, url: &RemoteUrl) -> Option<String> {
        // Target names compare without case, user names on a server may not: an entry of
        // another account is not ours to use.
        Self::read(&target_name(url))
            .filter(|(user, _)| url.user.as_deref() == Some(user.as_str()))
            .map(|(_, secret)| secret)
    }

    fn save(&self, url: &RemoteUrl, secret: &str) {
        use windows::Win32::Security::Credentials::{
            CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredWriteW,
        };
        use windows::core::PWSTR;
        let Some(user) = &url.user else { return };
        let mut target = wide(target_name(url));
        let mut name = wide(user);
        let mut blob: Vec<u8> = secret.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(target.as_mut_ptr()),
            CredentialBlobSize: u32::try_from(blob.len()).unwrap_or(0),
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            UserName: PWSTR(name.as_mut_ptr()),
            ..Default::default()
        };
        // SAFETY: the buffers credential points to are valid for the call.
        if let Err(err) = unsafe { CredWriteW(&raw const credential, 0) } {
            log::warn!(
                "Credential Manager did not save credentials for {}: {err}",
                url.host
            );
        }
        blob.fill(0);
    }

    fn forget(&self, url: &RemoteUrl) {
        // Also what Fylix 0.1.0 saved for this user under the host alone: nothing reads it now.
        for target in [target_name(url), legacy_target_name(url)] {
            if Self::is_users(&target, url) {
                Self::delete(&target, &url.host);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{is_fylix_target, legacy_target_name, target_name};
    use fylix_core::remote::RemoteUrl;
    use std::path::Path;

    fn url(text: &str) -> RemoteUrl {
        RemoteUrl::from_path(Path::new(text)).unwrap()
    }

    /// A password saved for one server is not found for another user, port or protocol of the
    /// same host (two SSH tunnels on `localhost`).
    #[test]
    fn a_password_is_saved_per_origin() {
        let tunnel = url("sftp://root@localhost:2222/srv");
        assert_eq!(target_name(&tunnel), "Fylix:sftp://root@localhost:2222");
        assert_eq!(
            target_name(&tunnel),
            target_name(&url("sftp://root@localhost:2222/other/folder")),
            "any folder of it"
        );
        for other in [
            "sftp://root@localhost:2223/srv",
            "sftp://admin@localhost:2222/srv",
            "https://root@localhost:2222/srv",
            "sftp://root@example.com:2222/srv",
        ] {
            assert_ne!(target_name(&tunnel), target_name(&url(other)), "{other}");
        }
        assert!(is_fylix_target(&target_name(&tunnel)), "uninstall finds it");
        assert_ne!(target_name(&tunnel), legacy_target_name(&tunnel));
        assert!(is_fylix_target(&legacy_target_name(&tunnel)));
    }

    #[cfg(windows)]
    #[test]
    fn an_empty_secret_has_no_blob_to_read() {
        use super::raw_slice;
        // SAFETY: a null pointer is never read.
        let empty: &[u8] = unsafe { raw_slice(std::ptr::null(), 0) };
        assert!(empty.is_empty());
        // SAFETY: a null pointer is never read, whatever the size says.
        let lying: &[u8] = unsafe { raw_slice(std::ptr::null(), 4) };
        assert!(lying.is_empty());
        let bytes = [1u8, 0, 2, 0];
        // SAFETY: bytes holds 4 initialized bytes for the whole test.
        let read = unsafe { raw_slice(bytes.as_ptr(), bytes.len()) };
        assert_eq!(read, &bytes);
    }

    #[test]
    fn only_fylix_targets_are_forgotten() {
        assert!(is_fylix_target("Fylix:nas.local"));
        assert!(is_fylix_target("fylix:files.example.com"));
        assert!(!is_fylix_target("Fylix:"));
        assert!(!is_fylix_target("Fylixy:host"));
        assert!(!is_fylix_target("git:https://github.com"));
        assert!(!is_fylix_target("Ark"));
    }
}
