//! GPUI tests for the Git card of the Properties window: the branch and the remotes of a
//! repository's folder, and a remote's web page opened with a click.

use super::properties_window::{click, info, props, ready};
use super::*;

const CONFIG: &str = "[remote \"origin\"]\n\turl = https://github.com/owner/repo.git\n\
    [remote \"ssh\"]\n\turl = git@github.com:owner/repo.git\n\
    [remote \"disk\"]\n\turl = D:/mirrors/repo.git\n\
    [remote \"token\"]\n\turl = https://me:secret@example.org/team/repo.git\n\
    [branch \"main\"]\n\tremote = origin\n\tmerge = refs/heads/main\n";

fn repo_fs() -> Arc<FakeFs> {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\w", vec![dir("repo"), dir("plain")]);
    fs.insert_dir(r"C:\w\repo", vec![dir(".git"), file("readme.md", 10)]);
    fs.insert_dir(
        r"C:\w\repo\.git",
        vec![file("HEAD", 20), file("config", 200)],
    );
    fs.insert_dir(r"C:\w\plain", vec![file("notes.txt", 10)]);
    fs.set_content(r"C:\w\repo\.git\HEAD", b"ref: refs/heads/main\n".to_vec());
    fs.set_content(r"C:\w\repo\.git\config", CONFIG.as_bytes().to_vec());
    fs
}

fn opened(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| crate::workspace::update_page::opened_urls_for_test(cx))
}

/// A repository's folder says its branch, the branch it follows and its remotes. A remote with a
/// web address opens its page with a click; an ssh address and one on a disk are text. A web
/// address is shown, and opened, without the user name and password saved in it.
#[gpui::test]
fn a_repository_shows_its_branch_and_remotes(cx: &mut TestAppContext) {
    let fs = repo_fs();
    let shell = Arc::new(FakeShell::default());
    let (view, cx) = props(cx, &fs, &shell, &[(r"C:\w\repo", true)]);
    ready(cx, &view);

    assert_eq!(info(cx, "Branch").as_deref(), Some("main"));
    assert_eq!(info(cx, "Upstream").as_deref(), Some("origin/main"));
    let screen = super::properties_window::read(cx);
    let labelled = |role: &str| -> Vec<String> {
        screen
            .with_role(role)
            .filter_map(|n| n.label().strip_prefix("Remote, ").map(str::to_owned))
            .collect()
    };
    assert_eq!(
        labelled("Button"),
        [
            "https://github.com/owner/repo.git",
            "https://example.org/team/repo.git"
        ],
        "web addresses are links"
    );
    assert_eq!(
        labelled("Label"),
        ["git@github.com:owner/repo.git", "D:/mirrors/repo.git"],
        "an ssh address and a disk are text"
    );

    for remote in [
        "props-git-remote-0",
        "props-git-remote-1",
        "props-git-remote-2",
        "props-git-remote-3",
    ] {
        click(cx, remote);
    }
    assert_eq!(
        opened(cx),
        [
            "https://github.com/owner/repo",
            "https://example.org/team/repo"
        ]
    );
}

/// A folder that is no repository has no Git card; a repository without remotes says so.
#[gpui::test]
fn only_repositories_get_the_git_card(cx: &mut TestAppContext) {
    let fs = repo_fs();
    let shell = Arc::new(FakeShell::default());
    {
        let (view, cx) = props(cx, &fs, &shell, &[(r"C:\w\plain", true)]);
        ready(cx, &view);
        assert_eq!(info(cx, "Branch"), None);
        assert_eq!(info(cx, "Remote"), None);
    }
    fs.set_content(
        r"C:\w\repo\.git\config",
        b"[core]\n\tbare = false\n".to_vec(),
    );
    fs.set_content(
        r"C:\w\repo\.git\HEAD",
        b"0123456789abcdef0123456789abcdef01234567\n".to_vec(),
    );
    let (view, cx) = props(cx, &fs, &shell, &[(r"C:\w\repo", true)]);
    ready(cx, &view);
    assert_eq!(info(cx, "Branch").as_deref(), Some("Detached at 0123456"));
    assert_eq!(info(cx, "Upstream"), None);
    assert_eq!(info(cx, "Remote").as_deref(), Some("None"));
}
