//! The repository roots that a scan covers: those of a shell command, less the ignored ones.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use app::Services;

use crate::repository::{self, NoRoot};
use crate::search::write::{Named, named_paths};

// The bound of the retired Python scan: a command that names more roots scans the first six.
const MAX_ROOTS: usize = 6;

// The roots, and the first reason that git could not name the root of a folder.
pub(crate) struct Found {
    pub(crate) roots: Vec<PathBuf>,
    pub(crate) error: Option<String>,
}

// The roots of the working folder and of each folder and source path that the command names, at
// most six.
pub(crate) fn of_command(
    services: &Services,
    home: Option<&OsStr>,
    cwd: &Path,
    command: &str,
) -> Found {
    let starts = std::iter::once(Some(cwd.to_path_buf())).chain(named_folders(home, cwd, command));
    let mut found = Found {
        roots: Vec::new(),
        error: None,
    };
    for start in starts.flatten() {
        match repository::root_of(services, &start) {
            Ok(root) if !found.roots.contains(&root) => found.roots.push(root),
            Ok(_) | Err(NoRoot::Outside) => {}
            Err(no_root) => found.error = found.error.take().or(no_root.cause()),
        }
        if found.roots.len() == MAX_ROOTS {
            break;
        }
    }
    found
}

// The nearest existing folder of each path that the command names, in order. A relative path
// after a `cd` or a `pushd` starts from its folder.
fn named_folders(home: Option<&OsStr>, cwd: &Path, command: &str) -> Vec<Option<PathBuf>> {
    let mut here = cwd.to_path_buf();
    let mut folders = Vec::new();
    for named in named_paths(command) {
        let folder = match named {
            Named::Moved(path) => {
                here = here.join(app::expand_user(Path::new(path), home));
                Some(here.clone())
            }
            Named::Folder(path) => Some(here.join(app::expand_user(Path::new(path), home))),
            Named::Source(token) => {
                let path = here.join(app::expand_user(Path::new(token), home));
                path.parent().map(Path::to_path_buf)
            }
        };
        folders.push(folder.and_then(existing));
    }
    folders
}

// The folder, or the nearest folder above it that exists.
fn existing(mut folder: PathBuf) -> Option<PathBuf> {
    while !folder.is_dir() {
        folder = folder.parent()?.to_path_buf();
    }
    Some(folder)
}

// The roots that the setting lists: absolute paths, `:`-separated, `~` expanded, resolved.
pub(crate) fn ignored(setting: Option<&OsStr>, home: Option<&OsStr>) -> Vec<PathBuf> {
    let listed = setting.map(std::env::split_paths).into_iter().flatten();
    (listed.filter(|entry| !entry.as_os_str().is_empty()))
        .map(|entry| app::expand_user(&entry, home))
        .filter(|entry| entry.is_absolute())
        .map(|entry| io::resolve(&entry).unwrap_or(entry))
        .collect()
}

#[cfg(test)]
mod tests;
