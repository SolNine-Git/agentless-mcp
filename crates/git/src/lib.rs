//! The git reads the tool makes: a hardened bounded runner, the repository snapshot, the change
//! listing parsers, the repository walk, the history of a line span, and commit churn.

mod changes;
mod churn;
mod config;
mod history;
mod last_commit;
mod linked;
mod run;
mod snapshot;
mod toplevel;
mod tracked;
mod tree;
mod walk;
mod worktree;

#[cfg(test)]
mod recipe;
#[cfg(test)]
mod testing;

pub use changes::{
    BINARY_PROBE_BYTES, COMPARED_STATUSES, Change, MAX_BLOB_OUTPUT_BYTES, MAX_COMMIT_OUTPUT_BYTES,
    MAX_LISTING_BYTES, Malformed, Side, Submodules, looks_binary, parse_changes, parse_commit,
    parse_untracked,
};
pub use churn::{CHURN_WINDOW_DAYS, Churn};
pub use history::{
    Commit, CommitId, HistoryFailure, LineRange, MAX_HISTORY_OUTPUT_BYTES, SpanLog, SpanLogError,
    SpanQuery,
};
pub use last_commit::LastCommit;
pub use linked::{GitDirs, ListedWorktree};
pub use run::{Failure, Git, GitOutcome, Unfinished};
pub use snapshot::{SHORT_SHA_LENGTH, Snapshot};
pub use toplevel::Toplevel;
pub use tracked::TrackedError;
pub use walk::{RepoFile, Walk, WalkError, WalkWarning};
pub use worktree::{
    CleanupNote, MAX_GIT_OUTPUT_BYTES, NO_REPO_CODE, PinError, RunGitError, WORKTREE_DIR, Worktree,
    WorktreeError, WorktreeFailure,
};

use run::Limits;
