//! Pure patch parsing, line diffs, word diffs and alignment.

use std::collections::HashMap;
use std::ops::Range;

use super::types::ChangeStatus;

/// Changed spans longer than this on either side show as removed and re-added lines.
pub const MAX_DIFF_LINES: usize = 5000;
/// Most similarity checks when pairing removed and added lines, and most token pairs in a word diff.
pub const MAX_ALIGNMENT_COMPARISONS: usize = 4096;
/// Lines longer than this skip word diffs and highlighting.
pub const MAX_DIFF_LINE_LENGTH: usize = 1000;
/// Myers work units before [`compute_file_diff`] gives up and shows a coarse diff.
const LINE_DIFF_BUDGET: f64 = 8_000_000.0;

const EQUAL: u8 = 0;
const DELETE: u8 = 1;
const INSERT: u8 = 2;

/// What a diff line does to the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffLineType {
    Context,
    Add,
    Del,
}

/// One line of a hunk, with its line numbers on each side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: DiffLineType,
    pub text: String,
    /// 1-based line number before the change; `None` for added lines.
    pub old_number: Option<usize>,
    /// 1-based line number after the change; `None` for removed lines.
    pub new_number: Option<usize>,
    /// The file ends on this line without a newline.
    pub no_newline: bool,
}

/// A run of changed lines and their context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffHunk {
    pub old_start: usize,
    pub old_lines: usize,
    pub new_start: usize,
    pub new_lines: usize,
    /// The text after the second `@@`, often the enclosing function.
    pub heading: String,
    pub lines: Vec<DiffLine>,
}

/// One file's parsed or computed diff.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedFileDiff {
    /// The path before the change; `None` when the file was added.
    pub old_path: Option<String>,
    /// The path after the change; `None` when the file was deleted.
    pub new_path: Option<String>,
    pub path: String,
    pub status: ChangeStatus,
    pub old_mode: Option<String>,
    pub new_mode: Option<String>,
    pub binary: bool,
    pub hunks: Vec<DiffHunk>,
    pub additions: u32,
    pub deletions: u32,
    /// The span was too large to diff exactly and shows as removed and re-added lines.
    pub approximate: bool,
}

/// A `[start, end)` range of UTF-16 offsets in a line.
pub type DiffRange = Range<usize>;

/// The changed words of a removed line and the added line paired with it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WordDiffRanges {
    pub old_ranges: Vec<DiffRange>,
    pub new_ranges: Vec<DiffRange>,
}

/// Reads a unified diff: `git diff` output or a plain `---`/`+++` diff.
///
/// Text that is not a diff is skipped, so a patch with no files returns an empty list.
pub fn parse_unified_patch(patch: &str) -> Vec<ParsedFileDiff> {
    let mut parser = Parser::default();
    for raw in patch.split('\n') {
        parser.line(raw);
    }
    if let Some(file) = parser.file.take() {
        parser.files.push(settle_file(file));
    }
    parser.files
}

/// Writes one parsed or computed file diff back out as a `git diff` patch.
pub fn format_unified_patch(diff: &ParsedFileDiff) -> String {
    let before = diff.old_path.as_deref().unwrap_or(&diff.path);
    let after = diff.new_path.as_deref().unwrap_or(&diff.path);
    let mut out = vec![format!("diff --git a/{before} b/{after}")];
    if diff.status == ChangeStatus::Added {
        out.push(format!("new file mode {}", diff.new_mode.as_deref().unwrap_or("100644")));
    } else if diff.status == ChangeStatus::Deleted {
        out.push(format!("deleted file mode {}", diff.old_mode.as_deref().unwrap_or("100644")));
    } else if let (Some(old), Some(new)) = (diff.old_mode.as_deref(), diff.new_mode.as_deref()) {
        if old != new {
            out.push(format!("old mode {old}"));
            out.push(format!("new mode {new}"));
        }
    }
    if diff.status == ChangeStatus::Renamed {
        out.push(format!("rename from {before}"));
        out.push(format!("rename to {after}"));
    }
    let old_name = if diff.old_path.is_none() { "/dev/null".to_owned() } else { format!("a/{before}") };
    let new_name = if diff.new_path.is_none() { "/dev/null".to_owned() } else { format!("b/{after}") };
    if diff.binary {
        out.push(format!("Binary files {old_name} and {new_name} differ"));
    } else if !diff.hunks.is_empty() {
        out.push(format!("--- {old_name}"));
        out.push(format!("+++ {new_name}"));
        for hunk in &diff.hunks {
            out.push(hunk_header(hunk));
            for line in &hunk.lines {
                let sign = match line.kind {
                    DiffLineType::Add => '+',
                    DiffLineType::Del => '-',
                    DiffLineType::Context => ' ',
                };
                out.push(format!("{sign}{}", line.text));
                if line.no_newline {
                    out.push("\\ No newline at end of file".to_owned());
                }
            }
        }
    }
    out.join("\n") + "\n"
}

/// Lines of a file's full text, without the empty line a final newline adds.
pub fn diff_source_lines(text: &str) -> Vec<String> {
    split_text(text).0
}

/// Line diff of two texts, grouped into hunks like `git diff`.
///
/// A changed span over [`MAX_DIFF_LINES`] lines on either side, or one that takes too long, shows as
/// removed and re-added lines with `approximate: true`.
pub fn compute_file_diff(old_text: &str, new_text: &str, context_lines: usize) -> ParsedFileDiff {
    let a = split_text(old_text);
    let b = split_text(new_text);
    let mut ids: HashMap<&str, i32> = HashMap::new();
    let mut next_id = 1i32;
    let left = to_ids(&a.0, a.1, &mut ids, &mut next_id);
    let right = to_ids(&b.0, b.1, &mut ids, &mut next_id);
    let mut start = 0usize;
    while start < left.len() && start < right.len() && left[start] == right[start] {
        start += 1;
    }
    let mut end_a = left.len();
    let mut end_b = right.len();
    while end_a > start && end_b > start && left[end_a - 1] == right[end_b - 1] {
        end_a -= 1;
        end_b -= 1;
    }
    let middle = if end_a - start <= MAX_DIFF_LINES && end_b - start <= MAX_DIFF_LINES {
        diff_sequences(&left[start..end_a], &right[start..end_b], LINE_DIFF_BUDGET)
    } else {
        None
    };
    let middle_len = middle.as_ref().map_or(end_a - start + end_b - start, Vec::len);
    let mut ops = vec![EQUAL; start + (left.len() - end_a) + middle_len];
    let mut at = start;
    if let Some(middle) = &middle {
        ops[at..at + middle.len()].copy_from_slice(middle);
    } else {
        ops[at..at + end_a - start].fill(DELETE);
        at += end_a - start;
        ops[at..at + end_b - start].fill(INSERT);
    }
    let (hunks, additions, deletions) = build_hunks(&ops, &a.0, &b.0, a.1, b.1, context_lines);
    ParsedFileDiff {
        old_path: None,
        new_path: None,
        path: String::new(),
        status: ChangeStatus::Modified,
        old_mode: None,
        new_mode: None,
        binary: false,
        hunks,
        additions,
        deletions,
        approximate: middle.is_none(),
    }
}

/// Which words changed between a removed line and the added line paired with it.
///
/// Lines over [`MAX_DIFF_LINE_LENGTH`] get no ranges. When the changed middle has over
/// [`MAX_ALIGNMENT_COMPARISONS`] token pairs, the whole middle is one range.
pub fn compute_word_diff_ranges(old_line: &str, new_line: &str) -> WordDiffRanges {
    if old_line == new_line || js_len(old_line) > MAX_DIFF_LINE_LENGTH || js_len(new_line) > MAX_DIFF_LINE_LENGTH {
        return WordDiffRanges::default();
    }
    let a = tokenize(old_line);
    let b = tokenize(new_line);
    let mut start = 0usize;
    while start < a.len() && start < b.len() && a[start] == b[start] {
        start += 1;
    }
    let mut end_a = a.len();
    let mut end_b = b.len();
    while end_a > start && end_b > start && a[end_a - 1] == b[end_b - 1] {
        end_a -= 1;
        end_b -= 1;
    }
    let offsets_a = token_offsets(&a);
    let offsets_b = token_offsets(&b);
    if (end_a - start) * (end_b - start) > MAX_ALIGNMENT_COMPARISONS {
        return WordDiffRanges {
            old_ranges: token_span(&offsets_a, start, end_a),
            new_ranges: token_span(&offsets_b, start, end_b),
        };
    }
    let mut ids: HashMap<&str, i32> = HashMap::new();
    let mut next_id = 0i32;
    let left = token_ids(&a[start..end_a], &mut ids, &mut next_id);
    let right = token_ids(&b[start..end_b], &mut ids, &mut next_id);
    let ops = diff_sequences(&left, &right, f64::INFINITY).unwrap_or_default();
    let mut old_ranges = Vec::new();
    let mut new_ranges = Vec::new();
    let mut i = start;
    let mut j = start;
    for op in ops {
        if op == EQUAL {
            i += 1;
            j += 1;
        } else if op == DELETE {
            old_ranges.push(offsets_a[i]..offsets_a[i + 1]);
            i += 1;
        } else {
            new_ranges.push(offsets_b[j]..offsets_b[j + 1]);
            j += 1;
        }
    }
    WordDiffRanges { old_ranges: merge_ranges(old_ranges, old_line), new_ranges: merge_ranges(new_ranges, new_line) }
}

/// Pairs removed and added lines of one change block for side-by-side rows and word diffs.
///
/// Equal counts pair in order. Otherwise each line of the shorter side goes to its most similar
/// line on the longer side, keeping order, unless that takes over [`MAX_ALIGNMENT_COMPARISONS`]
/// comparisons. Returns `[removed index, added index]` rows; `None` is an empty cell.
pub fn align_change_block<R: AsRef<str>, A: AsRef<str>>(
    removed: &[R],
    added: &[A],
) -> Vec<(Option<usize>, Option<usize>)> {
    let m = removed.len();
    let n = added.len();
    let fewer = m.min(n);
    let surplus = m.abs_diff(n);
    if m == n || fewer == 0 || fewer * (surplus + 1) > MAX_ALIGNMENT_COMPARISONS {
        return (0..m.max(n)).map(|i| ((i < m).then_some(i), (i < n).then_some(i))).collect();
    }
    let removed_shorter = m < n;
    let short: Vec<&str> = if removed_shorter {
        removed.iter().map(AsRef::as_ref).collect()
    } else {
        added.iter().map(AsRef::as_ref).collect()
    };
    let long: Vec<&str> = if removed_shorter {
        added.iter().map(AsRef::as_ref).collect()
    } else {
        removed.iter().map(AsRef::as_ref).collect()
    };
    let width = surplus + 1;
    let mut score = vec![0.0f64; fewer * width];
    let mut from = vec![0i32; fewer * width];
    for i in 0..fewer {
        let mut best = f64::NEG_INFINITY;
        let mut best_j = 0usize;
        for j in 0..width {
            if i > 0 && score[(i - 1) * width + j] > best {
                best = score[(i - 1) * width + j];
                best_j = j;
            }
            score[i * width + j] = (if i > 0 { best } else { 0.0 }) + similarity(short[i], long[i + j]) as f64;
            from[i * width + j] = best_j as i32;
        }
    }
    let mut j = 0usize;
    for k in 1..width {
        if score[(fewer - 1) * width + k] > score[(fewer - 1) * width + j] {
            j = k;
        }
    }
    let mut shifts = vec![0usize; fewer];
    for i in (0..fewer).rev() {
        shifts[i] = j;
        j = from[i * width + j] as usize;
    }
    let single = |index: usize| if removed_shorter { (None, Some(index)) } else { (Some(index), None) };
    let mut rows = Vec::new();
    let mut next = 0usize;
    for i in 0..fewer {
        let target = i + shifts[i];
        while next < target {
            rows.push(single(next));
            next += 1;
        }
        rows.push(if removed_shorter { (Some(i), Some(next)) } else { (Some(next), Some(i)) });
        next += 1;
    }
    while next < long.len() {
        rows.push(single(next));
        next += 1;
    }
    rows
}

pub(crate) fn hunk_header(hunk: &DiffHunk) -> String {
    let heading = if hunk.heading.is_empty() { String::new() } else { format!(" {}", hunk.heading) };
    format!("@@ -{},{} +{},{} @@{heading}", hunk.old_start, hunk.old_lines, hunk.new_start, hunk.new_lines)
}

/// Maps a UTF-16 offset to the byte offset where that character starts.
pub(crate) fn utf16_to_byte(text: &str, unit: usize) -> usize {
    let mut units = 0usize;
    for (byte, ch) in text.char_indices() {
        if units >= unit {
            return byte;
        }
        units += ch.len_utf16();
    }
    text.len()
}

/// Splits text into lines and says whether the last line has no newline.
pub(crate) fn split_text(text: &str) -> (Vec<String>, bool) {
    if text.is_empty() {
        return (Vec::new(), false);
    }
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let missing_newline = lines.last().is_some_and(|line| !line.is_empty());
    if !missing_newline {
        lines.pop();
    }
    (lines, missing_newline)
}

struct Parser {
    files: Vec<ParsedFileDiff>,
    file: Option<FileDraft>,
    hunk: Option<usize>,
    last: Option<(usize, usize)>,
    old_left: usize,
    new_left: usize,
    old_number: usize,
    new_number: usize,
}

impl Default for Parser {
    fn default() -> Parser {
        Parser {
            files: Vec::new(),
            file: None,
            hunk: None,
            last: None,
            old_left: 0,
            new_left: 0,
            old_number: 0,
            new_number: 0,
        }
    }
}

struct FileDraft {
    old_path: Option<String>,
    new_path: Option<String>,
    old_mode: Option<String>,
    new_mode: Option<String>,
    binary: bool,
    hunks: Vec<DiffHunk>,
    additions: u32,
    deletions: u32,
    added: bool,
    deleted: bool,
    renamed: bool,
    copied: bool,
    saw_old: bool,
}

impl Parser {
    fn start(&mut self, old_path: Option<String>, new_path: Option<String>) {
        if let Some(file) = self.file.take() {
            self.files.push(settle_file(file));
        }
        self.hunk = None;
        self.last = None;
        self.file = Some(draft_file(old_path, new_path));
    }

    fn push(&mut self, line: DiffLine) {
        if let (Some(file), Some(hunk)) = (self.file.as_mut(), self.hunk) {
            file.hunks[hunk].lines.push(line);
            self.last = Some((hunk, file.hunks[hunk].lines.len() - 1));
        }
    }

    fn line(&mut self, raw: &str) {
        if self.hunk.is_some() && self.file.is_some() && (self.old_left > 0 || self.new_left > 0) {
            let sign = raw.chars().next();
            if sign == Some('+') && self.new_left > 0 {
                let text = raw.get(1..).unwrap_or("").to_owned();
                self.push(DiffLine {
                    kind: DiffLineType::Add,
                    text,
                    old_number: None,
                    new_number: Some(self.new_number),
                    no_newline: false,
                });
                self.new_number += 1;
                self.new_left -= 1;
                if let Some(file) = self.file.as_mut() {
                    file.additions += 1;
                }
                return;
            }
            if sign == Some('-') && self.old_left > 0 {
                let text = raw.get(1..).unwrap_or("").to_owned();
                self.push(DiffLine {
                    kind: DiffLineType::Del,
                    text,
                    old_number: Some(self.old_number),
                    new_number: None,
                    no_newline: false,
                });
                self.old_number += 1;
                self.old_left -= 1;
                if let Some(file) = self.file.as_mut() {
                    file.deletions += 1;
                }
                return;
            }
            // Some tools strip the space from empty context lines.
            if (sign == Some(' ') || raw.is_empty()) && self.old_left > 0 && self.new_left > 0 {
                let text = raw.get(1..).unwrap_or("").to_owned();
                self.push(DiffLine {
                    kind: DiffLineType::Context,
                    text,
                    old_number: Some(self.old_number),
                    new_number: Some(self.new_number),
                    no_newline: false,
                });
                self.old_number += 1;
                self.new_number += 1;
                self.old_left -= 1;
                self.new_left -= 1;
                return;
            }
            if sign != Some('\\') {
                // A hunk shorter than its header said: read the line as a header.
                self.hunk = None;
                self.old_left = 0;
                self.new_left = 0;
            }
        }

        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.starts_with('\\') {
            if let (Some((hunk, at)), Some(file)) = (self.last, self.file.as_mut()) {
                file.hunks[hunk].lines[at].no_newline = true;
            }
            return;
        }
        if let Some(rest) = line.strip_prefix("diff --git ") {
            let (before, after) = git_header_paths(rest);
            self.start(strip_prefix(&before), strip_prefix(&after));
            return;
        }
        if line.starts_with("@@ ") {
            if let Some((old_start, old_lines, new_start, new_lines, heading)) = parse_hunk_header(line) {
                if self.file.is_none() {
                    self.start(Some(String::new()), Some(String::new()));
                }
                if let Some(file) = self.file.as_mut() {
                    file.hunks.push(DiffHunk {
                        old_start,
                        old_lines,
                        new_start,
                        new_lines,
                        heading,
                        lines: Vec::new(),
                    });
                    self.hunk = Some(file.hunks.len() - 1);
                }
                self.last = None;
                self.old_number = old_start;
                self.new_number = new_start;
                self.old_left = old_lines;
                self.new_left = new_lines;
            }
            return;
        }
        if let Some(rest) = line.strip_prefix("--- ") {
            // In a plain diff, `---` after a file's hunks starts the next file.
            let reuse = self.file.as_ref().is_some_and(|file| !file.saw_old && file.hunks.is_empty());
            if !reuse {
                self.start(None, None);
            }
            if let Some(file) = self.file.as_mut() {
                file.old_path = header_path(rest);
                file.saw_old = true;
                if file.old_path.is_none() {
                    file.added = true;
                }
            }
            return;
        }
        if let Some(rest) = line.strip_prefix("+++ ") {
            if self.file.is_none() {
                self.start(None, None);
            }
            if let Some(file) = self.file.as_mut() {
                file.new_path = header_path(rest);
                if file.new_path.is_none() {
                    file.deleted = true;
                }
            }
            return;
        }
        let Some(file) = self.file.as_mut() else {
            return;
        };
        if !file.hunks.is_empty() {
            return;
        }
        if let Some(rest) = line.strip_prefix("new file mode ") {
            file.added = true;
            file.new_mode = Some(trim_js(rest).to_owned());
        } else if let Some(rest) = line.strip_prefix("deleted file mode ") {
            file.deleted = true;
            file.old_mode = Some(trim_js(rest).to_owned());
        } else if let Some(rest) = line.strip_prefix("old mode ") {
            file.old_mode = Some(trim_js(rest).to_owned());
        } else if let Some(rest) = line.strip_prefix("new mode ") {
            file.new_mode = Some(trim_js(rest).to_owned());
        } else if let Some(rest) = line.strip_prefix("rename from ") {
            file.renamed = true;
            file.old_path = Some(unquote_git_path(rest));
        } else if let Some(rest) = line.strip_prefix("rename to ") {
            file.renamed = true;
            file.new_path = Some(unquote_git_path(rest));
        } else if let Some(rest) = line.strip_prefix("copy from ") {
            file.copied = true;
            file.old_path = Some(unquote_git_path(rest));
        } else if let Some(rest) = line.strip_prefix("copy to ") {
            file.copied = true;
            file.new_path = Some(unquote_git_path(rest));
        } else if let Some(rest) = line.strip_prefix("index ") {
            if let Some(mode) = index_mode(rest) {
                if file.old_mode.is_none() && file.new_mode.is_none() {
                    file.old_mode = Some(mode.clone());
                    file.new_mode = Some(mode);
                }
            }
        } else if line.starts_with("Binary files ") || line.starts_with("GIT binary patch") {
            file.binary = true;
        }
    }
}

fn draft_file(old_path: Option<String>, new_path: Option<String>) -> FileDraft {
    FileDraft {
        old_path,
        new_path,
        old_mode: None,
        new_mode: None,
        binary: false,
        hunks: Vec::new(),
        additions: 0,
        deletions: 0,
        added: false,
        deleted: false,
        renamed: false,
        copied: false,
        saw_old: false,
    }
}

fn settle_file(draft: FileDraft) -> ParsedFileDiff {
    let old_path = if draft.added && !draft.copied { None } else { draft.old_path };
    let new_path = if draft.deleted { None } else { draft.new_path };
    let status = if draft.copied || old_path.is_none() {
        ChangeStatus::Added
    } else if new_path.is_none() {
        ChangeStatus::Deleted
    } else if draft.renamed || old_path != new_path {
        ChangeStatus::Renamed
    } else {
        ChangeStatus::Modified
    };
    let path = new_path.clone().or_else(|| old_path.clone()).unwrap_or_default();
    ParsedFileDiff {
        old_path,
        new_path,
        path,
        status,
        old_mode: draft.old_mode,
        new_mode: draft.new_mode,
        binary: draft.binary,
        hunks: draft.hunks,
        additions: draft.additions,
        deletions: draft.deletions,
        approximate: false,
    }
}

fn parse_hunk_header(line: &str) -> Option<(usize, usize, usize, usize, String)> {
    let rest = line.strip_prefix("@@ -")?;
    let (old_start, rest) = take_digits(rest)?;
    let (old_lines, rest) = match rest.strip_prefix(',') {
        Some(rest) => {
            let (count, rest) = take_digits(rest)?;
            (count, rest)
        }
        None => (1, rest),
    };
    let rest = rest.strip_prefix(" +")?;
    let (new_start, rest) = take_digits(rest)?;
    let (new_lines, rest) = match rest.strip_prefix(',') {
        Some(rest) => {
            let (count, rest) = take_digits(rest)?;
            (count, rest)
        }
        None => (1, rest),
    };
    let rest = rest.strip_prefix(" @@")?;
    let heading = rest.strip_prefix(' ').unwrap_or(rest).to_owned();
    Some((old_start, old_lines, new_start, new_lines, heading))
}

fn take_digits(value: &str) -> Option<(usize, &str)> {
    let end = value.bytes().take_while(u8::is_ascii_digit).count();
    if end == 0 {
        return None;
    }
    let digits = value[..end].parse().ok()?;
    Some((digits, &value[end..]))
}

fn index_mode(rest: &str) -> Option<String> {
    let (hash, mode) = rest.split_once(' ')?;
    if hash.is_empty() || hash.chars().any(char::is_whitespace) {
        return None;
    }
    if mode.is_empty() || !mode.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(mode.to_owned())
}

/// Git's C-style quoting: `"caf\303\251.txt"` is UTF-8 octal escapes.
fn unquote_git_path(value: &str) -> String {
    let units = js_units(value);
    if units.len() < 2 || units[0] != u16::from(b'"') || units[units.len() - 1] != u16::from(b'"') {
        return value.to_owned();
    }
    let mut bytes = Vec::new();
    let mut i = 1usize;
    while i < units.len() - 1 {
        let unit = units[i];
        if unit != u16::from(b'\\') {
            push_encoded_unit(&mut bytes, unit);
            i += 1;
            continue;
        }
        i += 1;
        let next = units.get(i).copied();
        let octal = next.is_some_and(|u| (u16::from(b'0')..=u16::from(b'7')).contains(&u))
            && i + 3 <= units.len()
            && units[i..i + 3].iter().all(|u| (u16::from(b'0')..=u16::from(b'7')).contains(u));
        if octal {
            let mut byte = 0u16;
            for unit in &units[i..i + 3] {
                byte = byte * 8 + (unit - u16::from(b'0'));
            }
            bytes.push(byte as u8);
            i += 3;
        } else {
            let byte = match next {
                Some(unit) if unit <= 0x7F => match unit as u8 {
                    b'a' => 7,
                    b'b' => 8,
                    b't' => 9,
                    b'n' => 10,
                    b'v' => 11,
                    b'f' => 12,
                    b'r' => 13,
                    b'"' => 34,
                    b'\\' => 92,
                    other => other,
                },
                Some(unit) => unit as u8,
                None => 0,
            };
            bytes.push(byte);
            i += 1;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn push_encoded_unit(bytes: &mut Vec<u8>, unit: u16) {
    if (0xD800..=0xDFFF).contains(&unit) {
        bytes.extend_from_slice("\u{FFFD}".as_bytes());
        return;
    }
    let Some(ch) = char::from_u32(u32::from(unit)) else {
        return;
    };
    let mut buf = [0u8; 4];
    bytes.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
}

/// `a/src/x.ts` to `src/x.ts`; `/dev/null` to `None`. Also git's mnemonic prefixes.
fn strip_prefix(path: &str) -> Option<String> {
    if path == "/dev/null" {
        return None;
    }
    let mut chars = path.chars();
    let first = chars.next();
    let second = chars.next();
    if matches!(first, Some('a' | 'b' | 'c' | 'i' | 'w' | 'o')) && second == Some('/') {
        Some(path[2..].to_owned())
    } else {
        Some(path.to_owned())
    }
}

/// The two paths after `diff --git `, which may be quoted or contain spaces.
fn git_header_paths(rest: &str) -> (String, String) {
    let units = js_units(rest);
    if units.first() == Some(&u16::from(b'"')) {
        let mut end = 1usize;
        while end < units.len() && units[end] != u16::from(b'"') {
            end += if units[end] == u16::from(b'\\') { 2 } else { 1 };
        }
        let first = from_units(&units[..(end + 1).min(units.len())]);
        let second = from_units(&units[(end + 2).min(units.len())..]);
        return (unquote_git_path(&first), unquote_git_path(&second));
    }
    if units.last() == Some(&u16::from(b'"')) {
        let split = (0..units.len().saturating_sub(1))
            .rev()
            .find(|&i| units[i] == u16::from(b' ') && units[i + 1] == u16::from(b'"'));
        return match split {
            Some(i) => (from_units(&units[..i]), unquote_git_path(&from_units(&units[i + 1..]))),
            None => (from_units(&units[..units.len().saturating_sub(1)]), unquote_git_path(&from_units(&units))),
        };
    }
    // Without a rename both sides name the same path, so split in the middle.
    if units.len() % 2 == 1 {
        let middle = (units.len() - 1) / 2;
        if units[middle] == u16::from(b' ') {
            let before = from_units(&units[..middle]);
            let after = from_units(&units[middle + 1..]);
            if strip_prefix(&before) == strip_prefix(&after) {
                return (before, after);
            }
        }
    }
    if let Some(split) = find_units(&units, &[b' ', b'b', b'/']) {
        return (from_units(&units[..split]), from_units(&units[split + 1..]));
    }
    match find_units(&units, &[b' ']) {
        Some(space) => (from_units(&units[..space]), from_units(&units[space + 1..])),
        None => (from_units(&units), from_units(&units)),
    }
}

/// A `---` or `+++` path, without its prefix or a plain diff's timestamp.
fn header_path(value: &str) -> Option<String> {
    let path = if value.starts_with('"') {
        let end = value.rfind('"').map_or(0, |at| at + 1);
        unquote_git_path(&value[..end.max(1)])
    } else {
        value.split('\t').next().unwrap_or("").to_owned()
    };
    strip_prefix(&path)
}

fn js_units(value: &str) -> Vec<u16> {
    value.encode_utf16().collect()
}

fn from_units(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

fn find_units(units: &[u16], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > units.len() {
        return None;
    }
    (0..=units.len() - needle.len())
        .find(|&i| needle.iter().enumerate().all(|(offset, byte)| units[i + offset] == u16::from(*byte)))
}

fn to_ids<'a>(
    lines: &'a [String],
    missing_newline: bool,
    ids: &mut HashMap<&'a str, i32>,
    next_id: &mut i32,
) -> Vec<i32> {
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let id = *ids.entry(line.as_str()).or_insert_with(|| {
                let id = *next_id;
                *next_id += 1;
                id
            });
            if missing_newline && i == lines.len() - 1 { -id } else { id }
        })
        .collect()
}

fn build_hunks(
    ops: &[u8],
    a: &[String],
    b: &[String],
    a_missing_newline: bool,
    b_missing_newline: bool,
    context: usize,
) -> (Vec<DiffHunk>, u32, u32) {
    let count = ops.len();
    let mut old_at = vec![0usize; count + 1];
    let mut new_at = vec![0usize; count + 1];
    for i in 0..count {
        old_at[i + 1] = old_at[i] + usize::from(ops[i] != INSERT);
        new_at[i + 1] = new_at[i] + usize::from(ops[i] != DELETE);
    }
    let mut hunks = Vec::new();
    let mut additions = 0u32;
    let mut deletions = 0u32;
    let mut i = 0usize;
    while i < count {
        if ops[i] == EQUAL {
            i += 1;
            continue;
        }
        // Extend the group while the next change is within twice the context.
        let mut end = i;
        let mut scan = i;
        while scan < count {
            if ops[scan] != EQUAL {
                end = scan + 1;
                scan += 1;
            } else if scan - end < 2 * context {
                scan += 1;
            } else {
                break;
            }
        }
        let from = i.saturating_sub(context);
        let to = (end + context).min(count);
        let mut lines = Vec::new();
        for at in from..to {
            let op = ops[at];
            let o = old_at[at];
            let n = new_at[at];
            let line = if op == EQUAL {
                DiffLine {
                    kind: DiffLineType::Context,
                    text: b[n].clone(),
                    old_number: Some(o + 1),
                    new_number: Some(n + 1),
                    no_newline: b_missing_newline && n == b.len() - 1,
                }
            } else if op == DELETE {
                deletions += 1;
                DiffLine {
                    kind: DiffLineType::Del,
                    text: a[o].clone(),
                    old_number: Some(o + 1),
                    new_number: None,
                    no_newline: a_missing_newline && o == a.len() - 1,
                }
            } else {
                additions += 1;
                DiffLine {
                    kind: DiffLineType::Add,
                    text: b[n].clone(),
                    old_number: None,
                    new_number: Some(n + 1),
                    no_newline: b_missing_newline && n == b.len() - 1,
                }
            };
            lines.push(line);
        }
        let old_lines = old_at[to] - old_at[from];
        let new_lines = new_at[to] - new_at[from];
        hunks.push(DiffHunk {
            // Git numbers an empty side from the line before it.
            old_start: if old_lines > 0 { old_at[from] + 1 } else { old_at[from] },
            old_lines,
            new_start: if new_lines > 0 { new_at[from] + 1 } else { new_at[from] },
            new_lines,
            heading: String::new(),
            lines,
        });
        i = to;
    }
    (hunks, additions, deletions)
}

enum Bisect {
    Point(usize, usize),
    None,
    Budget,
}

struct Myers<'a> {
    a: &'a [i32],
    b: &'a [i32],
    budget: f64,
    cost: f64,
    ops: Vec<u8>,
}

/// Myers' O(ND) diff in linear space: bisect at the middle snake.
fn diff_sequences(a: &[i32], b: &[i32], budget: f64) -> Option<Vec<u8>> {
    let mut myers = Myers { a, b, budget, cost: 0.0, ops: Vec::new() };
    myers.walk(0, a.len(), 0, b.len()).then_some(myers.ops)
}

impl Myers<'_> {
    fn bisect(&mut self, a_lo: usize, a_hi: usize, b_lo: usize, b_hi: usize) -> Bisect {
        let n = (a_hi - a_lo) as isize;
        let m = (b_hi - b_lo) as isize;
        let max_d = (n + m + 1) / 2;
        let offset = max_d;
        let length = (2 * max_d + 2) as usize;
        let mut forward = vec![-1i32; length];
        let mut reverse = vec![-1i32; length];
        forward[(offset + 1) as usize] = 0;
        reverse[(offset + 1) as usize] = 0;
        let delta = n - m;
        let front = delta % 2 != 0;
        let (mut k1start, mut k1end, mut k2start, mut k2end) = (0isize, 0isize, 0isize, 0isize);
        for d in 0..max_d {
            let mut k1 = -d + k1start;
            while k1 <= d - k1end {
                let i1 = offset + k1;
                let mut x1 = if k1 == -d || (k1 != d && forward[(i1 - 1) as usize] < forward[(i1 + 1) as usize]) {
                    forward[(i1 + 1) as usize] as isize
                } else {
                    forward[(i1 - 1) as usize] as isize + 1
                };
                let mut y1 = x1 - k1;
                let x0 = x1;
                while x1 >= 0 && x1 < n && y1 >= 0 && y1 < m && self.a[a_lo + x1 as usize] == self.b[b_lo + y1 as usize]
                {
                    x1 += 1;
                    y1 += 1;
                }
                self.cost += (1 + x1 - x0) as f64;
                forward[i1 as usize] = x1 as i32;
                if x1 > n {
                    k1end += 2;
                } else if y1 > m {
                    k1start += 2;
                } else if front {
                    let i2 = offset + delta - k1;
                    if i2 >= 0 && i2 < length as isize && reverse[i2 as usize] != -1 {
                        if x1 >= n - reverse[i2 as usize] as isize {
                            return Bisect::Point((a_lo as isize + x1) as usize, (b_lo as isize + y1) as usize);
                        }
                    }
                }
                k1 += 2;
            }
            let mut k2 = -d + k2start;
            while k2 <= d - k2end {
                let i2 = offset + k2;
                let mut x2 = if k2 == -d || (k2 != d && reverse[(i2 - 1) as usize] < reverse[(i2 + 1) as usize]) {
                    reverse[(i2 + 1) as usize] as isize
                } else {
                    reverse[(i2 - 1) as usize] as isize + 1
                };
                let mut y2 = x2 - k2;
                let x0 = x2;
                while x2 >= 0
                    && x2 < n
                    && y2 >= 0
                    && y2 < m
                    && self.a[a_hi - 1 - x2 as usize] == self.b[b_hi - 1 - y2 as usize]
                {
                    x2 += 1;
                    y2 += 1;
                }
                self.cost += (1 + x2 - x0) as f64;
                reverse[i2 as usize] = x2 as i32;
                if x2 > n {
                    k2end += 2;
                } else if y2 > m {
                    k2start += 2;
                } else if !front {
                    let i1 = offset + delta - k2;
                    if i1 >= 0 && i1 < length as isize && forward[i1 as usize] != -1 {
                        let x1 = forward[i1 as usize] as isize;
                        let y1 = x1 - (i1 - offset);
                        if x1 >= n - x2 {
                            return Bisect::Point((a_lo as isize + x1) as usize, (b_lo as isize + y1) as usize);
                        }
                    }
                }
                k2 += 2;
            }
            if self.cost > self.budget {
                return Bisect::Budget;
            }
        }
        Bisect::None
    }

    fn walk(&mut self, mut a_lo: usize, mut a_hi: usize, mut b_lo: usize, mut b_hi: usize) -> bool {
        while a_lo < a_hi && b_lo < b_hi && self.a[a_lo] == self.b[b_lo] {
            self.ops.push(EQUAL);
            a_lo += 1;
            b_lo += 1;
        }
        let mut suffix = 0usize;
        while a_lo < a_hi && b_lo < b_hi && self.a[a_hi - 1] == self.b[b_hi - 1] {
            a_hi -= 1;
            b_hi -= 1;
            suffix += 1;
        }
        if a_lo == a_hi || b_lo == b_hi {
            for _ in a_lo..a_hi {
                self.ops.push(DELETE);
            }
            for _ in b_lo..b_hi {
                self.ops.push(INSERT);
            }
        } else {
            match self.bisect(a_lo, a_hi, b_lo, b_hi) {
                Bisect::Budget => return false,
                Bisect::None => {
                    for _ in a_lo..a_hi {
                        self.ops.push(DELETE);
                    }
                    for _ in b_lo..b_hi {
                        self.ops.push(INSERT);
                    }
                }
                Bisect::Point(sx, sy) => {
                    let stuck = (sx == a_lo && sy == b_lo) || (sx == a_hi && sy == b_hi);
                    if stuck {
                        for _ in a_lo..a_hi {
                            self.ops.push(DELETE);
                        }
                        for _ in b_lo..b_hi {
                            self.ops.push(INSERT);
                        }
                    } else if !self.walk(a_lo, sx, b_lo, sy) || !self.walk(sx, a_hi, sy, b_hi) {
                        return false;
                    }
                }
            }
        }
        for _ in 0..suffix {
            self.ops.push(EQUAL);
        }
        true
    }
}

fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn is_js_space(ch: char) -> bool {
    matches!(
        ch,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    )
}

fn trim_js(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

fn tokenize(line: &str) -> Vec<String> {
    #[derive(PartialEq)]
    enum Class {
        Word,
        Space,
        Other,
    }
    let class = |ch: char| {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            Class::Word
        } else if is_js_space(ch) {
            Class::Space
        } else {
            Class::Other
        }
    };
    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_class: Option<Class> = None;
    for ch in line.chars() {
        let next = class(ch);
        if current_class.as_ref().is_some_and(|last| *last != next) {
            tokens.push(std::mem::take(&mut current));
        }
        current.push(ch);
        current_class = Some(next);
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

fn token_offsets(tokens: &[String]) -> Vec<usize> {
    let mut offsets = vec![0usize; tokens.len() + 1];
    for (i, token) in tokens.iter().enumerate() {
        offsets[i + 1] = offsets[i] + js_len(token);
    }
    offsets
}

fn token_ids<'a>(tokens: &'a [String], ids: &mut HashMap<&'a str, i32>, next_id: &mut i32) -> Vec<i32> {
    tokens
        .iter()
        .map(|token| {
            *ids.entry(token.as_str()).or_insert_with(|| {
                let id = *next_id;
                *next_id += 1;
                id
            })
        })
        .collect()
}

/// Joins ranges that touch or are separated only by whitespace.
fn merge_ranges(ranges: Vec<DiffRange>, line: &str) -> Vec<DiffRange> {
    let mut merged: Vec<DiffRange> = Vec::new();
    for range in ranges {
        if let Some(previous) = merged.last_mut() {
            let between = utf16_slice(line, previous.end, range.start);
            if between.chars().all(is_js_space) {
                previous.end = range.end;
                continue;
            }
        }
        merged.push(range);
    }
    merged
}

fn utf16_slice(text: &str, start: usize, end: usize) -> &str {
    let a = utf16_to_byte(text, start);
    let b = utf16_to_byte(text, end.max(start));
    &text[a..b.max(a)]
}

/// The characters of tokens `from` to `to`, as one range.
fn token_span(offsets: &[usize], from: usize, to: usize) -> Vec<DiffRange> {
    if to > from { vec![offsets[from]..offsets[to]] } else { Vec::new() }
}

/// Shared leading and trailing characters, ignoring indentation.
fn similarity(a: &str, b: &str) -> usize {
    let left: Vec<u16> = trim_js(a).encode_utf16().collect();
    let right: Vec<u16> = trim_js(b).encode_utf16().collect();
    let max = left.len().min(right.len()).min(MAX_DIFF_LINE_LENGTH);
    let mut prefix = 0usize;
    while prefix < max && left[prefix] == right[prefix] {
        prefix += 1;
    }
    let mut suffix = 0usize;
    while suffix < max - prefix && left[left.len() - 1 - suffix] == right[right.len() - 1 - suffix] {
        suffix += 1;
    }
    prefix + suffix
}
