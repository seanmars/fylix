//! The icon of a Git repository's folder in the file list (`explorer/git_roots.rs`).

use super::*;

fn repos(fs: &FakeFs) {
    fs.insert_dir(
        r"C:\work",
        vec![
            dir("clone"),
            dir("plain"),
            dir("worktree"),
            file(".git", 10),
        ],
    );
    fs.insert_dir(r"C:\work\clone", vec![dir(".git"), file("readme.md", 10)]);
    fs.insert_dir(r"C:\work\plain", vec![file("notes.txt", 10)]);
    fs.insert_dir(r"C:\work\worktree", vec![file(".git", 40)]);
}

const FOLDERS: [&str; 3] = ["clone", "plain", "worktree"];
const SELECTORS: [&str; 3] = [
    "git-folder:clone",
    "git-folder:plain",
    "git-folder:worktree",
];

/// The folders drawn with the Git folder icon.
fn git_folders(cx: &mut VisualTestContext) -> Vec<&'static str> {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    FOLDERS
        .into_iter()
        .zip(SELECTORS)
        .filter(|(_, selector)| cx.debug_bounds(selector).is_some())
        .map(|(name, _)| name)
        .collect()
}

fn wait_git_folders(cx: &mut VisualTestContext, expected: &[&str]) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while git_folders(cx) != expected {
        assert!(Instant::now() < deadline, "drawn: {:?}", git_folders(cx));
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A folder holding `.git` (a folder in a clone, a file in a worktree) gets the Git folder icon,
/// as big as any icon and before its name; other folders and files keep theirs.
#[gpui::test]
fn repository_folders_get_the_git_folder_icon(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    repos(&fs);
    let (view, cx) = setup(
        cx,
        Arc::clone(&fs),
        Arc::new(FakeShell::default()),
        r"C:\work",
    );
    wait_until(cx, &view, "load", loaded(r"C:\work"));
    wait_git_folders(cx, &["clone", "worktree"]);

    let icon = cx.debug_bounds("git-folder:clone").expect("the icon");
    let name = cx.debug_bounds("name:clone").expect("the clone's row");
    assert!(
        icon.origin.x + icon.size.width <= name.origin.x,
        "the icon comes before the name: {icon:?} {name:?}"
    );
    assert_eq!(icon.size.width, crate::theme::icon(), "{icon:?}");
    assert_eq!(icon.size.height, crate::theme::icon(), "{icon:?}");

    // The icons view draws it at the tile's icon size.
    cx.simulate_keystrokes("ctrl-shift-2");
    wait_git_folders(cx, &["clone", "worktree"]);
    let tile = cx.debug_bounds("git-folder:clone").expect("the icon");
    assert!(tile.size.width > icon.size.width, "{tile:?}");
}

/// A refresh asks again: a folder that stopped being a repository gets the plain folder back, one
/// that became a repository gets the Git folder.
#[gpui::test]
fn a_refresh_reads_the_repositories_again(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    repos(&fs);
    let (view, cx) = setup(
        cx,
        Arc::clone(&fs),
        Arc::new(FakeShell::default()),
        r"C:\work",
    );
    wait_until(cx, &view, "load", loaded(r"C:\work"));
    wait_git_folders(cx, &["clone", "worktree"]);

    fs.remove(Path::new(r"C:\work\clone"), ".git");
    fs.add_entry(Path::new(r"C:\work\plain"), dir(".git"));
    cx.simulate_keystrokes("f5");
    wait_git_folders(cx, &["plain", "worktree"]);
}
