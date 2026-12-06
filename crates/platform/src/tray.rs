//! The notification area icon of the resident Fylix (Windows: `windows/tray.rs`): what it can
//! ask of Fylix.

/// What the icon or its menu asks for; queued for the UI thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    /// Open a new window
    Open,
    /// Switch "Open folders in Fylix" (the setting) on or off
    ToggleTakeover,
    /// Quit Fylix
    Quit,
    /// Show the update that was found (its notes and Download)
    Update,
}
