//! The repository's own config: the keys that name a program a diff of the working tree can run.

use std::ffi::OsStr;
use std::path::Path;

use crate::{Git, GitOutcome, Limits};

// A clean filter runs when git hashes a stat-dirty file, a textconv driver when it reads one, and
// a diff driver's command when it prints a patch.
const PROGRAM_KEYS: &str = r"^(filter\..*|diff\..*\.textconv|diff\..*\.command)$";
// The scopes of the repository's own files: `.git/config` with its includes, and the worktree's.
const OWN_SCOPES: [&[u8]; 2] = [b"local", b"worktree"];
// `git config --get-regexp` exits 1 when no key matches.
const NO_MATCH: i32 = 1;
const CONFIG: Limits = Limits {
    seconds: 5,
    shown: "5.0",
    cap: 65_536,
};

impl Git {
    /// Returns each key that the repository's own config sets, includes read, and that names a
    /// program `git diff` can run on a file: every `filter.*`, `diff.*.textconv` and
    /// `diff.*.command` key, in git's order. The system and global config are not the
    /// repository's own.
    ///
    /// # Errors
    ///
    /// Returns the note of a git call that gave no answer, or of output that does not parse.
    pub fn local_program_keys(&self, root: &Path) -> Result<Vec<String>, String> {
        let rest = [
            "--show-scope",
            "--name-only",
            "-z",
            "--get-regexp",
            PROGRAM_KEYS,
        ];
        match self.run(root, "config", &rest.map(OsStr::new), CONFIG) {
            GitOutcome::Printed(stdout) => own_keys(&stdout),
            GitOutcome::Failed(failure) if failure.code == NO_MATCH => Ok(Vec::new()),
            GitOutcome::Failed(failure) => Err(failure.to_string()),
            GitOutcome::Capped(_) => {
                Err(format!("git config printed more than {} bytes", CONFIG.cap))
            }
            GitOutcome::Unfinished(unfinished) => Err(unfinished.to_string()),
        }
    }
}

// `--show-scope --name-only -z` prints `scope NUL key NUL` for each key.
fn own_keys(stdout: &[u8]) -> Result<Vec<String>, String> {
    if stdout.is_empty() {
        return Ok(Vec::new());
    }
    let shown = String::from_utf8_lossy(stdout);
    let malformed = || format!("git config printed no scope and key pairs: {shown:?}");
    let body = stdout.strip_suffix(b"\0").ok_or_else(malformed)?;
    let fields: Vec<&[u8]> = body.split(|byte| *byte == 0).collect();
    if !fields.len().is_multiple_of(2) {
        return Err(malformed());
    }
    let pairs = fields.chunks_exact(2);
    let own = pairs.filter(|pair| OWN_SCOPES.contains(&pair[0]));
    Ok(own
        .map(|pair| String::from_utf8_lossy(pair[1]).into_owned())
        .collect())
}

#[cfg(test)]
mod tests;
