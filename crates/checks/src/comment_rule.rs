//! The rule names that a `comment_delta` finding carries in its [`CommentKey`](crate::CommentKey).

/// A lint suppression.
pub const SUPPRESS: &str = "suppress";
/// A banner comment.
pub const BANNER: &str = "banner";
/// A comment run or a block comment over 2 lines.
pub const RUN: &str = "run";
/// A doc on an item that the doc rules hold private.
pub const PRIVATE_DOC: &str = "private-doc";
/// A doc section or tag that the doc rules forbid.
pub const SECTION: &str = "section";
