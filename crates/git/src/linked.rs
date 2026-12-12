//! The worktrees that a repository lists, and the top level and common git directory of the
//! working tree that holds a directory. Each is one bounded git call.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::toplevel::says_not_a_repository;
use crate::{Git, GitOutcome, Limits};

// A worktree list or a pair of paths is far shorter than the cap.
pub(crate) const LINKED: Limits = Limits {
    seconds: 2,
    shown: "2.0",
    cap: 1_048_576,
};

/// One worktree that `git worktree list --porcelain -z` names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedWorktree {
    /// The absolute path that git stores, not resolved.
    pub path: PathBuf,
    /// Whether git marks the worktree prunable: its folder or its `.git` file is gone.
    pub prunable: bool,
}

/// The top level and the common git directory of one working tree, absolute, as git prints them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitDirs {
    /// The top folder of the working tree.
    pub toplevel: PathBuf,
    /// The git directory that every worktree of the repository shares.
    pub common: PathBuf,
}

impl Git {
    /// Lists the worktrees of the repository that holds `root`, the main worktree first. Returns
    /// `Ok(None)` when no repository holds `root`.
    ///
    /// # Errors
    ///
    /// Returns the note of a git call that fails another way, or that prints a record which the
    /// porcelain format cannot have written.
    pub fn listed_worktrees(&self, root: &Path) -> Result<Option<Vec<ListedWorktree>>, String> {
        let rest = [
            OsStr::new("list"),
            OsStr::new("--porcelain"),
            OsStr::new("-z"),
        ];
        let outcome = self.run(root, "worktree", &rest, LINKED);
        let Some(stdout) = printed("worktree", outcome)? else {
            return Ok(None);
        };
        parse_list(&stdout).map(Some)
    }

    /// Reads the top level and the common git directory of the working tree that holds `dir`.
    /// Returns `Ok(None)` when no repository holds `dir`.
    ///
    /// # Errors
    ///
    /// Returns the note of a git call that fails another way, or that prints other than two
    /// absolute paths.
    pub fn git_dirs(&self, dir: &Path) -> Result<Option<GitDirs>, String> {
        let rest = [
            OsStr::new("--path-format=absolute"),
            OsStr::new("--show-toplevel"),
            OsStr::new("--git-common-dir"),
        ];
        let outcome = self.run(dir, "rev-parse", &rest, LINKED);
        let Some(stdout) = printed("rev-parse", outcome)? else {
            return Ok(None);
        };
        parse_dirs(&stdout).map(Some)
    }
}

// The stdout of a call that exited 0, none when no repository holds its folder, else its note.
fn printed(subcommand: &str, outcome: GitOutcome) -> Result<Option<Vec<u8>>, String> {
    match outcome {
        GitOutcome::Printed(stdout) => Ok(Some(stdout)),
        GitOutcome::Failed(failure) if says_not_a_repository(failure.detail.as_bytes()) => Ok(None),
        GitOutcome::Failed(failure) => Err(failure.to_string()),
        GitOutcome::Capped(_) => Err(format!(
            "git {subcommand} printed more than {} bytes",
            LINKED.cap
        )),
        GitOutcome::Unfinished(unfinished) => Err(unfinished.to_string()),
    }
}

// Each record is NUL-ended fields, `worktree <path>` first, then an empty field. A field that
// comes before the first `worktree` field is not the porcelain format.
fn parse_list(stdout: &[u8]) -> Result<Vec<ListedWorktree>, String> {
    let mut listed: Vec<ListedWorktree> = Vec::new();
    for field in stdout
        .split(|byte| *byte == 0)
        .filter(|field| !field.is_empty())
    {
        if let Some(path) = field.strip_prefix(b"worktree ") {
            listed.push(ListedWorktree {
                path: absolute(path)?,
                prunable: false,
            });
        } else if let Some(last) = listed.last_mut() {
            last.prunable |= field == b"prunable" || field.starts_with(b"prunable ");
        } else {
            let field = String::from_utf8_lossy(field);
            return Err(format!(
                "git worktree list printed {field:?} before any worktree"
            ));
        }
    }
    Ok(listed)
}

fn parse_dirs(stdout: &[u8]) -> Result<GitDirs, String> {
    let body = stdout.strip_suffix(b"\n").unwrap_or(stdout);
    let lines: Vec<&[u8]> = body.split(|byte| *byte == b'\n').collect();
    match lines.as_slice() {
        [toplevel, common] => Ok(GitDirs {
            toplevel: absolute(toplevel)?,
            common: absolute(common)?,
        }),
        _ => Err("git rev-parse did not print exactly two paths".to_owned()),
    }
}

fn absolute(bytes: &[u8]) -> Result<PathBuf, String> {
    let path = PathBuf::from(OsStr::from_bytes(bytes));
    if path.is_absolute() {
        return Ok(path);
    }
    Err(format!(
        "git printed a path that is not absolute: {}",
        path.display()
    ))
}

#[cfg(test)]
mod tests;
