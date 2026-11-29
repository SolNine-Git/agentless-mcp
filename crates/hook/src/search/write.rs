//! The shell writes: the command forms that name a file write, and the folders and source paths
//! a command names. A program that only might write, such as `uv run` or `make`, is left to the
//! Stop scan.

use std::sync::LazyLock;

use regex::Regex;
use text::CodePointString;

use crate::search::shell::{is_operator, operator_words};
use crate::text::lossy;

// A write has many spellings. The redirect form is `redirects`, which needs a lookahead.
const WRITE_FORMS: &str = concat!(
    r"\btee\b",
    r"|\bsed\b[^|;]*?\s-{1,2}i",
    r"|\bperl\b\s+-\w*i",
    r"|\bwrite_text\b|\bwrite_bytes\b|\bwritelines\b|\.write\(",
    r#"|\bopen\s*\([^)]*['"][wax]"#,
    r"|\bpatch\b|\bgit\s+apply\b",
    r"|\b(?:cp|mv|rsync|install|truncate|dd)\s",
    r"|--write\b|--in-place\b",
);
const PATH_TOKEN: &str = r"[\w./~+-]+\.\w+";
// `cd DIR`, `pushd DIR` or `git -C DIR` as a word of its own, with DIR quoted or bare.
const FOLDER_FORMS: &str = concat!(
    r"(?:^|[\s;&|(])(?:(cd|pushd)|git\s+-C)\s+",
    r#"(?:"([^"]*)"|'([^']*)'|([^\s;&|()<>"']+))"#,
);
// The characters that make a shell expand a folder, so that its value is unknown here.
const EXPANDS: [char; 6] = ['$', '`', '*', '?', '[', '{'];
const DEV_NULL: &str = "/dev/null";

static WRITES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(WRITE_FORMS).expect("the write forms compile"));
static PATHS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(PATH_TOKEN).expect("the path token compiles"));
static FOLDERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(FOLDER_FORMS).expect("the folder forms compile"));

// A folder or a source path that a command names.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Named<'c> {
    // The folder of a `cd` or a `pushd`, where the later relative paths of the command start.
    Moved(&'c str),
    // The folder of a `git -C`, which moves only that one git command.
    Folder(&'c str),
    // A tier-1 source path.
    Source(&'c str),
}

// True when the command holds a form that writes a file.
pub(crate) fn writes(command: &str) -> bool {
    redirects(command) || WRITES.is_match(command)
}

// The folders and the tier-1 source paths that the command names, in command order. A folder
// that the shell would expand is left out.
pub(crate) fn named_paths(command: &str) -> Vec<Named<'_>> {
    let folders = FOLDERS.captures_iter(command).filter_map(|found| {
        let folder = (found.get(2).or_else(|| found.get(3)))
            .or_else(|| found.get(4))
            .filter(|folder| known(folder.as_str()))?;
        let named = match found.get(1) {
            Some(_) => Named::Moved(folder.as_str()),
            None => Named::Folder(folder.as_str()),
        };
        Some((folder.start(), named))
    });
    let sources = (PATHS.find_iter(command))
        .filter(|token| checks::pair_language(token.as_str()).is_some())
        .map(|token| (token.start(), Named::Source(token.as_str())));
    let mut named: Vec<(usize, Named<'_>)> = folders.chain(sources).collect();
    named.sort_by_key(|(start, _)| *start);
    named.into_iter().map(|(_, named)| named).collect()
}

fn known(folder: &str) -> bool {
    !folder.is_empty() && !folder.starts_with('-') && !folder.contains(EXPANDS)
}

// A `>` or `>>` outside quotes whose target is no `&` descriptor and no /dev/null. A line that
// does not split into words, such as one that opens a quote, reads every `>` as a redirect.
fn redirects(command: &str) -> bool {
    command
        .lines()
        .any(|line| match operator_words(&CodePointString::from(line)) {
            Some(words) => redirects_in(&words),
            None => any_redirect(line),
        })
}

fn redirects_in(words: &[CodePointString]) -> bool {
    words.iter().enumerate().any(|(at, word)| {
        let run = lossy(word);
        let Some(last) = run.rfind('>') else {
            return false;
        };
        let descriptor = run[last + 1..].starts_with('&');
        let target = words.get(at + 1).filter(|target| !is_operator(target));
        is_operator(word) && !descriptor && target.is_some_and(|target| file_target(&lossy(target)))
    })
}

// Both lengths are tried, as a backtracking match would.
fn any_redirect(line: &str) -> bool {
    line.match_indices('>').any(|(at, _)| {
        let single = &line[at + 1..];
        let double = single.strip_prefix('>');
        [Some(single), double].into_iter().flatten().any(has_target)
    })
}

fn has_target(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.chars().next().is_some_and(|first| first != '&') && file_target(rest)
}

fn file_target(rest: &str) -> bool {
    !rest.starts_with(DEV_NULL)
}

#[cfg(test)]
mod tests;
