use crate::error::{Error as CoreError, Result as CoreResult};

use std::iter;

/// The comment line that starts sshepherd's block, worded as decision D3 of
/// `PLAN_win_finish.md` gives it. `ssh` reads a line starting `#` as a
/// comment.
const START_MARKER: &str = "# sshepherd: start of managed block";

/// The comment line that ends sshepherd's block, worded as decision D3 of
/// `PLAN_win_finish.md` gives it.
const END_MARKER: &str = "# sshepherd: end of managed block";

/// The line ending a text gets when it has no `\r\n` of its own, and the one
/// a new file gets.
const LF: &str = "\n";

/// The Windows line ending, which a text keeps when it already uses it.
const CRLF: &str = "\r\n";

/// The character every line ending ends with.
const LINE_FEED: char = '\n';

/// What a marker line may have at either end and still count as the marker.
const SPACE: char = ' ';

/// The byte order mark some Windows editors put at the start of a UTF-8
/// file. It marks the encoding, not the first line, so the block goes after
/// it.
const BYTE_ORDER_MARK: &str = "\u{feff}";

/// The lines sshepherd keeps in a text file such as `~/.ssh/config`, between
/// a start and an end marker comment, so that it can find, replace or add
/// them without touching anything else in the file.
///
/// Every method works on text, and none reads or writes a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedBlock {
    /// The lines between the two markers.
    lines: Vec<String>,
}

impl ManagedBlock {
    /// A block holding `lines` between its markers.
    #[must_use]
    pub const fn new(lines: Vec<String>) -> Self {
        Self { lines }
    }

    /// Every line of the block, markers included, in order, for showing it.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        iter::once(START_MARKER)
            .chain(self.lines.iter().map(String::as_str))
            .chain(iter::once(END_MARKER))
    }

    /// The lines of the block in `text`, markers included, each without its
    /// line ending, or `None` when `text` has no start marker. Only the first
    /// block counts.
    ///
    /// A marker counts only as a whole line, ignoring its line ending and
    /// spaces at either end. A byte order mark at the start of `text` is not
    /// part of its first line, as in [`apply_to`](Self::apply_to).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::ManagedBlockUnterminated`] when `text` has a
    /// start marker and no end marker after it.
    pub fn find(&self, text: &str) -> CoreResult<Option<Vec<String>>> {
        let (_, body) = split_byte_order_mark(text);
        Ok(locate(body)?.map(|(_, lines, _)| lines))
    }

    /// Whether `found`, as [`find`](Self::find) returns it, holds exactly
    /// this block's lines. Line endings play no part, so a block found in a
    /// `\r\n` text can match.
    #[must_use]
    pub fn matches(&self, found: &[String]) -> bool {
        self.lines().eq(found.iter().map(String::as_str))
    }

    /// `text` with this block in it.
    ///
    /// - A text with a block has everything from its start marker to its end
    ///   marker, markers included, replaced in place.
    /// - A text with no block gets the block, then one empty line, before its
    ///   contents. An empty text gets the block alone.
    /// - The block uses `\r\n` when `text` has any, and `\n` otherwise.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::ManagedBlockUnterminated`] when `text` has a
    /// start marker and no end marker after it.
    pub fn apply_to(&self, text: &str) -> CoreResult<String> {
        let (mark, body) = split_byte_order_mark(text);
        let ending = if body.contains(CRLF) { CRLF } else { LF };
        let block = self.lines().collect::<Vec<_>>().join(ending);
        let applied = match locate(body)? {
            Some((before, _, after)) => format!("{before}{block}{after}"),
            None if body.is_empty() => format!("{block}{ending}"),
            None => format!("{block}{ending}{ending}{body}"),
        };
        Ok(format!("{mark}{applied}"))
    }
}

/// Splits `text` into its byte order mark, or nothing when it has none, and
/// the rest of it.
fn split_byte_order_mark(text: &str) -> (&'static str, &str) {
    text.strip_prefix(BYTE_ORDER_MARK)
        .map_or(("", text), |rest| (BYTE_ORDER_MARK, rest))
}

/// Splits `text` around its first block: the text before the start marker's
/// line, the block's lines without their line endings, and the text after the
/// end marker's line, starting with that line's own line ending. `None` when
/// there is no start marker.
fn locate(text: &str) -> CoreResult<Option<(String, Vec<String>, String)>> {
    let mut before = String::new();
    let mut block: Option<Vec<String>> = None;
    let mut pieces = text.split_inclusive(LINE_FEED);
    while let Some(line) = pieces.next() {
        let ending = line_ending(line);
        let content = line.strip_suffix(ending).unwrap_or(line);
        if let Some(lines) = block.as_mut() {
            lines.push(content.to_owned());
            if is_marker(content, END_MARKER) {
                let mut after = ending.to_owned();
                after.extend(pieces);
                return Ok(Some((before, lines.clone(), after)));
            }
        } else if is_marker(content, START_MARKER) {
            block = Some(vec![content.to_owned()]);
        } else {
            before.push_str(line);
        }
    }
    if block.is_some() {
        Err(CoreError::managed_block_unterminated())
    } else {
        Ok(None)
    }
}

/// The line ending `line` ends with: `\r\n`, `\n`, or none for a last line
/// without one.
fn line_ending(line: &str) -> &'static str {
    if line.ends_with(CRLF) {
        CRLF
    } else if line.ends_with(LF) {
        LF
    } else {
        ""
    }
}

/// Whether `content`, a line without its line ending, is `marker`, allowing
/// spaces at either end.
fn is_marker(content: &str, marker: &str) -> bool {
    content.trim_matches(SPACE) == marker
}
