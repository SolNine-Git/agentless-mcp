//! A linked git worktree of a listed root, served as a root of its own. It lies inside the root's
//! folder, the root's repository lists it as a live worktree, and git in it reads that repository.
//! The root's list holds the link back, so a `.git` file planted in another folder is not enough.

use std::path::{Path, PathBuf};

use git::{Git, GitDirs};

use crate::failure::Failure;

// Whether `request`, resolved and not itself a listed root, is a linked worktree of a listed root
// whose folder holds it.
pub(super) fn linked(git: &Git, request: &Path, allowed: &[PathBuf]) -> Result<bool, Failure> {
    if !request.is_dir() {
        return Ok(false);
    }
    for root in allowed.iter().filter(|root| request.starts_with(root)) {
        if worktree_of(git, root, request)? {
            return Ok(true);
        }
    }
    Ok(false)
}

// Whether `root`'s repository lists `request` as a live worktree, and git in `request` names
// `request` as its top level and `root`'s common git directory as its own.
fn worktree_of(git: &Git, root: &Path, request: &Path) -> Result<bool, Failure> {
    let failed = |note: String| {
        let (request, root) = (request.display(), root.display());
        Failure::Unplanned(format!("worktree check of {request} in {root}: {note}"))
    };
    let Some(listed) = git.listed_worktrees(root).map_err(&failed)? else {
        return Ok(false);
    };
    let mut live = Vec::new();
    for entry in listed.iter().filter(|entry| !entry.prunable) {
        live.push(io::resolve(&entry.path).map_err(|error| failed(error.to_string()))?);
    }
    if !live.iter().any(|path| path == request) {
        return Ok(false);
    }
    let (Some(own), Some(theirs)) = (
        git.git_dirs(root).map_err(&failed)?,
        git.git_dirs(request).map_err(&failed)?,
    ) else {
        return Ok(false);
    };
    let (own, theirs) = (
        resolved(&own).map_err(&failed)?,
        resolved(&theirs).map_err(&failed)?,
    );
    Ok(theirs.toplevel == request && theirs.common == own.common)
}

fn resolved(dirs: &GitDirs) -> Result<GitDirs, String> {
    let resolve = |path: &Path| io::resolve(path).map_err(|error| error.to_string());
    Ok(GitDirs {
        toplevel: resolve(&dirs.toplevel)?,
        common: resolve(&dirs.common)?,
    })
}
