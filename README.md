<p align="center"><img src="crates/app/assets/brand/fylix-vine.svg" width="96" alt="Fylix logo"></p>

<h1 align="center">Fylix</h1>

<p align="center"><b>A fast, GPU-rendered file explorer for Windows that never freezes.</b><br>
Written in Rust, powered by GPUI, shipped as a single standalone executable.</p>

<p align="center">
  <a href="https://github.com/seanmars/fylix/releases"><img src="https://img.shields.io/github/v/release/seanmars/fylix?label=download" alt="Latest release"></a>
  <a href="https://github.com/seanmars/fylix/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seanmars/fylix/ci.yml?label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><b>English</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a></p>

<p align="center"><img src=".github/assets/preview.png" alt="Fylix showing a folder in dark mode with the preview pane open"></p>

## Why Fylix

**Always responsive.** Directory listing, sorting, thumbnails, folder size calculations, search, and
file operations all run off the UI thread. An offline network share or a folder with 100,000 files
never blocks scrolling, typing, or switching tabs.

**Instant search.** Filter the current folder fuzzily as you type, scan subfolders at native speed,
or search your entire PC from a local file name index. With the optional background service, Fylix
reads the NTFS master file table directly and follows the USN change journal so results stay up to
date automatically.

**Fast, dependable file operations.** Large local folders go to the Windows Recycle Bin in a
fraction of a second and restore as usual. Copies and moves show live progress, queue per physical
drive, support pause and undo, and copy batches of small files in parallel on local SSDs.

**Built for multi-folder workflows.** Vertical sidebar tabs can be pinned or saved as named
workspaces. Any tab splits into dual panes with synchronized browsing and folder comparison. Drag
files onto tabs, favorites, or path bar segments to drop them directly where they belong.

**Respects your system and privacy.** Zero telemetry and no unwanted background network activity.
Fylix writes to the registry only if you opt in to "Open folders in Fylix" (backing up existing
values so turning it off restores everything cleanly), and third-party Windows shell extensions run
in an isolated host process so a misbehaving extension can never crash Fylix.

If you find Fylix useful, a ⭐ on GitHub helps others discover the project.

## Features

<table>
  <tr>
    <td width="50%"><img src=".github/assets/split-view.png" alt="Fylix dual-pane split view with details on the left and icons on the right"></td>
    <td width="50%"><img src=".github/assets/context-menu.png" alt="Fylix's native context menu showing Set as Fylix background and quick actions"></td>
  </tr>
  <tr>
    <td>Split any tab into two panes with synchronized browsing, folder compare, and independent views.</td>
    <td>A fast built-in context menu with pinned Windows actions and the full shell menu one click away.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/quick-look.png" alt="Fylix Quick Look rendering a Markdown file with checklist, table, and code block"></td>
    <td width="50%"><img src=".github/assets/properties.png" alt="Fylix's Properties window displaying folder size breakdown"></td>
  </tr>
  <tr>
    <td>Quick Look (Space) renders GitHub-style Markdown, images, PDFs, Office files, and syntax-highlighted code.</td>
    <td>A built-in Properties window (Alt+Enter) with visual storage breakdown, SHA-256 hashes, and file unblock.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/icons-light.png" alt="Fylix icons view in the light theme with the preview pane open"></td>
    <td width="50%"><img src=".github/assets/themes.png" alt="Fylix appearance settings showing themes, background materials, and accent colors"></td>
  </tr>
  <tr>
    <td>Details, icons (up to 256 px), and columns views with an integrated resizable preview pane.</td>
    <td>Light, dark, dark gray, and system themes, Mica/Acrylic/Solid materials, custom accents, and background images.</td>
  </tr>
</table>

### Browse & Organize

- **Three view modes**: Details, icons (scalable up to 256 px via Ctrl+mouse wheel), and columns
  view. Details view supports inline expandable folder trees, multi-column sorting, column
  reordering, link target display, and collapsible grouping. Each folder can remember its own view
  and sort order.
- **Tabs, workspaces, and dual panes**: Pin tabs, save tab sets as named workspaces, drag a tab out
  into its own window, or split any tab into two panes with a shared preview, synchronized browsing,
  and folder comparison. Middle-click or Ctrl+click folders in the sidebar, Home, or address bar to
  open in a new tab (Ctrl+double-click in the file list; Ctrl+middle-click opens and focuses).
- **Single window by default**: Folders opened from other apps, Win+E, or launching Fylix again
  open as a new tab in your active window. Disable "Single window" in Settings if you prefer
  separate windows. With "New windows open to: Last tabs", your windows and tabs restore across
  restarts.
- **Favorites, Home, and Shelf**: Pin folders as tiles or a list in the sidebar and on Home; drag to
  reorder or remove, and assign custom aliases without renaming folders on disk. Folders pinned to
  Quick Access in File Explorer appear automatically. Collect files across folders in the Shelf, or
  hover during drag-and-drop for spring-loaded folders.
- **Flexible chrome & touch gestures**: Resize or collapse the sidebar to an icon rail (Ctrl+B, with
  optional hover peek), hide or collapse sidebar sections, jump via the `›` root menu in the path
  bar, swipe with two fingers on a touchpad to go back/forward, and adjust interface scale
  (80%–150%) independently of Windows DPI.
- **Command palette & custom shortcuts**: Press `Ctrl+Shift+P` to run any command, and rebind every
  shortcut in Settings › Keyboard shortcuts.

### Preview & Quick Look

- Resizable preview pane and instant **Quick Look (`Space`)** for images (including SVG), PDFs,
  Word/Excel/PowerPoint documents, Markdown, syntax-highlighted source code and text, archives,
  `.gz` files, and folders.
- Real video frame thumbnails and first-page PDF thumbnails. Zoom documents, text, and PDFs in Quick
  Look with `Ctrl+wheel`, or configure `Space` to hand off to an external previewer such as
  QuickLook.

### Search

- Instant as-you-type filtering in the current folder, fast recursive search in subfolders, or
  whole-computer indexed search with fuzzy matching and structured filters for type, extension,
  size, and date ([search syntax](#search-syntax)).
- Full-text content search inside text files, source code, PDFs, and Office documents across folders
  and subfolders.
- Whole-computer results prioritize frequently opened files and folders (local only; toggle or clear
  anytime in Settings › Search).

### File Operations

- Backed by the Windows shell engine with live progress, pause, undo, and redo. Operations targeting
  the same physical drive queue automatically to avoid disk thrashing. Optional post-copy
  verification, parallel small-file copy on local SSDs, or hand-off to an external copy tool such as
  TeraCopy *(experimental)*.
- Batch rename, "Move to new folder", and right-drag / Alt-drop menus for move, copy, or shortcut.
- Built-in **Properties window (`Alt+Enter`)** displaying exact sizes, category and subfolder space
  breakdown, file attributes, default app association, SHA-256 checksums, and download unblocking —
  with Windows' native Properties one click away.
- **Fast Recycle Bin**: On local drives, large folder trees move to the Windows Recycle Bin in
  milliseconds instead of enumerating every file upfront. Restore works identically in Windows
  Recycle Bin; network drives, OneDrive, in-use files, and policy-restricted paths automatically
  fall back to Windows' engine. Can be toggled off in Settings.

### Network, Cloud, Devices & Archives

- **Network & remote**: Offline SMB shares fail fast and display their last known contents;
  `\\server` lists available shares. Built-in SFTP and WebDAV support *(experimental; plain HTTP
  requires explicit per-location approval)*. Assign custom display names to mapped drives and remote
  locations inside Fylix without modifying Windows.
- **Cloud & USB devices**: Sync status badges for OneDrive and cloud-backed folders without
  triggering unwanted downloads on preview. USB-connected phones and MTP devices appear under
  This PC for browsing, opening, and copying files to your PC (read-only).
- **Archives**: Browse and extract ZIP and 7z (including password-protected archives), tar (`.gz`,
  `.xz`, `.bz2`, `.zst`), and RAR; compress directly to ZIP. RAR and `.xz`/`.bz2`/`.zst` tar
  extraction uses Windows' built-in `libarchive` (best supported on Windows 11 23H2+).

### Windows Integration & Efficiency

- **Isolated context menus**: Menus open in dedicated popup windows so they never clip at window
  edges. Pin commands from "More options" (Git Bash, Windows Terminal, VS Code, 7-Zip, NanaZip,
  etc.) straight into the main menu; `Shift+right-click` reveals extended entries.
- **Integration API**: Launchers and automation scripts (Listary, ALTRun, AutoHotkey, PowerShell)
  can inspect Fylix's windows, tabs, and selection or trigger navigation and commands over one
  documented JSON interface ([docs/integration.md](docs/integration.md)).
- **Idle-friendly**: Zero redraws when nothing changes on screen, background indexing and folder
  sizing run in Windows efficiency mode, and caches are released when minimized to the system tray.
- **Optional folder handler *(experimental)***: Opt in to open folders — including "Show in folder"
  from browsers and "Open file location" from other apps — in Fylix instead of File Explorer, with
  an optional toggle for `Win+E` and the taskbar icon. Everything restores cleanly when turned off.
- **Updates & localization**: Signed background updates install on the next restart (never during
  active file transfers or on metered connections). Native x64 and ARM64 builds, taskbar jump list,
  safe USB eject, settings export/import, screen reader support, and 7 interface languages (English,
  Simplified Chinese, Traditional Chinese, Japanese, German, Spanish, and Brazilian Portuguese).

*Experimental* features are covered by automated tests but still maturing in real-world use;
feedback in [issues](https://github.com/seanmars/fylix/issues) is always welcome.

## Performance

<p align="center"><img src=".github/assets/responsive.gif" alt="Fylix opening a 100,000-file folder, scrolling smoothly, re-sorting by size, and filtering as you type in real time"></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="Searching 100,000 files and subfolders for one document in Windows File Explorer versus Fylix (2× speed; timer shows real seconds)"></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="Sending an identical folder of 20,000 files (~320 MB) to the Windows Recycle Bin: Fylix 0.1.0 in 0.19 s versus Windows File Explorer in 2.8 s (real time)"></p>

| Benchmark | Fylix 0.1.0 | Windows File Explorer |
| --- | --- | --- |
| Open a folder with 100,000 files (cold start) | **0.23 s** to full listing (first frame 142 ms; headless list + sort 80 ms, 31 MB peak RAM) | — |
| Search 100,000 files & subfolders for one file | **< 1.2 s** (results appear while typing) | 8.5 s |
| Send 20,000 files (~320 MB) to the Recycle Bin | **0.19 s** (restorable from Recycle Bin) | 2.8 s |

<details>
<summary>How this was measured</summary>

Measured on a single Windows 11 Pro (build 26300) machine with an AMD Ryzen 7 9800X3D, 128 GB RAM,
and NVMe SSD, with default Windows Defender real-time protection enabled and warm file system
caches.

- **100,000-file folder**: Generated with `cargo run --release -p genfiles -- 100000` (100,001
  entries including subfolders and mixed CJK/ASCII file names). Cold-start timing is the median of
  three runs of `fylix <folder> --bench startup` (`first_frame_ms`: 141.9 ms, `first_listing_ms`:
  225.2 ms, loading frame time p95: 17.0 ms). Headless enumeration and sorting measured with
  `fylix <folder> --bench list` (`list_total_ms`: 79.7 ms, peak working set: 30.7 MB).
- **100,000-file search**: Both programs searched the same 100,000-file tree (outside Windows
  Search's indexed locations) for a single target PDF nested inside a subfolder, timed from search
  start until the matching file appeared.
- **Recycle Bin**: Two identical 20,000-file trees (20 subfolders × 1,000 files, ~320 MB each) on
  the same NVMe drive sent to the Windows Recycle Bin back to back — Fylix using its default fast
  Recycle Bin (`0.187 s`) and Windows File Explorer via the standard shell recycle path (`2.795 s`).
  Both restored cleanly from Windows Recycle Bin.

Your numbers will vary by hardware, storage, and antivirus configuration. Fylix logs detailed
timings to `%LOCALAPPDATA%\Fylix\fylix.log`, and you can benchmark your own machine anytime:

```bash
fylix --bench list     # list and sort 100,000 items headless
fylix --bench index    # build the whole-disk search index from scratch
```

</details>

## Install

Download the latest build from [Releases](https://github.com/seanmars/fylix/releases). Both packages
contain the exact same Fylix binary and features:

- **Standalone exe** (`fylix-<version>.exe`): A single executable with no runtime dependencies that
  runs from any folder. By default it stores settings in `%APPDATA%\Fylix` and cache/logs in
  `%LOCALAPPDATA%\Fylix`. To run in **fully portable mode** (keeping everything next to the exe),
  create an empty file named `portable` (or a folder named `data`) in the same directory as
  `fylix.exe`.
- **Installer** (`fylix-<version>-setup.exe`): Installs Fylix per-user without administrator rights,
  or system-wide in Program Files, and registers Start menu and Windows Settings › Apps uninstall
  entries.

For Windows on ARM64, download the `-arm64` builds (`fylix-<version>-arm64.exe` or
`fylix-<version>-arm64-setup.exe`).

Builds are not Authenticode code-signed yet, so Windows SmartScreen may prompt on first launch. See
[Verifying downloads](#verifying-downloads) for provenance and signature checks.

Fylix checks GitHub Releases roughly once an hour (configurable in Settings › About) and only
installs updates signed with Fylix's own minisign key. You can also configure a custom mirror or
HTTP proxy under Settings › About › Updates › Download route (see [Privacy](#privacy)).

<details>
<summary><b>Optional background search service</b></summary>

Enabling **Settings › Search › Live updates** installs a lightweight Windows service (`FylixIndex`,
requiring administrator approval once). It reads only the NTFS master file table and USN change
journal — never file contents — and never exposes paths inside other users' profile folders. You
can uninstall it anytime from the same setting.

</details>

## Search syntax

Press `Ctrl+F` to focus the search box. Use the drop-down panel below it (press `Tab` to navigate)
to switch scope (**this folder**, **subfolders**, or **this PC**) and toggle filters.

The current folder filters fuzzily as you type (`rprt` matches `report`). Subfolder and
whole-computer searches rank direct substring matches first and group fuzzy matches under
"Similar results" (or show them right away if there are no direct hits). Prefix a query with `'`
(`'report`) for exact matching only. Filters can be typed inline and combined:

| Filter | Example | Meaning |
| --- | --- | --- |
| `type:` | `type:image;video`, `type:folder` | File category: `folder`, `document`, `image`, `audio`, `video`, `archive`, `code`, `app` |
| `ext:` or `*.` | `ext:pdf;docx`, `*.png` | File extension |
| `size:` | `size:>10mb`, `size:1mb..10mb`, `size:large` | File size (`empty`, `tiny`, `small`, `medium`, `large`, `huge`, `gigantic`) |
| `dm:` | `dm:today`, `dm:7d`, `dm:2026-12`, `dm:>2026-01-01` | Date modified: keyword, relative window (`h`/`d`/`w`), or date range |
| `file:` / `folder:` | `folder: photos` | Match files only or folders only |
| `folder\name` | `docs\report` | Item inside a folder whose name matches `docs` |
| `content:` | `content:"due date"` | Search text inside files, including PDF and Office docs (this folder and subfolders) |

Filter-only queries (such as `ext:pdf dm:7d`) sort newest first. Date keywords also work in the
active UI language (e.g., `今天`, `本週`, `本周`).

## Keyboard

<details>
<summary>Shortcuts</summary>

| Keys | Action |
| --- | --- |
| `Ctrl+T` | Go to a folder (recent places, open tabs, and paths) |
| `Ctrl+Shift+P` | Command palette (search and run any command; customize shortcuts in Settings) |
| `Ctrl+N` | Open a new window at the current folder |
| `Ctrl+W` · `Ctrl+Shift+T` | Close tab (or active split pane) · reopen last closed tab |
| `Ctrl+Tab` · `Ctrl+Shift+Tab` · `Ctrl+1…9` | Switch tabs |
| `Ctrl+Shift+S` · `Ctrl+Shift+D` | Dual pane: toggle synchronized browsing · compare folders |
| `Alt+C` · `Alt+M` | Split view: copy · move selection to the other pane |
| `Ctrl+F` · `Ctrl+Shift+F` · `Ctrl+K` | Search this folder · subfolders · whole PC (`Tab` enters scope/filters) |
| `Ctrl+L` · `Alt+D` | Focus and edit the address bar |
| `F6` · `Shift+F6` | Cycle major regions: file list, sidebar, path bar, toolbar, search box |
| `Tab` · `Shift+Tab` | Cycle focus stops across panes, sidebar, path bar, toolbar buttons, and search |
| `Alt+←` · `Alt+→` · `Alt+↑` | Back · forward · up one level |
| `F5` · `Ctrl+R` | Refresh |
| `Space` | Quick Look |
| `Alt+Enter` | Properties |
| `F2` | Rename (batch rename when multiple items are selected) |
| `Shift+F10` | Context menu |
| `Ctrl+Shift+N` | New folder |
| `Ctrl+C` · `Ctrl+X` · `Ctrl+V` | Copy · cut · paste (shared with Windows clipboard) |
| `Ctrl+Shift+C` | Copy full path |
| `Ctrl+Z` · `Ctrl+Y` / `Ctrl+Shift+Z` | Undo · redo last file operation |
| `Ctrl+Shift+A` | Add selected items to Shelf |
| `Delete` · `Shift+Delete` | Move to Recycle Bin · delete permanently |
| `Ctrl+H` | Toggle hidden items |
| `Ctrl+B` | Collapse / expand sidebar |
| `Ctrl+Shift+1…4` · `Ctrl+Shift+6` | Icons (extra large to small) · details view |
| `Ctrl+,` | Open Settings |

</details>

## Accessibility

Fylix exposes its interface to Windows screen readers through UI Automation (used by Narrator, NVDA,
and JAWS) and has been verified with NVDA and UI Automation inspection tools. The file list,
sidebar, tabs, path bar, toolbar, search, Settings, context menus, and Properties window are all
accessible from the keyboard (`F6` / `Shift+F6` cycles major regions).

See the full [keyboard guide](docs/keyboard.md) for every shortcut organized by area. If any control
is unreachable or announced poorly, please [open an issue](https://github.com/seanmars/fylix/issues)
with your screen reader name and version.

## FAQ

<details>
<summary><b>Does AGPL-3.0 restrict using Fylix at home or at work?</b></summary>

No. AGPL-3.0 imposes obligations only if you distribute a modified version of Fylix or provide it as
a network service. Everyday personal or commercial use has no restrictions.

</details>

<details>
<summary><b>What does Fylix change on my system?</b></summary>

Nothing unless you explicitly enable it.

- **Settings & cache**: Stored in `%APPDATA%\Fylix` and `%LOCALAPPDATA%\Fylix` (or inside a local
  `data` folder in portable mode).
- **Optional search service**: Installing it registers the Windows service
  `HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\FylixIndex` (requires UAC approval).
- **Optional "Open folders in Fylix"**: Registers Fylix under `HKEY_CURRENT_USER\Software\Classes`
  for `Folder` verbs (`open`/`explore`), and backs up any previous registry values to
  `%APPDATA%\Fylix\folder-handler-backup.json` so turning the setting off or running
  `fylix --restore-explorer` puts everything back verbatim. To intercept folder opens from elevated
  programs (such as Task Manager's "Open file location"), enabling the setting optionally asks once
  for UAC approval to register a COM activation class under `HKEY_LOCAL_MACHINE\Software\Classes`
  configured to run as the signed-in standard user (never elevated). On Windows builds where `Win+E`
  bypasses shell registration, enabling the `Win+E` option uses a lightweight keyboard hook while
  Fylix runs in the background (it only checks `Win+E` and logs nothing).
- **Shortcuts & credentials**: "Start when I sign in" and "Show Fylix in the Start menu" create
  standard `.lnk` shortcuts only. SFTP/WebDAV credentials are stored in Windows Credential Manager
  only when you check "Remember".

</details>

<details>
<summary><b>How do I uninstall Fylix completely?</b></summary>

Open **Settings › About › Remove Fylix from this PC** (or uninstall via Windows Settings › Apps if
you used the installer). It cleanly removes the optional search service, restores the previous
folder handler if enabled, deletes Start menu and Startup shortcuts, clears saved remote credentials
and jump list entries, removes `%LOCALAPPDATA%\Fylix` and `%APPDATA%\Fylix` (unless you tick "Keep
my settings"), and removes the executable itself.

From a terminal or script: `fylix --uninstall` (supports `--keep-settings`, `--quiet`, and
`--dry-run`). If removing the standalone exe manually, disable "Open folders in Fylix" or run
`fylix --restore-explorer` first.

</details>

<details>
<summary><b>Why does SmartScreen or my antivirus flag Fylix?</b></summary>

Release binaries are not Authenticode code-signed yet, so unsigned executables have no SmartScreen
reputation. Every release publishes SHA-256 checksums, minisign signatures, GitHub build
attestations (`gh attestation verify fylix-<version>.exe -R seanmars/fylix`), and VirusTotal scan
links — and you can always compile from source. If antivirus software blocks an auto-update on
restart, Fylix automatically rolls back to your previous working executable and notifies you.

</details>

<details>
<summary><b>Will there be a Linux or macOS version?</b></summary>

Not currently planned. While `crates/core` and `crates/formats` are largely platform-independent,
Fylix's core speed advantages rely deeply on Windows-specific APIs (NTFS MFT/USN journal, Win32
shell host isolation, Fast Recycle Bin). Feel free to share your use case in an issue.

</details>

## Design boundaries

To keep Fylix fast, predictable, and maintainable, several recurring requests are intentionally out
of scope:

- **In-process plugins or extensions**: Code loaded inside a file manager you open hundreds of times
  a day causes crashes, freezes, and API lock-in. Even Windows shell context-menu extensions are
  isolated in a separate process. **Use instead:** Fylix's external JSON
  [integration API](docs/integration.md) for launchers and automation scripts.
- **Injecting code into other apps (Open/Save dialog replacement)**: Fylix never injects DLLs or
  overrides system components to hijack other apps' Open/Save dialogs.
- **Self-elevating to administrator**: Fylix always runs with standard user privileges and
  de-elevates if launched as administrator. When an individual file operation needs elevation (such
  as pasting into `Program Files`), Windows UAC handles only that action out of process.
- **Single-app workarounds**: No hardcoded integrations for specific launchers or sync clients;
  every tool uses the same integration API and standard Windows interfaces.
- **Unrequested network access**: No telemetry and no background connections other than optional
  signed update checks and remote locations you explicitly open.
- **Embedded web browser**: No browser engine inside Fylix; no web pages in the address bar or
  live HTML execution in previews.
- **Settings bloat & speed regressions**: Features that slow down startup, directory listing, or
  right-clicks do not get merged, even behind a toggle.
- **Pull requests (for now)**: Fylix currently does not accept external pull requests (see
  [CONTRIBUTING.md](CONTRIBUTING.md)). Bug reports, root-cause findings, and feature ideas are
  welcome in [issues](https://github.com/seanmars/fylix/issues).

## Reporting a problem

The fastest way is directly inside Fylix: **Settings › About › Report a problem › Open an issue on
GitHub**. It pre-fills your Fylix and Windows versions, key settings, and recent log lines with
usernames, computer names, server hosts, and file paths automatically scrubbed. You can also copy or
save the report, or open the log directly (`%LOCALAPPDATA%\Fylix\fylix.log`).

## Building from source

Requirements: Windows 10 or 11, Visual Studio MSVC build tools, and `rustup` (the pinned toolchain
in `rust-toolchain.toml` installs automatically).

```bash
cargo fylix                                     # build and run
cargo fylix -- "C:\Windows"                     # open a specific folder
cargo nextest run --workspace --test-threads 1  # run full test suite serially
cargo lint                                      # clippy with CI-level strictness
```

| Path | Description |
| --- | --- |
| `crates/core` | Platform-independent domain model: directory listing, sorting, filtering, search, and indexing |
| `crates/formats` | Preview and content-search parsers: Office Open XML, Markdown, PDF text, EXIF, encodings, syntax highlighting |
| `crates/remote` | Remote file system backends (SFTP and WebDAV) |
| `crates/platform` | OS integration layer without UI dependencies: file ops, isolated shell menus, drives, Recycle Bin |
| `crates/ui` | Design system and GPUI components: themes, icons, motion, text inputs, popups |
| `crates/app` | GPUI desktop application and Windows-specific glue |
| `crates/indexd` | Optional Windows background service (NTFS MFT and USN change journal) |
| `crates/notes` | Release notes parser and localized changelog embedding |
| `tools/xtask` | Release automation: changesets, versioning, license bundling, packaging, publishing |

See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/architecture.md](docs/architecture.md) for coding
conventions, architecture notes, and the release workflow.

## Verifying downloads

Because release binaries are not yet Authenticode-signed, every release provides two independent
verification methods:

- **GitHub build attestation**: `gh attestation verify fylix-<version>.exe -R seanmars/fylix`
  proves the binary was produced by this repository's GitHub Actions release workflow.
- **Minisign signatures**: Every artifact ships with a `.minisig` signature verified with
  [minisign](https://jedisct1.github.io/minisign/). Fylix's built-in updater refuses to install any
  download that does not match Fylix's signing key.

## Code signing policy

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/).

See [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) for signing scope, team roles, and privacy
details.

## Privacy

Fylix collects no analytics or telemetry and never sends data about you or your files. It makes
network connections only to check GitHub Releases for updates (roughly once per hour; can be turned
off under Settings › About), to download an update you choose to install, and to connect to SMB,
SFTP, or WebDAV locations you open yourself.

If GitHub is slow or unreachable on your network, **Settings › About › Updates › Download route**
lets you specify your own HTTPS mirror prefix or HTTP proxy (`host:port`). Fylix ships no built-in
mirror and only uses one you configure. If the configured route fails, Fylix falls back to GitHub
directly and indicates it in Settings. All updates remain cryptographically verified against Fylix's
minisign key regardless of download route.

## Acknowledgements

Fylix is built on [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) from Zed and
the open-source crates listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). Its search
syntax takes inspiration from [Everything](https://www.voidtools.com/), its visual direction draws
from [Files](https://files.community/), and its vertical tab sidebar nods to the Arc browser.

Fylix originally started as a fork of [Arke](https://github.com/Koimsurai/Arke) by Koimsurai and its
contributors. We are grateful for the foundation their work provided.

## License

Licensed under [AGPL-3.0](LICENSE). Fylix is a modified version of
[Arke](https://github.com/Koimsurai/Arke), forked from upstream commit `fff996f` (2026-12-05) and
renamed to Fylix on 2026-12-06; original copyright notices are preserved. Third-party notices live
in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), and the full license texts of bundled
dependencies are in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) (also viewable in
**Settings › About › Licenses**).
