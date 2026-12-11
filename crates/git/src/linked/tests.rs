use std::path::{Path, PathBuf};

use super::{parse_dirs, parse_list};
use crate::testing::Scratch;
use crate::{GitDirs, ListedWorktree};

fn resolved(path: &Path) -> PathBuf {
    io::resolve(path).expect("a resolvable path")
}

// A repository `repo` with one commit, and a detached linked worktree of it at `repo/wt`.
fn with_worktree(scratch: &Scratch) -> (PathBuf, PathBuf) {
    let root = scratch.repo("repo", &[("a.py", "x = 1\n")]);
    let worktree = root.join("wt");
    let target = worktree.to_str().expect("a UTF-8 scratch path");
    scratch.run_git(&root, &["worktree", "add", "--quiet", "--detach", target]);
    (root, worktree)
}

fn paths(listed: &[ListedWorktree]) -> Vec<(PathBuf, bool)> {
    listed
        .iter()
        .map(|entry| (resolved(&entry.path), entry.prunable))
        .collect()
}

#[test]
fn a_repository_lists_its_main_worktree_first_then_each_linked_one() {
    let scratch = Scratch::new();
    let (root, worktree) = with_worktree(&scratch);
    for asked in [&root, &worktree] {
        let listed = scratch.git().listed_worktrees(asked).expect("a list");
        let listed = listed.expect("a repository");
        let want = [(resolved(&root), false), (resolved(&worktree), false)];
        assert_eq!(paths(&listed), want, "{asked:?}");
    }
}

#[test]
fn a_worktree_whose_folder_is_gone_is_listed_as_prunable() {
    let scratch = Scratch::new();
    let (root, worktree) = with_worktree(&scratch);
    let kept = resolved(&worktree);
    io::remove_tree(&worktree).expect("a removed worktree");
    let listed = scratch.git().listed_worktrees(&root).expect("a list");
    let listed = listed.expect("a repository");
    assert_eq!(paths(&listed), [(resolved(&root), false), (kept, true)]);
}

#[test]
fn a_folder_outside_every_repository_has_no_list_and_no_git_dirs() {
    let scratch = Scratch::new();
    let plain = scratch.create_dir("plain");
    assert_eq!(scratch.git().listed_worktrees(&plain), Ok(None));
    assert_eq!(scratch.git().git_dirs(&plain), Ok(None));
}

#[test]
fn a_linked_worktree_is_its_own_top_level_and_shares_the_common_git_directory() {
    let scratch = Scratch::new();
    let (root, worktree) = with_worktree(&scratch);
    for (dir, toplevel) in [(&root, &root), (&worktree, &worktree)] {
        let dirs = scratch.git().git_dirs(dir).expect("git dirs");
        let dirs = dirs.expect("a repository");
        let got = (resolved(&dirs.toplevel), resolved(&dirs.common));
        assert_eq!(got, (resolved(toplevel), resolved(&root.join(".git"))));
    }
}

#[test]
fn porcelain_records_parse_to_entries_and_a_field_before_any_worktree_is_an_error() {
    let worktree = b"worktree /r\0HEAD 0123\0detached\0\0worktree /r/wt\0locked\0prunable x\0\0";
    let listed = parse_list(worktree).expect("a list");
    let want = [
        ListedWorktree {
            path: PathBuf::from("/r"),
            prunable: false,
        },
        ListedWorktree {
            path: PathBuf::from("/r/wt"),
            prunable: true,
        },
    ];
    assert_eq!(listed, want);
    let early = parse_list(b"HEAD 0123\0worktree /r\0\0");
    assert_eq!(
        early,
        Err("git worktree list printed \"HEAD 0123\" before any worktree".to_owned())
    );
    let relative = parse_list(b"worktree r\0\0");
    assert_eq!(
        relative,
        Err("git printed a path that is not absolute: r".to_owned())
    );
}

#[test]
fn rev_parse_output_is_two_absolute_paths() {
    let dirs = parse_dirs(b"/r/wt\n/r/.git\n").expect("two paths");
    let want = GitDirs {
        toplevel: PathBuf::from("/r/wt"),
        common: PathBuf::from("/r/.git"),
    };
    assert_eq!(dirs, want);
    let not_two = Err("git rev-parse did not print exactly two paths".to_owned());
    assert_eq!(parse_dirs(b"/r/wt\n"), not_two);
    assert_eq!(parse_dirs(b"/r/w\nt\n/r/.git\n"), not_two);
}
