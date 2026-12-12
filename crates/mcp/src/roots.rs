//! The repositories a server may serve: the `--root` flags, then each `--roots-from` file as it
//! reads now, and the selection of one call's repository among them.

mod worktree;

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{Error as OsError, Result as OsResult};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use app::Services;
use app::surface::RootCount;
use git::Git;
use prompts::messages::{
    REPO_REFUSED_NOT_ALLOWED, ROOTS_FILE_HINT, ROOTS_FILE_UNREADABLE, SERVER_NO_ROOTS,
    SERVER_ROOT_REQUIRED,
};
use text::PosixPath;

use crate::failure::Failure;

const BOM: &[u8] = b"\xef\xbb\xbf";

/// A `--roots-from` file: one repository path per line, read again when it changes.
pub struct RootsFile {
    // The path in normal form, which every OS error and call refusal shows, and that path below
    // the start-up directory, where every read goes.
    path: PathBuf,
    opened: PathBuf,
    anchor: Anchor,
    state: Mutex<Listed>,
}

// The roots the file held when last read, and the (mtime_ns, size) it was read at.
struct Listed {
    roots: Vec<PathBuf>,
    key: (i128, u64),
}

/// Why a roots file could not be read at start-up. It displays as the start-up refusal.
#[derive(Debug)]
pub enum RootsFileError {
    /// The stat or the read failed.
    Unreadable {
        /// The path as the command line gave it.
        raw: String,
        /// The text of the operating system's error.
        error: String,
    },
    /// The file is not UTF-8 text.
    NotUtf8 {
        /// The path as the command line gave it.
        raw: String,
        /// The text of the decode error.
        error: String,
    },
}

impl fmt::Display for RootsFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { raw, error } => write!(f, "cannot read roots file {raw}: {error}"),
            Self::NotUtf8 { raw, error } => {
                write!(f, "roots file {raw} is not valid UTF-8: {error}")
            }
        }
    }
}

impl std::error::Error for RootsFileError {}

// Why a read of a roots file failed: the OS error, the decode error, or a line that names no path.
enum ReadError {
    Os(String),
    Decode(String),
    Line(String),
}

// The directories that a written root resolves against: the home of a leading `~`, and the
// start-up directory of a relative path.
#[derive(Clone, Debug)]
pub(crate) struct Anchor {
    home: Option<OsString>,
    cwd: Option<PathBuf>,
}

impl Anchor {
    pub(crate) fn of(services: &Services) -> Anchor {
        Anchor {
            home: services.home.clone(),
            cwd: services.cwd.as_ref().ok().cloned(),
        }
    }
}

impl RootsFile {
    /// Reads the roots file that the command line names as `raw`. A relative file path, and each
    /// line, resolve against the start-up directory of `services`; a line's `~` against its home.
    ///
    /// # Errors
    ///
    /// Returns [`RootsFileError`] when the file cannot be read or is not UTF-8 text.
    pub fn read(raw: &str, services: &Services) -> Result<RootsFile, RootsFileError> {
        let anchor = Anchor::of(services);
        let path = PathBuf::from(PosixPath::parse(raw).render());
        let opened = match &anchor.cwd {
            Some(cwd) if path.is_relative() => cwd.join(&path),
            _ => path.clone(),
        };
        let read = listed(&opened, &path, &anchor).map_err(|error| match error {
            ReadError::Os(error) | ReadError::Line(error) => RootsFileError::Unreadable {
                raw: raw.to_owned(),
                error,
            },
            ReadError::Decode(error) => RootsFileError::NotUtf8 {
                raw: raw.to_owned(),
                error,
            },
        })?;
        Ok(RootsFile {
            path,
            opened,
            anchor,
            state: Mutex::new(read),
        })
    }

    /// Returns the path in normal form: no `.` part, no doubled slash and no trailing slash.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    // The roots as of now: the same list while (mtime_ns, size) holds, else the file read again.
    fn current(&self) -> Result<Vec<PathBuf>, Failure> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let key = stat_key(&self.opened).map_err(|error| self.unreadable(&error))?;
        if key == state.key {
            return Ok(state.roots.clone());
        }
        let read = listed(&self.opened, &self.path, &self.anchor).map_err(|error| match error {
            ReadError::Os(error) | ReadError::Decode(error) => self.refusal(&error),
            ReadError::Line(error) => Failure::Unplanned(error),
        })?;
        *state = read;
        Ok(state.roots.clone())
    }

    fn shown(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    fn unreadable(&self, error: &OsError) -> Failure {
        self.refusal(&io::os_error_text(error, &self.path))
    }

    fn refusal(&self, error: &str) -> Failure {
        Failure::Refused(ROOTS_FILE_UNREADABLE.render((&self.shown(), error)))
    }
}

pub(crate) fn stat_key(path: &Path) -> OsResult<(i128, u64)> {
    let metadata = fs::metadata(path)?;
    let nanos = i128::from(metadata.mtime()) * 1_000_000_000 + i128::from(metadata.mtime_nsec());
    Ok((nanos, metadata.size()))
}

// The stat comes before the read, so a write between the two costs one more read, never a stale
// list. An OS error names the file by `path`, its normal form.
fn listed(opened: &Path, path: &Path, anchor: &Anchor) -> Result<Listed, ReadError> {
    let os = |error: OsError| ReadError::Os(io::os_error_text(&error, path));
    let key = stat_key(opened).map_err(os)?;
    let bytes = fs::read(opened).map_err(os)?;
    let body = bytes.strip_prefix(BOM).unwrap_or(&bytes);
    let text = io::decode_text(body.to_vec())
        .map_err(|error| ReadError::Decode(io::codec_text(body, error)))?;
    let roots = root_lines(&text)
        .into_iter()
        .map(|line| resolved(line, anchor))
        .collect::<Result<Vec<_>, _>>()
        .map_err(ReadError::Line)?;
    Ok(Listed { roots, key })
}

// The lines that name a root: each stripped, with blank and `#` comment lines left out.
fn root_lines(text: &str) -> Vec<&str> {
    text::splitlines(text, false)
        .into_iter()
        .map(text::strip)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

// The absolute form of a root as written: a leading `~` expanded, then resolved.
fn resolved(root: &str, anchor: &Anchor) -> Result<PathBuf, String> {
    let expanded = app::expand_user(Path::new(root), anchor.home.as_deref());
    let absolute = if expanded.is_absolute() {
        expanded
    } else {
        let cwd = anchor
            .cwd
            .as_ref()
            .ok_or("the start-up directory is unknown")?;
        cwd.join(expanded)
    };
    io::resolve(&absolute).map_err(|error| error.to_string())
}

// The allowlist: the roots of the flags, then those of each roots file.
pub(crate) struct Allowlist {
    flags: Vec<PathBuf>,
    files: Vec<RootsFile>,
}

impl Allowlist {
    pub(crate) fn new(flags: Vec<PathBuf>, files: Vec<RootsFile>) -> Allowlist {
        Allowlist { flags, files }
    }

    // The flags, then each file's roots as of now, each root once, in first-seen order.
    pub(crate) fn current(&self) -> Result<Vec<PathBuf>, Failure> {
        let mut roots = self.flags.clone();
        for file in &self.files {
            roots.extend(file.current()?);
        }
        let mut seen = Vec::new();
        roots.retain(|root| {
            let fresh = !seen.contains(root);
            if fresh {
                seen.push(root.clone());
            }
            fresh
        });
        Ok(roots)
    }

    // Several when a call can select a root: two distinct flags, or a roots file, whose lines can
    // change after start-up. The tool list reads it once, so it holds for the server's life.
    pub(crate) fn root_count(&self) -> RootCount {
        let first = self.flags.first();
        let distinct = self.flags.iter().any(|flag| Some(flag) != first);
        if distinct || !self.files.is_empty() {
            RootCount::Several
        } else {
            RootCount::One
        }
    }

    // The roots-file hint that a refusal ends with, or nothing when no roots file is set.
    pub(crate) fn hint(&self) -> Option<String> {
        (!self.files.is_empty())
            .then(|| ROOTS_FILE_HINT.render(&joined(&self.files, RootsFile::shown)))
    }
}

// What a call asks for and what the server knows when it selects the repository.
pub(crate) struct Selection<'a> {
    pub(crate) allowed: &'a [PathBuf],
    pub(crate) requested: Option<&'a str>,
    pub(crate) launch: Option<&'a Path>,
    pub(crate) anchor: &'a Anchor,
    pub(crate) hint: Option<&'a str>,
    pub(crate) git: &'a Git,
}

// The root a call reads, resolved now: the one it names, or the only root, or the one root that
// holds the launch directory. It must be an allowed root, or a named linked worktree inside one.
pub(crate) fn selected(selection: &Selection<'_>) -> Result<PathBuf, Failure> {
    let refused = |message: String| Failure::Refused(hinted(message, selection.hint));
    if selection.allowed.is_empty() {
        return Err(refused(SERVER_NO_ROOTS.to_owned()));
    }
    let Some(requested) = named(selection) else {
        let listing = joined(selection.allowed, shown_path);
        let root = sole_root(selection.allowed, selection.launch)
            .ok_or_else(|| refused(SERVER_ROOT_REQUIRED.render(&listing)))?;
        let resolved = io::resolve(&root).map_err(|error| Failure::Unplanned(error.to_string()))?;
        return authorised(resolved, selection);
    };
    let resolved = resolved(requested, selection.anchor).map_err(Failure::Unplanned)?;
    if !selection.allowed.contains(&resolved)
        && worktree::linked(selection.git, &resolved, selection.allowed)?
    {
        return Ok(resolved);
    }
    authorised(resolved, selection)
}

// The root that the call names, unless it names none or only whitespace.
fn named<'a>(selection: &Selection<'a>) -> Option<&'a str> {
    selection
        .requested
        .filter(|root| !text::strip(root).is_empty())
}

// `resolved` when it is one of the allowed roots, else the refusal of a root that is not allowed.
fn authorised(resolved: PathBuf, selection: &Selection<'_>) -> Result<PathBuf, Failure> {
    if selection.allowed.contains(&resolved) {
        return Ok(resolved);
    }
    Err(unauthorised(selection))
}

// The refusal of a selected root that is not allowed. The reference refuses its only root with no
// hint, and a root that a call names with it.
pub(crate) fn unauthorised(selection: &Selection<'_>) -> Failure {
    let hint = selection
        .hint
        .filter(|_| named(selection).is_some() || selection.allowed.len() > 1);
    Failure::Refused(hinted(not_allowed(selection.allowed), hint))
}

// The refusal of a root that is not allowed: the allowed roots in the reference's path order.
fn not_allowed(allowed: &[PathBuf]) -> String {
    let mut sorted = allowed.to_vec();
    sorted.sort_by_key(|root| components(root));
    sorted.dedup();
    REPO_REFUSED_NOT_ALLOWED.render(&joined(&sorted, shown_path))
}

// The only root, or the one root that holds the launch directory.
fn sole_root(allowed: &[PathBuf], launch: Option<&Path>) -> Option<PathBuf> {
    if let [only] = allowed {
        return Some(only.clone());
    }
    let launch = launch?;
    let mut holding = allowed.iter().filter(|root| launch.starts_with(root));
    match (holding.next(), holding.next()) {
        (Some(root), None) => Some(root.clone()),
        _ => None,
    }
}

fn hinted(message: String, hint: Option<&str>) -> String {
    match hint {
        Some(hint) => format!("{message} {hint}"),
        None => message,
    }
}

fn shown_path(path: &impl AsRef<Path>) -> String {
    path.as_ref().display().to_string()
}

fn joined<T>(items: &[T], show: impl Fn(&T) -> String) -> String {
    let shown: Vec<String> = items.iter().map(show).collect();
    shown.join(", ")
}

// A path's parts split at each "/", the order in which the reference sorts paths.
fn components(path: &Path) -> Vec<String> {
    let text = path.to_string_lossy();
    text.split('/').map(str::to_owned).collect()
}
