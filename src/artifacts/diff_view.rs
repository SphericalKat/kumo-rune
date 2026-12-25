//! Diff line rendering, toolbar, list and browser.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;

use rune::{
    Align, Color, Cursor, El, GrowthSpec, HasPopup, ImageFilter, LayoutHandler, Pixels, ScrollSpec, TextStyle,
    TxHandler, col, el, row,
};
use rune_headless::{self as headless, FloatingPlacement, Lens, Placement};

use super::diff::{
    DiffHunk, DiffLine, DiffLineType, ParsedFileDiff, align_change_block, compute_file_diff, compute_word_diff_ranges,
    diff_source_lines, hunk_header, parse_unified_patch, utf16_to_byte,
};
use super::file_tree::{FileTree, FileTreeState};
use super::labels::Labels;
use super::previews::{ArtifactsPreview, file_icon};
use super::shared::{ArtifactsFileLabel, FocusStop, closes_popup, popup_below};
use super::types::{
    ChangeStatus, DiffFile, DiffFileKind, DiffMode, DiffRenderer, DiffStats, FileIconRenderer, RenderDiffInput,
};
use super::util::base_name;
use crate::CodeLang;
use crate::base::{On, SHADOW_LG, Size, fade, glyph, ringed, say, say_pretty, still};
use crate::code::highlight_colors;
use crate::display::{Badge, BadgeVariant};
use crate::popup::Tips;
use crate::type_::{BASE, SM, XS, weight};
use crate::ui::lens;
use crate::{Button, Dropdown, DropdownItem, Theme, Tooltip, Ui};

/// Coloured byte ranges, as the highlighter hands them out.
type TokenRuns = Rc<[(Range<usize>, Color)]>;

const LINE_HEIGHT: f32 = 20.0;
const GAP_HEIGHT: f32 = 32.0;
const EXPAND_STEP: usize = 20;
const COLLAPSE_THRESHOLD: usize = 2;
const MAX_HIGHLIGHT_CHARS: usize = 100_000;
const MAX_HIGHLIGHT_LINES: usize = 5000;
const CHUNK_LINES: usize = 200;
const CHUNK_LEAD: usize = 40;
const VIRTUALIZE_ROWS: usize = 200;
const VIRTUALIZE_FILES: usize = 20;
const AUTO_EXPAND_LIST_SIZE: usize = 10;
const AUTO_EXPAND_FILES: usize = 5;
const SMALL_FILE_LINES: u32 = 400;
const HEADER_HEIGHT: f32 = 41.0;
const MENLO_CH: f32 = 7.224_609_4;

fn diff_say(words: impl Into<String>, style: TextStyle, color: Color) -> El {
    rune::text(words.into()).font(style).color(color)
}

fn diff_file_icon(
    path: &str,
    size: f32,
    k: &Theme,
    render_file_icon: &Option<FileIconRenderer>,
    previews: &[ArtifactsPreview],
) -> El {
    file_icon(path, render_file_icon.as_ref(), previews, size, k)
}

const DIFF_MONO: TextStyle = TextStyle::new(12.0, 400.0).lh(20.0).mono();
const NAME_MONO: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0).mono();

const ARROW_LINE_DOWN: rune::Icon = rune::Icon::svg(
    "arrow_line_down",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M50.34,117.66a8,8,0,0,1,11.32-11.32L120,164.69V32a8,8,0,0,1,16,0V164.69l58.34-58.35a8,8,0,0,1,11.32,11.32l-72,72a8,8,0,0,1-11.32,0ZM216,208H40a8,8,0,0,0,0,16H216a8,8,0,0,0,0-16Z"/></svg>"##,
);
const ARROW_LINE_UP: rune::Icon = rune::Icon::svg(
    "arrow_line_up",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M205.66,138.34a8,8,0,0,1-11.32,11.32L136,91.31V224a8,8,0,0,1-16,0V91.31L61.66,149.66a8,8,0,0,1-11.32-11.32l72-72a8,8,0,0,1,11.32,0ZM216,32H40a8,8,0,0,0,0,16H216a8,8,0,0,0,0-16Z"/></svg>"##,
);
const ARROWS_OUT_LINE_VERTICAL: rune::Icon = rune::Icon::svg(
    "arrows_out_line_vertical",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M224,128a8,8,0,0,1-8,8H40a8,8,0,0,1,0-16H216A8,8,0,0,1,224,128ZM101.66,53.66,120,35.31V96a8,8,0,0,0,16,0V35.31l18.34,18.35a8,8,0,0,0,11.32-11.32l-32-32a8,8,0,0,0-11.32,0l-32,32a8,8,0,0,0,11.32,11.32Zm52.68,148.68L136,220.69V160a8,8,0,0,0-16,0v60.69l-18.34-18.35a8,8,0,0,0-11.32,11.32l32,32a8,8,0,0,0,11.32,0l32-32a8,8,0,0,0-11.32-11.32Z"/></svg>"##,
);
const DOTS_THREE_BOLD: rune::Icon = rune::Icon::svg(
    "dots_three_bold",
    r##"<svg viewBox="0 0 256 256" fill="currentColor"><path d="M144,128a16,16,0,1,1-16-16A16,16,0,0,1,144,128ZM60,112a16,16,0,1,0,16,16A16,16,0,0,0,60,112Zm136,0a16,16,0,1,0,16,16A16,16,0,0,0,196,112Z"/></svg>"##,
);
/// What the diff views remember between frames: the open options menu and the changed-files browser.
///
/// Keep one in your state and pass it to the builders with an accessor:
/// `DiffViewState::new()`, then `|s: &mut App| &mut s.diff`.
#[derive(Clone, Debug, Default)]
pub struct DiffViewState {
    menu: Option<String>,
    browser: BrowserMemory,
    pending_scroll: Option<String>,
    /// The last `jump_to_path` value a list scrolled for.
    jump_seen: Option<String>,
    expansions: Expansions,
    /// The invisible stop that holds a gone gap control's place in the Tab order.
    pub(super) focus_stop: Option<String>,
    trees: HashMap<String, FileTreeState>,
}

impl DiffViewState {
    pub fn new() -> DiffViewState {
        DiffViewState::default()
    }
}

/// The hidden lines opened in one set of files. Another set starts closed.
#[derive(Clone, Debug, Default)]
struct Expansions {
    files: u64,
    open: HashMap<(String, usize), Expansion>,
}

#[derive(Clone, Debug, Default)]
struct BrowserMemory {
    files_key: String,
    selected: Option<String>,
}

impl BrowserMemory {
    fn for_key(&self, files_key: &str) -> BrowserMemory {
        if self.files_key == files_key {
            self.clone()
        } else {
            BrowserMemory { files_key: files_key.to_owned(), ..BrowserMemory::default() }
        }
    }
}

/// What a gap row shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffRow {
    Gap { gap: usize, hidden: usize, up: bool, down: bool, header: Option<String> },
    Line { line: DiffLine, pair: Option<DiffLine> },
    Split { left: Option<DiffLine>, right: Option<DiffLine> },
}

/// How many hidden lines a gap has opened from its top and bottom.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expansion {
    pub from_start: usize,
    pub from_end: usize,
}

/// Builds the rows of one file: hunks, expanded context and gaps.
pub fn build_rows(
    diff: &ParsedFileDiff,
    mode: DiffMode,
    expansions: &HashMap<usize, Expansion>,
    old_lines: Option<&[String]>,
    new_lines: Option<&[String]>,
) -> Vec<DiffRow> {
    let mut rows = Vec::new();
    let can_expand = old_lines.is_some() || new_lines.is_some();
    let push_context = |rows: &mut Vec<DiffRow>, old_number: usize, new_number: usize| {
        let text = old_number
            .checked_sub(1)
            .and_then(|i| old_lines.and_then(|lines| lines.get(i)))
            .or_else(|| new_number.checked_sub(1).and_then(|i| new_lines.and_then(|lines| lines.get(i))))
            .cloned()
            .unwrap_or_default();
        let line = DiffLine {
            kind: DiffLineType::Context,
            text,
            old_number: Some(old_number),
            new_number: Some(new_number),
            no_newline: false,
        };
        rows.push(if mode == DiffMode::Split {
            DiffRow::Split { left: Some(line.clone()), right: Some(line) }
        } else {
            DiffRow::Line { line, pair: None }
        });
    };
    let push_gap = |rows: &mut Vec<DiffRow>,
                    gap: usize,
                    from: usize,
                    to: usize,
                    offset: isize,
                    header: Option<String>,
                    up: bool,
                    down: bool| {
        let size = if to >= from { to - from + 1 } else { 0 };
        if !can_expand {
            if let Some(header) = header {
                rows.push(DiffRow::Gap { gap, hidden: size, up: false, down: false, header: Some(header) });
            }
            return;
        }
        if size == 0 {
            return;
        }
        let expansion = expansions.get(&gap);
        let mut top = if down { size.min(expansion.map_or(0, |e| e.from_start)) } else { 0 };
        let mut bottom = if up { (size - top).min(expansion.map_or(0, |e| e.from_end)) } else { 0 };
        let all = expansion.is_some_and(|e| e.from_start == usize::MAX);
        if all || size - top - bottom <= COLLAPSE_THRESHOLD {
            top = size;
            bottom = 0;
        }
        for i in 0..top {
            let old = from + i;
            let new = (old as isize + offset) as usize;
            push_context(rows, old, new);
        }
        let hidden = size - top - bottom;
        if hidden > 0 || (size > 0 && expansions.contains_key(&gap)) {
            rows.push(DiffRow::Gap { gap, hidden, up, down, header });
        }
        for i in (to - bottom + 1)..=to {
            let new = (i as isize + offset) as usize;
            push_context(rows, i, new);
        }
    };
    let push_block = |rows: &mut Vec<DiffRow>, block: Vec<DiffLine>| {
        let removed: Vec<&DiffLine> = block.iter().filter(|l| l.kind == DiffLineType::Del).collect();
        let added: Vec<&DiffLine> = block.iter().filter(|l| l.kind == DiffLineType::Add).collect();
        let removed_text: Vec<&str> = removed.iter().map(|l| l.text.as_str()).collect();
        let added_text: Vec<&str> = added.iter().map(|l| l.text.as_str()).collect();
        let pairs = align_change_block(&removed_text, &added_text);
        if mode == DiffMode::Split {
            for (r, a) in pairs {
                rows.push(DiffRow::Split { left: r.map(|i| removed[i].clone()), right: a.map(|i| added[i].clone()) });
            }
            return;
        }
        let mut partner: Vec<Option<DiffLine>> = vec![None; block.len()];
        let removed_positions: Vec<usize> =
            block.iter().enumerate().filter(|(_, l)| l.kind == DiffLineType::Del).map(|(i, _)| i).collect();
        let added_positions: Vec<usize> =
            block.iter().enumerate().filter(|(_, l)| l.kind == DiffLineType::Add).map(|(i, _)| i).collect();
        for (r, a) in pairs {
            if let (Some(r), Some(a)) = (r, a) {
                partner[removed_positions[r]] = Some(block[added_positions[a]].clone());
                partner[added_positions[a]] = Some(block[removed_positions[r]].clone());
            }
        }
        for (i, line) in block.into_iter().enumerate() {
            rows.push(DiffRow::Line { line, pair: partner[i].take() });
        }
    };

    let mut previous_old_end = 0usize;
    let mut offset: isize = 0;
    for (index, hunk) in diff.hunks.iter().enumerate() {
        let old_first = if hunk.old_lines > 0 { hunk.old_start } else { hunk.old_start + 1 };
        let new_first = if hunk.new_lines > 0 { hunk.new_start } else { hunk.new_start + 1 };
        offset = new_first as isize - old_first as isize;
        push_gap(
            &mut rows,
            index,
            previous_old_end + 1,
            old_first.saturating_sub(1),
            offset,
            Some(hunk_header(hunk)),
            true,
            index > 0,
        );
        let mut block: Vec<DiffLine> = Vec::new();
        for line in &hunk.lines {
            if line.kind == DiffLineType::Context {
                if !block.is_empty() {
                    push_block(&mut rows, std::mem::take(&mut block));
                }
                rows.push(if mode == DiffMode::Split {
                    DiffRow::Split { left: Some(line.clone()), right: Some(line.clone()) }
                } else {
                    DiffRow::Line { line: line.clone(), pair: None }
                });
            } else {
                block.push(line.clone());
            }
        }
        if !block.is_empty() {
            push_block(&mut rows, block);
        }
        previous_old_end = old_first + hunk.old_lines - 1;
        offset = (new_first + hunk.new_lines) as isize - (old_first + hunk.old_lines) as isize;
    }
    if can_expand && !diff.hunks.is_empty() {
        let old_total = match old_lines {
            Some(lines) => lines.len() as isize,
            None => new_lines.map_or(0, |lines| lines.len() as isize - offset),
        };
        push_gap(
            &mut rows,
            diff.hunks.len(),
            previous_old_end + 1,
            old_total.max(0) as usize,
            offset,
            None,
            false,
            true,
        );
    }
    rows
}

/// Tells one set of files from another, for state that must not outlive it.
fn files_signature(files: &[DiffFile]) -> u64 {
    let mut hasher = DefaultHasher::new();
    for file in files {
        (&file.path, file.additions, file.deletions, &file.patch, &file.old_hash, &file.new_hash).hash(&mut hasher);
    }
    hasher.finish()
}

/// Opens part of a gap, as one press on its buttons does.
fn expand_handler(access: &Lens<DiffViewState>, files: u64) -> On<(String, usize, ExpandDirection)> {
    let access = Rc::clone(access);
    Rc::new(move |(path, gap, direction): (String, usize, ExpandDirection)| {
        let access = Rc::clone(&access);
        TxHandler::from_erased(move |s, _tx| {
            let expansions = &mut access(s).expansions;
            if expansions.files != files {
                *expansions = Expansions { files, ..Expansions::default() };
            }
            let open = expansions.open.entry((path.clone(), gap)).or_default();
            match direction {
                ExpandDirection::All => *open = Expansion { from_start: usize::MAX, from_end: 0 },
                ExpandDirection::Up => open.from_end = open.from_end.saturating_add(EXPAND_STEP),
                ExpandDirection::Down => open.from_start = open.from_start.saturating_add(EXPAND_STEP),
            }
        })
    })
}

/// The files a list opens before anyone clicks: up to five small text files in a short list.
pub fn initially_expanded(files: &[DiffFile]) -> HashSet<String> {
    let mut open = HashSet::new();
    if files.len() > AUTO_EXPAND_LIST_SIZE {
        return open;
    }
    for file in files {
        if open.len() >= AUTO_EXPAND_FILES {
            break;
        }
        if file.kind == DiffFileKind::Text && !file.is_binary && file.additions + file.deletions <= SMALL_FILE_LINES {
            open.insert(file.path.clone());
        }
    }
    open
}

struct Chunk {
    text: String,
    line_starts: Vec<usize>,
    line_lengths: Vec<usize>,
    long: Vec<bool>,
    tokens: Option<TokenRuns>,
}

struct HighlightSide {
    starts: Vec<usize>,
    runs: Vec<Vec<String>>,
    chunks: HashMap<(usize, usize), Chunk>,
}

impl HighlightSide {
    fn create(enabled: bool, full: Option<&[String]>, hunks: &[DiffHunk], old: bool) -> Option<HighlightSide> {
        if !enabled {
            return None;
        }
        let mut starts = Vec::new();
        let mut runs = Vec::new();
        if let Some(full) = full {
            starts.push(1);
            runs.push(full.to_vec());
        } else {
            for hunk in hunks {
                let mut lines = Vec::new();
                let mut first = 0usize;
                for line in &hunk.lines {
                    let number = if old { line.old_number } else { line.new_number };
                    let Some(number) = number else { continue };
                    if lines.is_empty() {
                        first = number;
                    }
                    lines.push(line.text.clone());
                }
                if !lines.is_empty() {
                    starts.push(first);
                    runs.push(lines);
                }
            }
        }
        Some(HighlightSide { starts, runs, chunks: HashMap::new() })
    }

    fn locate(&mut self, lang: CodeLang, number: usize, k: &Theme) -> Option<(TokenRuns, usize, usize)> {
        let mut lo = 0usize;
        let mut hi = self.starts.len().checked_sub(1)?;
        let mut run: Option<usize> = None;
        while lo <= hi {
            let mid = (lo + hi) / 2;
            if self.starts[mid] <= number {
                run = Some(mid);
                lo = mid + 1;
            } else if mid == 0 {
                break;
            } else {
                hi = mid - 1;
            }
        }
        let run = run?;
        let index = number.checked_sub(self.starts[run])?;
        let line_len = self.runs[run].len();
        if index >= line_len {
            return None;
        }
        let block = index / CHUNK_LINES;
        let id = (run, block);
        if !self.chunks.contains_key(&id) {
            let lines = &self.runs[run];
            let from = block * CHUNK_LINES;
            let to = lines.len().min(from + CHUNK_LINES);
            let lead_from = from.saturating_sub(CHUNK_LEAD);
            let mut text = String::new();
            let mut line_starts = Vec::with_capacity(to - from);
            let mut line_lengths = Vec::with_capacity(to - from);
            let mut long = Vec::with_capacity(to - from);
            for (at, line) in lines[lead_from..to].iter().enumerate() {
                if at > 0 {
                    text.push('\n');
                }
                line_starts.push(text.len());
                let is_long = line.encode_utf16().count() > crate::artifacts::diff::MAX_DIFF_LINE_LENGTH;
                long.push(is_long);
                if is_long {
                    line_lengths.push(0);
                } else {
                    line_lengths.push(line.len());
                    text.push_str(line);
                }
            }
            self.chunks.insert(id, Chunk { text, line_starts, line_lengths, long, tokens: None });
        }
        let chunk = self.chunks.get_mut(&id)?;
        if chunk.tokens.is_none() {
            chunk.tokens = highlight_colors(&chunk.text, lang, k);
        }
        let tokens = Rc::clone(chunk.tokens.as_ref()?);
        let at = index - block * CHUNK_LINES;
        if chunk.long[at] {
            return None;
        }
        let start = chunk.line_starts[at];
        let end = start + chunk.line_lengths[at];
        let mut line_tokens = Vec::new();
        for (range, token) in tokens.iter() {
            if range.start >= end || range.end <= start {
                continue;
            }
            let a = range.start.max(start) - start;
            let b = range.end.min(end) - start;
            if b > a {
                line_tokens.push((a..b, *token));
            }
        }
        Some((line_tokens.into(), start, end))
    }
}

struct HighlightCtx {
    lang: Option<CodeLang>,
    old: Option<HighlightSide>,
    new: Option<HighlightSide>,
}

impl HighlightCtx {
    fn tokens_for(&mut self, line: &DiffLine, k: &Theme) -> Vec<(Range<usize>, Color)> {
        let Some(lang) = self.lang else { return Vec::new() };
        let found = match line.kind {
            DiffLineType::Del => line.old_number.and_then(|n| self.old.as_mut()?.locate(lang, n, k)),
            DiffLineType::Add => line.new_number.and_then(|n| self.new.as_mut()?.locate(lang, n, k)),
            DiffLineType::Context => line
                .new_number
                .and_then(|n| self.new.as_mut().and_then(|side| side.locate(lang, n, k)))
                .or_else(|| line.old_number.and_then(|n| self.old.as_mut()?.locate(lang, n, k))),
        };
        found.map(|(tokens, _, _)| tokens.to_vec()).unwrap_or_default()
    }
}

struct RowCtx {
    digits: usize,
    labels: Labels,
    highlight: HighlightCtx,
    /// The tooltips of the list, and the name of this file in them.
    tips: Option<(Tips, String)>,
    /// Prefix of the focus stop key of each gap in this file.
    gap_key_prefix: String,
    stop: Option<(Lens<DiffViewState>, Option<String>)>,
}

/// Renders one file's diff lines: split or unified rows, gap controls and word highlights.
pub struct ArtifactsDiffLines<'a> {
    input: RenderDiffInput,
    labels: &'a Labels,
    expansions: Option<&'a HashMap<usize, Expansion>>,
    on_expand: Option<On<(usize, ExpandDirection)>>,
    width: f32,
    tips: Option<Tips>,
    stop: Option<(Lens<DiffViewState>, Option<String>)>,
}

/// Which way a gap expands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpandDirection {
    Up,
    Down,
    All,
}

impl<'a> ArtifactsDiffLines<'a> {
    pub fn new(input: RenderDiffInput, labels: &'a Labels) -> ArtifactsDiffLines<'a> {
        ArtifactsDiffLines { input, labels, expansions: None, on_expand: None, width: 0.0, tips: None, stop: None }
    }

    /// Gives the gap controls the lens of the diff state that holds the stop key.
    pub fn stop(mut self, stop: (Lens<DiffViewState>, Option<String>)) -> Self {
        self.stop = Some(stop);
        self
    }

    /// The buttons that show hidden lines report to these tooltips; the caller draws the open one.
    fn tips(mut self, tips: Option<Tips>) -> Self {
        self.tips = tips;
        self
    }

    /// The hidden lines the built-in viewer opens.
    pub fn expansions(mut self, expansions: Option<&'a HashMap<usize, Expansion>>) -> Self {
        self.expansions = expansions;
        self
    }

    pub(crate) fn on_expand_handler(mut self, on_expand: Option<On<(usize, ExpandDirection)>>) -> Self {
        self.on_expand = on_expand;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn build(self, k: &Theme) -> El {
        let labels = self.labels;
        let input = &self.input;
        let kind = input.kind;
        let diff: Option<ParsedFileDiff> = if kind != DiffFileKind::Text {
            None
        } else if input.patch.as_deref().is_some_and(|p| !p.is_empty()) {
            parse_unified_patch(input.patch.as_deref().unwrap_or_default()).into_iter().next()
        } else if input.old_contents.is_none() && input.new_contents.is_none() {
            None
        } else {
            Some(compute_file_diff(
                input.old_contents.as_deref().unwrap_or(""),
                input.new_contents.as_deref().unwrap_or(""),
                3,
            ))
        };
        let old_lines: Option<Vec<String>> = input.old_contents.as_deref().map(diff_source_lines);
        let new_lines: Option<Vec<String>> = input.new_contents.as_deref().map(diff_source_lines);
        let empty = HashMap::new();
        let expansions = self.expansions.unwrap_or(&empty);
        let rows = diff
            .as_ref()
            .map(|diff| build_rows(diff, input.mode, expansions, old_lines.as_deref(), new_lines.as_deref()))
            .unwrap_or_default();

        let approximate = input.approximate || diff.as_ref().is_some_and(|d| d.approximate);
        let binary = kind == DiffFileKind::Binary || diff.as_ref().is_some_and(|d| d.binary);
        let mut placeholder: Option<String> = None;
        if binary {
            placeholder = Some(labels.diff_binary.clone());
        } else if kind == DiffFileKind::TooLarge {
            placeholder = Some(labels.diff_too_large.clone());
        } else if !diff.as_ref().is_some_and(|d| !d.hunks.is_empty()) {
            let old_mode = input.old_mode.clone().or_else(|| diff.as_ref().and_then(|d| d.old_mode.clone()));
            let new_mode = input.new_mode.clone().or_else(|| diff.as_ref().and_then(|d| d.new_mode.clone()));
            placeholder = Some(match (old_mode, new_mode) {
                (Some(old), Some(new)) if old != new => labels.diff_mode_only(&old, &new),
                _ if input.status == ChangeStatus::Renamed => labels.diff_rename_only.clone(),
                _ => labels.diff_empty.clone(),
            });
        }
        if let Some(placeholder) = placeholder {
            return el().w_full().child(placeholder_block(&placeholder, k));
        }

        let name = base_name(&input.path);
        let digits = {
            let old_len = old_lines.as_ref().map_or(0, Vec::len);
            let new_len = new_lines.as_ref().map_or(0, Vec::len);
            let last = diff.as_ref().and_then(last_number).unwrap_or(0);
            old_len.max(new_len).max(last).to_string().len()
        };
        let lang = super::code::code_language(&input.path).and_then(CodeLang::from_name);
        let sparse = input.patch.as_ref().is_none_or(|p| p.len() <= MAX_HIGHLIGHT_CHARS);
        let fits = |text: Option<&str>, lines: Option<&Vec<String>>| match text {
            None => sparse,
            Some(text) => text.len() <= MAX_HIGHLIGHT_CHARS && lines.map_or(0, Vec::len) <= MAX_HIGHLIGHT_LINES,
        };
        let old_enabled = fits(input.old_contents.as_deref(), old_lines.as_ref());
        let new_enabled = fits(input.new_contents.as_deref(), new_lines.as_ref());
        let hunks: &[DiffHunk] = diff.as_ref().map(|d| d.hunks.as_slice()).unwrap_or(&[]);
        let sides = if lang.is_some() {
            (
                HighlightSide::create(old_enabled, old_lines.as_deref(), hunks, true),
                HighlightSide::create(new_enabled, new_lines.as_deref(), hunks, false),
            )
        } else {
            (None, None)
        };
        let gap_key_prefix = format!("diff-gap-{}-", input.path);
        let ctx = Rc::new(RefCell::new(RowCtx {
            digits,
            labels: labels.clone(),
            highlight: HighlightCtx { lang, old: sides.0, new: sides.1 },
            tips: self.tips.map(|tips| (tips, input.path.clone())),
            gap_key_prefix,
            stop: self.stop.clone(),
        }));
        let rows = Rc::new(rows);
        let virtual_rows = rows.len() > VIRTUALIZE_ROWS;
        let body = if input.mode == DiffMode::Split {
            split_body(
                Rc::clone(&rows),
                virtual_rows,
                Rc::clone(&ctx),
                self.on_expand.clone(),
                name.clone(),
                self.width,
                k,
            )
        } else {
            unified_body(rows, virtual_rows, ctx, self.on_expand.clone(), name.clone(), k)
        };
        let mut out = col().w_full();
        if approximate {
            out = out.child(note_block(&labels.approximate_diff_note, k));
        }
        out.child(body)
    }
}

fn last_number(diff: &ParsedFileDiff) -> Option<usize> {
    diff.hunks.last().map(|h| (h.old_start + h.old_lines).max(h.new_start + h.new_lines))
}

fn placeholder_block(text: &str, k: &Theme) -> El {
    col()
        .w_full()
        .px(16.0)
        .py(24.0)
        .items_center()
        .child(say_pretty(text, SM, k.text_subtle).wrap().align(Align::Center))
}

fn note_block(text: &str, k: &Theme) -> El {
    row()
        .w_full()
        .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
        .border_layout()
        .fill(k.recessed)
        .px(12.0)
        .py(6.0)
        .child(say_pretty(text, XS, k.text_subtle).wrap())
}

fn split_body(
    rows: Rc<Vec<DiffRow>>,
    virtual_rows: bool,
    ctx: Rc<RefCell<RowCtx>>,
    on_expand: Option<On<(usize, ExpandDirection)>>,
    name: String,
    width: f32,
    k: &Theme,
) -> El {
    let build_side = |side: &'static str, k: &Theme| {
        let inner = if virtual_rows {
            let heights = Rc::clone(&rows);
            let side_rows = Rc::clone(&rows);
            let side_ctx = Rc::clone(&ctx);
            let side_expand = on_expand.clone();
            let theme = *k;
            col()
                .w_fit()
                .min_w_frac(1.0)
                .growth(GrowthSpec::default())
                .virtual_rows_erased(
                    rows.len(),
                    LINE_HEIGHT,
                    move |_, i| std::borrow::Cow::Owned(format!("{side}-{i}")),
                    move |_, i| {
                        let mut ctx = side_ctx.borrow_mut();
                        split_half(&side_rows[i], side, &mut ctx, &side_expand, &theme)
                    },
                )
                .virtual_row_heights_erased(move |_, i| match heights[i] {
                    DiffRow::Gap { hidden: 0, .. } => 0.0,
                    DiffRow::Gap { .. } => GAP_HEIGHT,
                    _ => LINE_HEIGHT,
                })
        } else {
            let mut inner = col().w_fit().min_w_frac(1.0);
            for row in rows.iter() {
                inner = inner.child(split_half(row, side, &mut ctx.borrow_mut(), &on_expand, k));
            }
            inner
        };
        let label = if side == "old" {
            ctx.borrow().labels.diff_old_side(&name)
        } else {
            ctx.borrow().labels.diff_new_side(&name)
        };
        let view = el()
            .role("group")
            .label(label)
            .focusable(true)
            .tab_index(0)
            .min_w(0.0)
            .scroll_x()
            .focus_ring(2.0, -2.0, k.brand);
        let view = view.child(inner);
        if side == "new" {
            // The focus ring lies inside this line.
            el().min_w(0.0).border_sides([0.0, 0.0, 0.0, 1.0], k.hairline).border_layout().child(view.w_full())
        } else {
            view
        }
    };
    let old = build_side("old", k);
    let new = build_side("new", k);
    // Narrow blocks keep both sides readable and scroll them together.
    let narrow = width <= 640.0;
    let grid = if narrow { el().w(544.0).min_w_frac(1.0) } else { el().w_full() };
    let grid =
        grid.grid_columns(&[rune::GridTrack::new(0.0, 1.0), rune::GridTrack::new(0.0, 1.0)]).child(old).child(new);
    let body = el()
        .role("group")
        .label(ctx.borrow().labels.changes_to(&name))
        .focusable(true)
        .tab_index(0)
        .w_full()
        .focus_ring(2.0, -2.0, k.brand)
        .child(grid);
    if narrow { body.scroll_x() } else { body }
}

fn unified_body(
    rows: Rc<Vec<DiffRow>>,
    virtual_rows: bool,
    ctx: Rc<RefCell<RowCtx>>,
    on_expand: Option<On<(usize, ExpandDirection)>>,
    name: String,
    k: &Theme,
) -> El {
    let inner = if virtual_rows {
        let heights = Rc::clone(&rows);
        let row_list = Rc::clone(&rows);
        let row_ctx = Rc::clone(&ctx);
        let theme = *k;
        col()
            .w_fit()
            .min_w_frac(1.0)
            .growth(GrowthSpec::default())
            .virtual_rows_erased(
                rows.len(),
                LINE_HEIGHT,
                move |_, i| std::borrow::Cow::Owned(format!("line-{i}")),
                move |_, i| {
                    let mut ctx = row_ctx.borrow_mut();
                    unified_row(&row_list[i], &mut ctx, &on_expand, &theme)
                },
            )
            .virtual_row_heights_erased(move |_, i| {
                if matches!(heights[i], DiffRow::Gap { .. }) { GAP_HEIGHT } else { LINE_HEIGHT }
            })
    } else {
        let mut inner = col().w_fit().min_w_frac(1.0);
        for row in rows.iter() {
            inner = inner.child(unified_row(row, &mut ctx.borrow_mut(), &on_expand, k));
        }
        inner
    };
    el().role("group")
        .label(ctx.borrow().labels.changes_to(&name))
        .focusable(true)
        .tab_index(0)
        .w_full()
        .scroll_x()
        .focus_ring(2.0, -2.0, k.brand)
        .child(inner)
}

fn gap_row(
    diff_row: &DiffRow,
    width: f32,
    controls: bool,
    ctx: &RowCtx,
    on_expand: &Option<On<(usize, ExpandDirection)>>,
    k: &Theme,
) -> El {
    let DiffRow::Gap { gap, hidden, up, down, header } = diff_row else { return el() };
    let anchor_key = format!("{}{}", ctx.gap_key_prefix, gap);
    let stop =
        ctx.stop.as_ref().map(|(lens, held)| FocusStop::for_diff(lens.clone(), held.as_deref(), anchor_key.clone()));
    if *hidden == 0 && header.is_none() {
        if !controls {
            return el().a11y_hidden();
        }
        return stop.and_then(|stop| stop.around(col().h(0.0), None)).unwrap_or_else(|| el().h(0.0).a11y_hidden());
    }
    let expandable = controls && (*up || *down);
    let bar = row()
        .w_full()
        .h(GAP_HEIGHT)
        .items_center()
        .border_sides([1.0, 0.0, 1.0, 0.0], k.hairline)
        .border_layout()
        .fill(k.elevated);
    if !controls {
        return bar.a11y_hidden();
    }
    let mut buttons = row().h_full().shrink().items_center().gap(2.0).px(4.0).w(width);
    let button = |icon: &'static rune::Icon, label: &str, direction: ExpandDirection, ctx_gap: usize| {
        let handler = on_expand.as_ref().map(|f| f((ctx_gap, direction)));
        let mut b = Button::icon_only(icon, label).ghost().size(Size::Xs);
        if let Some(handler) = handler {
            b = b.on_press(match &stop {
                Some(stop) => stop.on_press(handler),
                None => handler,
            });
        }
        let button = b.build(k);
        match &ctx.tips {
            Some((tips, path)) => tips.trigger(&gap_tip(direction, ctx_gap, path), button),
            None => button,
        }
    };
    if expandable && *down {
        buttons = buttons.child(button(&ARROW_LINE_DOWN, &ctx.labels.expand_down, ExpandDirection::Down, *gap));
    }
    if expandable && *up {
        buttons = buttons.child(button(&ARROW_LINE_UP, &ctx.labels.expand_up, ExpandDirection::Up, *gap));
    }
    if expandable && *hidden > EXPAND_STEP {
        buttons = buttons.child(button(&ARROWS_OUT_LINE_VERTICAL, &ctx.labels.expand_all, ExpandDirection::All, *gap));
    }
    if let Some(stop) = &stop {
        buttons = stop.before(row().h_full().shrink(), Some(buttons)).unwrap_or_else(el);
    }
    let text = header.clone().unwrap_or_else(|| ctx.labels.hidden_lines(*hidden));
    let content =
        row().h_full().items_center().fill(k.elevated).sticky_left(0.0).paint_order(1).child(buttons).child(
            el().px(8.0).min_w(0.0).shrink().child(diff_say(text, DIFF_MONO, k.text_subtle).nowrap().truncate()),
        );
    bar.child(content)
}

/// The name of the tooltip of one button that shows hidden lines.
fn gap_tip(direction: ExpandDirection, gap: usize, path: &str) -> String {
    let direction = match direction {
        ExpandDirection::Down => "down",
        ExpandDirection::Up => "up",
        ExpandDirection::All => "all",
    };
    format!("{direction}-{gap}-{path}")
}

/// Draws the tooltip of the button that is hovered or focused, if a button of this list is.
fn open_gap_tip(ui: &Ui, tips: &Tips, labels: &Labels, k: &Theme, layer: &mut Vec<El>) {
    let Some(name) = tips.open() else { return };
    let text = match name.split('-').next() {
        Some("down") => &labels.expand_down,
        Some("up") => &labels.expand_up,
        _ => &labels.expand_all,
    };
    Tooltip::new(ui, tips.key(name), text.clone()).build_overlay(k, layer);
}

fn line_number(value: Option<usize>, digits: usize, k: &Theme) -> El {
    let width = (digits + 2) as f32 * MENLO_CH;
    let text = value.map(|v| v.to_string()).unwrap_or_default();
    row()
        .w(width)
        .h_full()
        .px(8.0)
        .items_center()
        .justify_end()
        .shrink()
        .child(diff_say(text, DIFF_MONO, k.text_subtle).nowrap())
}

fn sign(type_: DiffLineType, k: &Theme) -> El {
    let (symbol, ink) = match type_ {
        DiffLineType::Add => ("+", k.text_success),
        DiffLineType::Del => ("-", k.text_danger),
        DiffLineType::Context => ("", k.text_default),
    };
    row()
        .w(20.0)
        .h_full()
        .shrink()
        .justify_center()
        .items_center()
        .a11y_hidden()
        .child(diff_say(symbol, DIFF_MONO, ink).nowrap())
}

fn gutter(type_: DiffLineType, numbers: Vec<El>, k: &Theme) -> El {
    let tone = match type_ {
        DiffLineType::Add => k.success_tint,
        DiffLineType::Del => k.danger_tint,
        DiffLineType::Context => Color::TRANSPARENT,
    };
    let inner = row().h_full().fill(tone).children(numbers).child(sign(type_, k));
    row().h_full().shrink().fill(k.base).sticky_left(0.0).paint_order(1).unselectable().child(inner)
}

fn line_code(line: &DiffLine, pair: Option<&DiffLine>, ctx: &mut RowCtx, k: &Theme) -> El {
    let tokens = ctx.highlight.tokens_for(line, k);
    let ranges = if line.kind == DiffLineType::Context {
        Vec::new()
    } else {
        match pair {
            Some(pair) => {
                let (removed, added) = if line.kind == DiffLineType::Del { (line, pair) } else { (pair, line) };
                let diff = compute_word_diff_ranges(&removed.text, &added.text);
                let selected = if line.kind == DiffLineType::Del { diff.old_ranges } else { diff.new_ranges };
                selected
                    .into_iter()
                    .map(|r| utf16_to_byte(&line.text, r.start)..utf16_to_byte(&line.text, r.end))
                    .collect()
            }
            None => Vec::new(),
        }
    };
    let mark = match line.kind {
        DiffLineType::Add => Some((fade(k.success, 0.2), k.text_success)),
        DiffLineType::Del => Some((fade(k.danger, 0.2), k.text_danger)),
        DiffLineType::Context => None,
    };
    let mut text = diff_say(line.text.clone(), DIFF_MONO, k.text_default).nowrap();
    if !tokens.is_empty() || !ranges.is_empty() {
        let mut bounds: Vec<usize> = vec![0, line.text.len()];
        for (range, _) in &tokens {
            bounds.push(range.start.min(line.text.len()));
            bounds.push(range.end.min(line.text.len()));
        }
        for range in &ranges {
            bounds.push(range.start.min(line.text.len()));
            bounds.push(range.end.min(line.text.len()));
        }
        bounds.sort_unstable();
        bounds.dedup();
        let mut spans: Vec<rune::Span> = Vec::new();
        for pair in bounds.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a >= b {
                continue;
            }
            let token = tokens.iter().find(|(r, _)| r.start <= a && r.end >= b).map(|(_, t)| *t);
            let marked = ranges.iter().any(|r| r.start <= a && r.end >= b);
            let mut color: Option<Color> = None;
            if let Some((bg, ink)) = mark
                && marked
            {
                spans.push(rune::Span::new(a, b).mono().color(ink).bg(bg, 0.0));
                continue;
            }
            if let Some(token) = token {
                color = Some(token);
            }
            if let Some(ink) = color {
                spans.push(rune::Span::new(a, b).mono().color(ink));
            }
        }
        if !spans.is_empty() {
            text = text.spans(spans).span_radius(2.0);
        }
    }
    let cue = match line.kind {
        DiffLineType::Add => Some(ctx.labels.line_added.as_str()),
        DiffLineType::Del => Some(ctx.labels.line_removed.as_str()),
        DiffLineType::Context => None,
    };
    if let Some(cue) = cue {
        match line.text.chars().next() {
            Some(first) => {
                text = text.a11y_replace(0..first.len_utf8(), format!("{cue} {first}"));
            }
            None => {
                text = text.label(format!("{cue} "));
            }
        }
    }
    row().pr(16.0).h_full().items_center().child(text)
}

fn unified_row(
    diff_row: &DiffRow,
    ctx: &mut RowCtx,
    on_expand: &Option<On<(usize, ExpandDirection)>>,
    k: &Theme,
) -> El {
    if matches!(diff_row, DiffRow::Gap { .. }) {
        let width = 2.0 * (ctx.digits + 2) as f32 * MENLO_CH + 20.0;
        return gap_row(diff_row, width, true, ctx, on_expand, k);
    }
    let DiffRow::Line { line, pair } = diff_row else { return el() };
    let tone = match line.kind {
        DiffLineType::Add => k.success_tint,
        DiffLineType::Del => k.danger_tint,
        DiffLineType::Context => Color::TRANSPARENT,
    };
    let numbers = vec![line_number(line.old_number, ctx.digits, k), line_number(line.new_number, ctx.digits, k)];
    let gut = gutter(line.kind, numbers, k);
    let code = line_code(line, pair.as_ref(), ctx, k);
    row().w_full().h(LINE_HEIGHT).fill(tone).child(gut).child(code)
}

fn split_half(
    diff_row: &DiffRow,
    side: &'static str,
    ctx: &mut RowCtx,
    on_expand: &Option<On<(usize, ExpandDirection)>>,
    k: &Theme,
) -> El {
    if matches!(diff_row, DiffRow::Gap { .. }) {
        let width = (ctx.digits + 2) as f32 * MENLO_CH + 20.0;
        return gap_row(diff_row, width, side == "old", ctx, on_expand, k);
    }
    let DiffRow::Split { left, right } = diff_row else { return el() };
    let line = if side == "old" { left } else { right };
    let Some(line) = line else {
        return empty_cell(k);
    };
    let pair = if side == "old" { right } else { left };
    let pair = if line.kind == DiffLineType::Context || pair.as_ref().is_some_and(|p| p.kind == DiffLineType::Context) {
        None
    } else {
        pair.as_ref()
    };
    let tone = match line.kind {
        DiffLineType::Add => k.success_tint,
        DiffLineType::Del => k.danger_tint,
        DiffLineType::Context => Color::TRANSPARENT,
    };
    let value = if side == "old" { line.old_number } else { line.new_number };
    let numbers = vec![line_number(value, ctx.digits, k)];
    let gut = gutter(line.kind, numbers, k);
    let code = line_code(line, pair, ctx, k);
    row().w_full().h(LINE_HEIGHT).fill(tone).child(gut).child(code)
}

fn empty_cell(k: &Theme) -> El {
    let pixels = hatch_pixels(k.hairline);
    el().w_full()
        .h(LINE_HEIGHT)
        .fill(k.base)
        .pixels_tile(&pixels, [10.0, 10.0])
        .image_filter(ImageFilter::Nearest)
        .a11y_hidden()
}

fn hatch_pixels(color: Color) -> Pixels {
    let encode = |v: f32| -> u8 {
        let v = v.clamp(0.0, 1.0);
        let s = if v <= 0.003_130_8 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (s * 255.0).round() as u8
    };
    let (r, g, b, a) = (encode(color.r), encode(color.g), encode(color.b), encode(color.a));
    let size = 20u32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let x = (px as f32 + 0.5) * 0.5;
            let y = (py as f32 + 0.5) * 0.5;
            let sum = x + y;
            let rem = sum.rem_euclid(10.0);
            let distance = rem.min(10.0 - rem);
            if distance <= std::f32::consts::FRAC_1_SQRT_2 {
                rgba.extend_from_slice(&[r, g, b, a]);
            } else {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    Pixels::from_rgba(size, size, rgba)
}

/// One file's diff in a card with its header and options menu.
///
/// ```
/// # use kumo_rune::artifacts::{ArtifactsDiff, DiffMode, DiffViewState, ExpandDirection, Labels, RenderDiffInput};
/// # use kumo_rune::Theme;
/// # struct App { diff: DiffViewState, mode: DiffMode, open: usize }
/// let state = DiffViewState::new();
/// let labels = Labels::default();
/// let _ = ArtifactsDiff::new(RenderDiffInput::default(), &labels, &state, |s: &mut App| &mut s.diff)
///     .on_mode_change(|s: &mut App, mode: DiffMode| s.mode = mode)
///     .on_expand(|s: &mut App, (_gap, _direction): (usize, ExpandDirection)| s.open += 1)
///     .build(&Theme::light(), &mut Vec::new());
/// ```
pub struct ArtifactsDiff<'a> {
    input: RenderDiffInput,
    mode: DiffMode,
    labels: &'a Labels,
    state: &'a DiffViewState,
    access: Lens<DiffViewState>,
    on_mode_change: Option<On<DiffMode>>,
    render_diff: Option<DiffRenderer>,
    render_file_icon: Option<FileIconRenderer>,
    previews: Vec<ArtifactsPreview>,
    expansions: Option<&'a HashMap<usize, Expansion>>,
    on_expand: Option<On<(usize, ExpandDirection)>>,
    width: f32,
    ui: Option<&'a Ui>,
}

impl<'a> ArtifactsDiff<'a> {
    /// `access` reaches the [`DiffViewState`] in your state.
    pub fn new<S: 'static>(
        input: RenderDiffInput,
        labels: &'a Labels,
        state: &'a DiffViewState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut DiffViewState + 'static,
    ) -> ArtifactsDiff<'a> {
        let mode = input.mode;
        ArtifactsDiff {
            input,
            mode,
            labels,
            state,
            access: lens(access),
            on_mode_change: None,
            render_diff: None,
            render_file_icon: None,
            previews: Vec::new(),
            expansions: None,
            on_expand: None,
            width: 0.0,
            ui: None,
        }
    }

    pub fn mode(mut self, mode: DiffMode) -> Self {
        self.mode = mode;
        self
    }

    /// Switches split and unified view: `.on_mode_change(|s: &mut App, mode| s.mode = mode)`.
    pub fn on_mode_change<S: 'static>(self, f: impl Fn(&mut S, DiffMode) + 'static) -> Self {
        self.on_mode_change_handler(Some(crate::base::on(f)))
    }

    pub(crate) fn on_mode_change_handler(mut self, on_mode_change: Option<On<DiffMode>>) -> Self {
        self.on_mode_change = on_mode_change;
        self
    }

    /// Draws the file's diff lines instead of the built-in viewer. The header stays drawn by the block.
    pub fn render_diff(mut self, render: Option<DiffRenderer>) -> Self {
        self.render_diff = render;
        self
    }

    /// Draws the file icon in the header, before a matching preview icon or the built-in glyph.
    pub fn render_file_icon(mut self, render: Option<FileIconRenderer>) -> Self {
        self.render_file_icon = render;
        self
    }

    /// The previews whose icons the header falls back to. Default none.
    pub fn previews(mut self, previews: Vec<ArtifactsPreview>) -> Self {
        self.previews = previews;
        self
    }

    pub fn expansions(mut self, expansions: Option<&'a HashMap<usize, Expansion>>) -> Self {
        self.expansions = expansions;
        self
    }

    /// Opens hidden lines: `.on_expand(|s: &mut App, (gap, direction)| s.open += 1)`.
    pub fn on_expand<S: 'static>(self, f: impl Fn(&mut S, (usize, ExpandDirection)) + 'static) -> Self {
        self.on_expand_handler(Some(crate::base::on(f)))
    }

    pub(crate) fn on_expand_handler(mut self, on_expand: Option<On<(usize, ExpandDirection)>>) -> Self {
        self.on_expand = on_expand;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Lets the buttons show their tooltips.
    pub fn ui(mut self, ui: Option<&'a Ui>) -> Self {
        self.ui = ui;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let labels = self.labels;
        let input = self.input;
        let mut lines_input = input.clone();
        lines_input.mode = self.mode;
        let tips = self.ui.map(|ui| {
            let tips = Tips::new(ui, "artifacts-diff-gap-".to_owned());
            open_gap_tip(ui, &tips, labels, k, layer);
            tips
        });
        let lines = if let Some(render) = &self.render_diff {
            render(&lines_input)
        } else {
            ArtifactsDiffLines::new(lines_input, labels)
                .expansions(self.expansions)
                .on_expand_handler(self.on_expand.clone())
                .width(self.width)
                .stop((self.access.clone(), self.state.focus_stop.clone()))
                .tips(tips)
                .build(k)
        };
        let mut left = row().min_w(0.0).shrink().items_center().gap(8.0).child(diff_file_icon(
            &input.path,
            16.0,
            k,
            &self.render_file_icon,
            &self.previews,
        ));
        left = left.child(diff_file_name(&input.path, input.old_path.as_deref(), labels, k));
        if let (Some(additions), Some(deletions)) = (input.additions, input.deletions) {
            left = left.child(diff_stats_text(additions, deletions, labels, k));
        }
        if input.approximate {
            left = left.child(diff_badges(true, labels, k));
        }
        let mut header = row()
            .w_full()
            .min_h(40.0)
            .items_center()
            .gap(8.0)
            .px(16.0)
            .py(6.0)
            .fill(k.elevated)
            .sticky_top(0.0)
            .paint_order(10)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
            .border_layout()
            .child(left);
        if let Some(on_change) = self.on_mode_change {
            let menu = diff_options_menu(
                &format!("artifacts-diff-options-{}", input.path),
                self.mode,
                on_change,
                None,
                None,
                labels,
                self.state,
                &self.access,
                self.ui,
                k,
                layer,
            );
            header = header.justify_between().child(row().shrink().items_center().gap(8.0).child(menu));
        }
        let header = el().w_full().fill(k.elevated).child(header);
        let card = col()
            .w_full()
            .radius(8.0)
            .clip_rounded(8.0)
            .border(1.0, k.hairline)
            .border_layout()
            .fill(k.base)
            .child(header)
            .child(lines);
        el().w_full().child(card)
    }
}

fn diff_stats_text(additions: u32, deletions: u32, labels: &Labels, k: &Theme) -> El {
    let plus = format!("+{}", count(additions as usize));
    let minus = format!("−{}", count(deletions as usize));
    let mut text = row()
        .shrink()
        .items_center()
        .gap(MENLO_CH)
        .child(say(plus, NAME_MONO, k.text_success).nowrap().a11y_hidden())
        .child(say(minus, NAME_MONO, k.text_danger).nowrap().a11y_hidden())
        .label(labels.diff_stats(additions as usize, deletions as usize));
    text = text.role("group");
    text
}

fn count(value: usize) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn diff_badges(approximate: bool, labels: &Labels, k: &Theme) -> El {
    if !approximate {
        return el();
    }
    Badge::new(format!("≈ {}", labels.approximate_diff), BadgeVariant::Secondary).build(k)
}

fn diff_file_name(path: &str, old_path: Option<&str>, labels: &Labels, k: &Theme) -> El {
    let mut name = row().min_w(0.0).shrink().items_center();
    let mut tail = say(path, NAME_MONO, k.text_default).nowrap().truncate().shrink();
    if let Some(old) = old_path.filter(|old| *old != path) {
        let rename = labels.renamed_from(old);
        name = name
            .help(rename.clone())
            .child(say(old, NAME_MONO, k.text_subtle).nowrap())
            .child(say(" → ", NAME_MONO, k.text_subtle).nowrap().a11y_hidden());
        if let Some(first) = path.chars().next() {
            tail = tail.a11y_replace(0..first.len_utf8(), format!(", {rename}, {first}"));
        }
    }
    name.child(tail)
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn diff_options_menu(
    key: &str,
    mode: DiffMode,
    on_mode_change: On<DiffMode>,
    any_expanded: Option<bool>,
    file_actions: Option<(On<()>, On<()>)>,
    labels: &Labels,
    state: &DiffViewState,
    access: &Lens<DiffViewState>,
    ui: Option<&Ui>,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    if let Some(ui) = ui {
        diff_options_menu_dropdown(
            key,
            mode,
            on_mode_change,
            any_expanded,
            file_actions,
            labels,
            state,
            access,
            ui,
            k,
            layer,
        )
    } else {
        diff_options_menu_manual(key, mode, on_mode_change, any_expanded, file_actions, labels, state, access, k, layer)
    }
}

fn diff_options_menu_dropdown(
    key: &str,
    mode: DiffMode,
    on_mode_change: On<DiffMode>,
    any_expanded: Option<bool>,
    file_actions: Option<(On<()>, On<()>)>,
    labels: &Labels,
    state: &DiffViewState,
    access: &Lens<DiffViewState>,
    ui: &Ui,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let open = state.menu.as_deref() == Some(key);
    let key_owned = key.to_owned();
    let mut trigger = Button::icon_only(&DOTS_THREE_BOLD, &labels.diff_options).ghost().size(Size::Sm).build(k);
    if open {
        trigger = trigger.fill(k.tint);
    }
    let open_key = key_owned.clone();
    let open_access = Rc::clone(access);
    let toggle: On<bool> = Rc::new(move |open| {
        let (access, key) = (Rc::clone(&open_access), open_key.clone());
        TxHandler::from_erased(move |s, _tx| {
            let state = access(s);
            if open {
                state.menu = Some(key.clone());
            } else if state.menu.as_deref() == Some(key.as_str()) {
                state.menu = None;
            }
        })
    });
    let mut menu = Dropdown::new(ui, key_owned.clone(), labels.diff_options.clone(), open).on_open_handler(toggle);
    let unified = mode == DiffMode::Unified;
    let split = mode == DiffMode::Split;
    let mut radio = Vec::new();
    for (label, selected, target) in
        [(labels.diff_unified.clone(), unified, DiffMode::Unified), (labels.diff_split.clone(), split, DiffMode::Split)]
    {
        let change = on_mode_change.clone();
        let press = TxHandler::from_erased(move |s, tx| {
            change(target).call(s, tx);
        });
        radio.push(DropdownItem::new(label).radio(selected).on_press(press));
    }
    menu = menu.radio_group(radio);
    if let Some((expand_all, collapse_all)) = file_actions {
        menu = menu.separator();
        let expanded = any_expanded.unwrap_or(false);
        let label = if expanded { &labels.collapse_all_files } else { &labels.expand_all_files };
        let action = if expanded { collapse_all } else { expand_all };
        let press = TxHandler::from_erased(move |s, tx| {
            action(()).call(s, tx);
        });
        menu = menu.item(DropdownItem::new(label.clone()).on_press(press));
    }
    let trigger = menu.build(trigger, k, layer);
    Tooltip::new(ui, format!("{key_owned}-tip"), labels.diff_options.clone()).disabled(open).build(trigger, k, layer)
}

fn diff_options_menu_manual(
    key: &str,
    mode: DiffMode,
    on_mode_change: On<DiffMode>,
    any_expanded: Option<bool>,
    file_actions: Option<(On<()>, On<()>)>,
    labels: &Labels,
    state: &DiffViewState,
    access: &Lens<DiffViewState>,
    k: &Theme,
    layer: &mut Vec<El>,
) -> El {
    let open = state.menu.as_deref() == Some(key);
    let key_owned = key.to_owned();
    let trigger_key = key_owned.clone();
    let trigger_access = Rc::clone(access);
    let mut trigger = Button::icon_only(&DOTS_THREE_BOLD, &labels.diff_options)
        .ghost()
        .size(Size::Sm)
        .on_press(TxHandler::from_erased(move |s, _tx| {
            trigger_access(s).menu = Some(trigger_key.clone());
        }))
        .build(k)
        .press_on_return();
    if open {
        trigger = trigger.fill(k.tint);
    }
    let close_key = key_owned.clone();
    let close_access = Rc::clone(access);
    let close = TxHandler::from_erased(move |s, _tx| {
        let state = close_access(s);
        if state.menu.as_deref() == Some(close_key.as_str()) {
            state.menu = None;
        }
    });
    let mut pop = headless::Popover::new(key_owned.clone())
        .open(open)
        .role("menu")
        .label(labels.diff_options.clone())
        .has_popup(Some(HasPopup::Menu))
        .trigger(trigger)
        .floating(FloatingPlacement::new(Placement::BottomEnd).gap(8.0))
        .on_close_handler(closes_popup(close.clone()));
    if open {
        let mut rows = col().w_full().padding(6.0);
        let mut at = 0usize;
        let mut count_items = 2 + usize::from(file_actions.is_some());
        let mut items = vec![
            (labels.diff_unified.clone(), mode == DiffMode::Unified, Some(DiffMode::Unified)),
            (labels.diff_split.clone(), mode == DiffMode::Split, Some(DiffMode::Split)),
        ];
        let _ = &mut items;
        for (label, checked, target) in items {
            let target = target.unwrap_or(DiffMode::Unified);
            let change = on_mode_change.clone();
            let press = TxHandler::from_erased(move |s, tx| {
                change(target).call(s, tx);
            });
            rows = rows.child(menu_item_el(&label, &key_owned, at, count_items, Some(checked), Some(press), k));
            at += 1;
        }
        if let Some((expand_all, collapse_all)) = file_actions {
            rows = rows.child(el().h(1.0).my(4.0).mx(-4.0).fill(k.hairline).role("separator"));
            let expanded = any_expanded.unwrap_or(false);
            let label = if expanded { &labels.collapse_all_files } else { &labels.expand_all_files };
            let action = if expanded { collapse_all } else { expand_all };
            let close = close.clone();
            let press = TxHandler::from_erased(move |mut s, tx| {
                close.call(s.reborrow(), tx);
                action(()).call(s, tx);
            });
            rows = rows.child(menu_item_el(label, &key_owned, at, count_items, None, Some(press), k));
            let _ = &mut count_items;
        }
        let view = col().w_full().shrink().radius(8.0).scroll(ScrollSpec::default()).child(rows);
        let surface =
            ringed(col().min_w(144.0).radius(8.0).fill(k.control), 1.0, k.line, SHADOW_LG).focus_group().child(view);
        pop = pop.content(popup_below(surface, true, 8.0, 33.0 * count_items as f32 + 12.0, 0.95));
    }
    pop.build(layer)
}

fn menu_item_el(
    label: &str,
    key: &str,
    at: usize,
    count_items: usize,
    checked: Option<bool>,
    press: Option<TxHandler>,
    k: &Theme,
) -> El {
    let ink = k.text_default;
    let mut visual = still(row())
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(6.0)
        .unselectable()
        .w_full()
        .radius(6.0)
        .focus_highlight(k.tint)
        .no_focus_ring()
        .child(say(label, BASE, ink).a11y_hidden().grow(1.0).shrink());
    if checked == Some(true) {
        visual = visual.fill(k.tint).child(glyph(&crate::icons::CHECK, 16.0, ink));
    }
    let mut item = headless::MenuItem::new(at.to_string(), label.to_owned()).visual(visual);
    if let Some(checked) = checked {
        item = item.radio(checked);
    }
    let e = item
        .build_menu_item(format!("{key}-item-{at}"), at == 0)
        .position_in_set(at + 1, count_items)
        .press_on_return();
    if let Some(press) = press { e.on_press(press) } else { e }
}

/// The diff toolbar: file count, totals and the options menu.
pub struct ArtifactsDiffToolbar<'a> {
    files: &'a [DiffFile],
    stats: Option<DiffStats>,
    truncated: bool,
    omitted_files: Option<usize>,
    mode: DiffMode,
    on_mode_change: Option<On<DiffMode>>,
    any_expanded: bool,
    on_expand_all: Option<On<()>>,
    on_collapse_all: Option<On<()>>,
    leading: Option<El>,
    hide_controls: bool,
    width: f32,
    labels: &'a Labels,
    menu_key: String,
    state: &'a DiffViewState,
    access: Lens<DiffViewState>,
    ui: Option<&'a Ui>,
}

impl<'a> ArtifactsDiffToolbar<'a> {
    /// `access` reaches the [`DiffViewState`] in your state.
    pub fn new<S: 'static>(
        files: &'a [DiffFile],
        mode: DiffMode,
        labels: &'a Labels,
        state: &'a DiffViewState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut DiffViewState + 'static,
    ) -> ArtifactsDiffToolbar<'a> {
        ArtifactsDiffToolbar::from_lens(files, mode, labels, state, lens(access))
    }

    fn from_lens(
        files: &'a [DiffFile],
        mode: DiffMode,
        labels: &'a Labels,
        state: &'a DiffViewState,
        access: Lens<DiffViewState>,
    ) -> ArtifactsDiffToolbar<'a> {
        ArtifactsDiffToolbar {
            files,
            stats: None,
            truncated: false,
            omitted_files: None,
            mode,
            on_mode_change: None,
            any_expanded: false,
            on_expand_all: None,
            on_collapse_all: None,
            leading: None,
            hide_controls: false,
            width: 1024.0,
            labels,
            menu_key: "artifacts-diff-list-options".into(),
            state,
            access,
            ui: None,
        }
    }

    pub fn stats(mut self, stats: Option<DiffStats>) -> Self {
        self.stats = stats;
        self
    }

    pub fn truncated(mut self, truncated: bool) -> Self {
        self.truncated = truncated;
        self
    }

    pub fn omitted_files(mut self, omitted_files: Option<usize>) -> Self {
        self.omitted_files = omitted_files;
        self
    }

    pub(crate) fn on_mode_change_handler(mut self, on_mode_change: Option<On<DiffMode>>) -> Self {
        self.on_mode_change = on_mode_change;
        self
    }

    pub fn any_expanded(mut self, any_expanded: bool) -> Self {
        self.any_expanded = any_expanded;
        self
    }

    pub(crate) fn on_expand_all_handler(mut self, on_expand_all: Option<On<()>>) -> Self {
        self.on_expand_all = on_expand_all;
        self
    }

    pub(crate) fn on_collapse_all_handler(mut self, on_collapse_all: Option<On<()>>) -> Self {
        self.on_collapse_all = on_collapse_all;
        self
    }

    pub fn leading(mut self, leading: Option<El>) -> Self {
        self.leading = leading;
        self
    }

    pub fn hide_controls(mut self, hide_controls: bool) -> Self {
        self.hide_controls = hide_controls;
        self
    }

    /// The width the block lays itself out in, for its narrow layout. Default 1024.
    pub fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    pub fn menu_key(mut self, menu_key: impl Into<String>) -> Self {
        self.menu_key = menu_key.into();
        self
    }

    /// Lets the buttons show their tooltips.
    pub fn ui(mut self, ui: Option<&'a Ui>) -> Self {
        self.ui = ui;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let labels = self.labels;
        let totals = self.stats.unwrap_or_else(|| DiffStats {
            files_changed: self.files.len(),
            additions: self.files.iter().map(|f| f.additions).sum(),
            deletions: self.files.iter().map(|f| f.deletions).sum(),
        });
        let file_count = if !self.truncated {
            labels.files_changed(totals.files_changed)
        } else if let Some(omitted) = self.omitted_files.filter(|&n| n != 0) {
            labels.files_changed(self.files.len() + omitted)
        } else {
            labels.files_changed_at_least(self.files.len())
        };
        let has_leading = self.leading.is_some();
        let narrow = self.width < 640.0;
        let mut bar = row()
            .w_full()
            .min_h(40.0)
            .shrink()
            .flex_wrap()
            .items_center()
            .gaps(6.0, 12.0)
            .px(16.0)
            .border_sides([0.0, 0.0, 1.0, 0.0], k.hairline)
            .border_layout();
        if !has_leading {
            bar = bar.pt(6.0).pb(6.0);
        }
        if let Some(leading) = self.leading {
            bar = bar.child(leading);
        }
        if !self.hide_controls {
            let left = row()
                .shrink()
                .items_center()
                .gap(12.0)
                .child(say(file_count, weight(XS, 500.0), k.text_default).nowrap())
                .child(diff_stats_text(totals.additions, totals.deletions, labels, k));
            let mut controls = row().items_center().gap(12.0);
            if has_leading {
                controls = controls.pt(6.0).pb(6.0);
            }
            let menu = self.on_mode_change.map(|on_change| {
                let actions = self.on_expand_all.zip(self.on_collapse_all).filter(|_| !self.files.is_empty());
                diff_options_menu(
                    &self.menu_key,
                    self.mode,
                    on_change,
                    Some(self.any_expanded),
                    actions,
                    labels,
                    self.state,
                    &self.access,
                    self.ui,
                    k,
                    layer,
                )
            });
            match (menu, has_leading) {
                (Some(menu), false) => {
                    controls = controls.w_full().min_w(0.0).justify_between().child(left).child(menu);
                    bar = bar.child(controls);
                }
                (Some(menu), true) if narrow => {
                    controls = controls.w_full().min_w(0.0).justify_between().child(left).child(menu);
                    bar = bar.child(controls);
                }
                (Some(menu), true) => {
                    controls = controls.min_w(0.0).child(left).child(menu);
                    bar = bar.child(el().grow(1.0)).child(controls);
                }
                (None, false) => {
                    bar = bar.child(left);
                }
                (None, true) => {
                    bar = bar.child(el().grow(1.0)).child(left);
                }
            }
        }
        el().w_full().child(bar)
    }
}

fn diff_input(file: &DiffFile, mode: DiffMode) -> RenderDiffInput {
    RenderDiffInput {
        path: file.path.clone(),
        old_path: file.old_path.clone(),
        status: file.status,
        kind: if file.is_binary { DiffFileKind::Binary } else { file.kind },
        patch: Some(file.patch.clone()),
        old_contents: file.old_file.as_ref().map(|f| f.contents.clone()),
        new_contents: file.new_file.as_ref().map(|f| f.contents.clone()),
        old_mode: file.old_mode.clone(),
        new_mode: file.new_mode.clone(),
        additions: Some(file.additions),
        deletions: Some(file.deletions),
        approximate: file.approximate,
        mode,
    }
}

#[allow(clippy::too_many_arguments)]
fn file_card(
    file: &DiffFile,
    expanded: bool,
    is_last: bool,
    mode: DiffMode,
    labels: &Labels,
    on_toggle: &Option<On<String>>,
    expansions: &HashMap<(String, usize), Expansion>,
    on_expand: &Option<On<(String, usize, ExpandDirection)>>,
    width: f32,
    tips: &Option<Tips>,
    stop: &(Lens<DiffViewState>, Option<String>),
    render_diff: &Option<DiffRenderer>,
    render_file_icon: &Option<FileIconRenderer>,
    previews: &[ArtifactsPreview],
    k: &Theme,
) -> El {
    let caret = if expanded { &crate::icons::CARET_DOWN } else { &crate::icons::CARET_RIGHT };
    let toggle = on_toggle.as_ref().map(|f| f(file.path.clone()));
    let mut button = row()
        .min_w(0.0)
        .shrink()
        .grow(1.0)
        .items_center()
        .gap(8.0)
        .radius(4.0)
        .cursor(Cursor::Pointer)
        .unselectable()
        .role("button")
        .expanded(expanded)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, -2.0, k.brand)
        .focus_ring_radius(4.0)
        .child(glyph(caret, 13.0, k.text_subtle))
        .child(diff_file_icon(&file.path, 16.0, k, render_file_icon, previews))
        .child(diff_file_name(&file.path, file.old_path.as_deref(), labels, k));
    if let Some(toggle) = toggle {
        button = button.on_press(toggle);
    }
    let mut header = row()
        .w_full()
        .min_h(40.0)
        .items_center()
        .gap(8.0)
        .px(16.0)
        .py(6.0)
        .fill(k.elevated)
        .sticky_top(0.0)
        .paint_order(10);
    if expanded || !is_last {
        header = header.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout();
    }
    header = header.child(button);
    if file.approximate {
        header = header.child(diff_badges(true, labels, k));
    }
    header = header.child(diff_stats_text(file.additions, file.deletions, labels, k));
    let mut card = col().w_full().fill(k.base).child(header);
    if expanded {
        let mut map = HashMap::new();
        for ((path, gap), expansion) in expansions {
            if path == &file.path {
                map.insert(*gap, expansion.clone());
            }
        }
        let handler: Option<On<(usize, ExpandDirection)>> = on_expand.as_ref().map(|f| {
            let path = file.path.clone();
            let f = Rc::clone(f);
            let erased: On<(usize, ExpandDirection)> =
                Rc::new(move |(gap, dir): (usize, ExpandDirection)| f((path.clone(), gap, dir)));
            erased
        });
        let input = diff_input(file, mode);
        let lines = if let Some(render) = render_diff {
            render(&input)
        } else {
            ArtifactsDiffLines::new(input, labels)
                .expansions(Some(&map))
                .on_expand_handler(handler)
                .width(width)
                .tips(tips.clone())
                .stop(stop.clone())
                .build(k)
        };
        let mut body = col().w_full().child(lines);
        if !is_last {
            body = body.border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout();
        }
        card = card.child(body);
    }
    el().w_full().shrink_by(0.0).child(card)
}

/// Every changed file of a commit or compare, with totals, expansion and the layout switch.
///
/// ```
/// # use kumo_rune::artifacts::{ArtifactsDiffList, DiffFile, DiffMode, DiffViewState, Labels};
/// # use kumo_rune::Theme;
/// # struct App { diff: DiffViewState, mode: DiffMode, open: bool, open_path: Option<String> }
/// let files = [DiffFile::default()];
/// let state = DiffViewState::new();
/// let labels = Labels::default();
/// let _ = ArtifactsDiffList::new(&files, DiffMode::Split, &labels, &state, |s: &mut App| &mut s.diff)
///     .on_mode_change(|s: &mut App, mode: DiffMode| s.mode = mode)
///     .on_toggle(|s: &mut App, path: String| s.open_path = Some(path))
///     .on_expand_all(|s: &mut App| s.open = true)
///     .on_collapse_all(|s: &mut App| s.open = false)
///     .build(&Theme::light(), &mut Vec::new());
/// ```
pub struct ArtifactsDiffList<'a> {
    files: &'a [DiffFile],
    mode: DiffMode,
    on_mode_change: Option<On<DiffMode>>,
    stats: Option<DiffStats>,
    truncated: bool,
    omitted_files: Option<usize>,
    expanded: Option<&'a HashSet<String>>,
    on_toggle: Option<On<String>>,
    on_expand_all: Option<On<()>>,
    on_collapse_all: Option<On<()>>,
    jump_to_path: Option<String>,
    hide_toolbar: bool,
    labels: &'a Labels,
    render_diff: Option<DiffRenderer>,
    render_file_icon: Option<FileIconRenderer>,
    previews: Vec<ArtifactsPreview>,
    width: f32,
    list_key: String,
    forced_open: Option<String>,
    state: &'a DiffViewState,
    access: Lens<DiffViewState>,
    ui: Option<&'a Ui>,
}

impl<'a> ArtifactsDiffList<'a> {
    /// `access` reaches the [`DiffViewState`] in your state.
    pub fn new<S: 'static>(
        files: &'a [DiffFile],
        mode: DiffMode,
        labels: &'a Labels,
        state: &'a DiffViewState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut DiffViewState + 'static,
    ) -> ArtifactsDiffList<'a> {
        ArtifactsDiffList::from_lens(files, mode, labels, state, lens(access))
    }

    pub(super) fn from_lens(
        files: &'a [DiffFile],
        mode: DiffMode,
        labels: &'a Labels,
        state: &'a DiffViewState,
        access: Lens<DiffViewState>,
    ) -> ArtifactsDiffList<'a> {
        ArtifactsDiffList {
            files,
            mode,
            on_mode_change: None,
            stats: None,
            truncated: false,
            omitted_files: None,
            expanded: None,
            on_toggle: None,
            on_expand_all: None,
            on_collapse_all: None,
            jump_to_path: None,
            hide_toolbar: false,
            labels,
            render_diff: None,
            render_file_icon: None,
            previews: Vec::new(),
            width: 0.0,
            list_key: "artifacts-diff-list".into(),
            forced_open: None,
            state,
            access,
            ui: None,
        }
    }

    pub fn mode(mut self, mode: DiffMode) -> Self {
        self.mode = mode;
        self
    }

    /// Switches split and unified view: `.on_mode_change(|s: &mut App, mode| s.mode = mode)`.
    pub fn on_mode_change<S: 'static>(self, f: impl Fn(&mut S, DiffMode) + 'static) -> Self {
        self.on_mode_change_handler(Some(crate::base::on(f)))
    }

    pub(crate) fn on_mode_change_handler(mut self, on_mode_change: Option<On<DiffMode>>) -> Self {
        self.on_mode_change = on_mode_change;
        self
    }

    pub fn stats(mut self, stats: Option<DiffStats>) -> Self {
        self.stats = stats;
        self
    }

    pub fn truncated(mut self, truncated: bool) -> Self {
        self.truncated = truncated;
        self
    }

    pub fn omitted_files(mut self, omitted_files: Option<usize>) -> Self {
        self.omitted_files = omitted_files;
        self
    }

    pub fn expanded(mut self, expanded: Option<&'a HashSet<String>>) -> Self {
        self.expanded = expanded;
        self
    }

    /// Opens or closes a file: `.on_toggle(|s: &mut App, path| s.open.insert(path))`.
    pub fn on_toggle<S: 'static>(self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.on_toggle_handler(Some(crate::base::on(f)))
    }

    pub(crate) fn on_toggle_handler(mut self, on_toggle: Option<On<String>>) -> Self {
        self.on_toggle = on_toggle;
        self
    }

    /// Expands every file: `.on_expand_all(|s: &mut App| s.open_all = true)`.
    pub fn on_expand_all<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_expand_all_handler(Some(crate::base::on(move |s: &mut S, ()| f(s))))
    }

    pub(crate) fn on_expand_all_handler(mut self, on_expand_all: Option<On<()>>) -> Self {
        self.on_expand_all = on_expand_all;
        self
    }

    /// Collapses every file: `.on_collapse_all(|s: &mut App| s.open_all = false)`.
    pub fn on_collapse_all<S: 'static>(self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_collapse_all_handler(Some(crate::base::on(move |s: &mut S, ()| f(s))))
    }

    pub(crate) fn on_collapse_all_handler(mut self, on_collapse_all: Option<On<()>>) -> Self {
        self.on_collapse_all = on_collapse_all;
        self
    }

    /// Opens the file at `jump_to_path`, or closes that card when `None`, and scrolls the card to
    /// the top of the list whenever the value changes.
    /// Opens the file at `jump_to_path`, or closes that card when `None`, and scrolls the card to
    /// the top of the list whenever the value changes.
    pub fn jump_to_path(mut self, jump_to_path: Option<String>) -> Self {
        self.jump_to_path = jump_to_path;
        self
    }

    pub fn hide_toolbar(mut self, hide_toolbar: bool) -> Self {
        self.hide_toolbar = hide_toolbar;
        self
    }

    pub fn labels(self, labels: &'a Labels) -> Self {
        let mut this = self;
        this.labels = labels;
        this
    }

    /// Draws each file's diff lines instead of the built-in viewer. File headers stay drawn by the list.
    pub fn render_diff(mut self, render: Option<DiffRenderer>) -> Self {
        self.render_diff = render;
        self
    }

    /// Draws file icons in headers and the changed-files tree, before preview icons and built-in glyphs.
    pub fn render_file_icon(mut self, render: Option<FileIconRenderer>) -> Self {
        self.render_file_icon = render;
        self
    }

    /// The previews whose icons file headers and the changed-files tree fall back to. Default none.
    pub fn previews(mut self, previews: Vec<ArtifactsPreview>) -> Self {
        self.previews = previews;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn list_key(mut self, list_key: impl Into<String>) -> Self {
        self.list_key = list_key.into();
        self
    }

    /// A file the browser selected, shown open until someone collapses it.
    pub fn forced_open(mut self, forced_open: Option<String>) -> Self {
        self.forced_open = forced_open;
        self
    }

    /// Lets the buttons show their tooltips.
    pub fn ui(mut self, ui: Option<&'a Ui>) -> Self {
        self.ui = ui;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        self.build_inner(k, layer, false)
    }

    fn build_inner(self, k: &Theme, layer: &mut Vec<El>, browser: bool) -> El {
        let labels = self.labels;
        let files = self.files;
        let mut expanded: HashSet<String> = match self.expanded {
            Some(set) => set.clone(),
            None => initially_expanded(files),
        };
        if let Some(jump) = &self.jump_to_path {
            expanded.insert(jump.clone());
        }
        let forced_open = self.forced_open.clone();
        let any_expanded = !expanded.is_empty() || forced_open.is_some();
        let on_toggle: Option<On<String>> = self.on_toggle.clone().map(|f| {
            let access = Rc::clone(&self.access);
            let wrapped: On<String> = Rc::new(move |path: String| {
                let closed = path.clone();
                let handler = f(path);
                let access = Rc::clone(&access);
                TxHandler::from_erased(move |mut s, tx| {
                    let state = access(s.reborrow());
                    state.browser.selected = None;
                    state.expansions.open.retain(|(open, _), _| *open != closed);
                    handler.call(s, tx);
                })
            });
            wrapped
        });
        let on_collapse_all: Option<On<()>> = self.on_collapse_all.clone().map(|f| {
            let access = Rc::clone(&self.access);
            let wrapped: On<()> = Rc::new(move |()| {
                let handler = f(());
                let access = Rc::clone(&access);
                TxHandler::from_erased(move |mut s, tx| {
                    let state = access(s.reborrow());
                    state.browser.selected = None;
                    state.expansions.open.clear();
                    handler.call(s, tx);
                })
            });
            wrapped
        });
        let signature = files_signature(files);
        let no_expansions = HashMap::new();
        let expansions =
            if self.state.expansions.files == signature { &self.state.expansions.open } else { &no_expansions };
        let on_expand = Some(expand_handler(&self.access, signature));
        let mut list = col().w_full().min_w(0.0).gap(0.0).key(self.list_key.clone());
        if browser {
            list = list
                .min_h(0.0)
                .grow(1.0)
                .scroll(ScrollSpec::default())
                .overscroll_behavior(rune::OverscrollBehavior::Contain);
        }
        if !self.hide_toolbar {
            list = list.child(
                ArtifactsDiffToolbar::from_lens(files, self.mode, labels, self.state, Rc::clone(&self.access))
                    .stats(self.stats)
                    .truncated(self.truncated)
                    .omitted_files(self.omitted_files)
                    .on_mode_change_handler(self.on_mode_change.clone())
                    .any_expanded(any_expanded)
                    .on_expand_all_handler(self.on_expand_all.clone())
                    .on_collapse_all_handler(on_collapse_all.clone())
                    .ui(self.ui)
                    .width(self.width)
                    .build(k, layer),
            );
        }
        if self.truncated {
            list = list.child(
                el().w_full().border_sides([0.0, 0.0, 1.0, 0.0], k.hairline).border_layout().px(16.0).py(8.0).child(
                    say_pretty(labels.diff_truncated(files.len(), self.omitted_files), XS, k.text_subtle).wrap(),
                ),
            );
        }
        let tips = self.ui.map(|ui| {
            let tips = Tips::new(ui, format!("{}-gap-", self.list_key));
            open_gap_tip(ui, &tips, labels, k, layer);
            tips
        });
        let stop = (self.access.clone(), self.state.focus_stop.clone());
        if files.len() > VIRTUALIZE_FILES {
            let files_owned: Rc<Vec<DiffFile>> = Rc::new(files.to_vec());
            let mut forced_set = expanded.clone();
            if let Some(path) = &forced_open {
                forced_set.insert(path.clone());
            }
            let expanded_owned: Rc<HashSet<String>> = Rc::new(forced_set);
            let labels_owned: Rc<Labels> = Rc::new(labels.clone());
            let toggle = on_toggle.clone();
            let expansions_owned: Rc<HashMap<(String, usize), Expansion>> = Rc::new(expansions.clone());
            let on_expand = on_expand.clone();
            let mode = self.mode;
            let width = self.width;
            let theme = *k;
            let card_tips = tips.clone();
            let card_stop = stop.clone();
            let count = files.len();
            let key_files = Rc::clone(&files_owned);
            let cards = col().w_full().growth(GrowthSpec::default()).virtual_rows_erased(
                count,
                HEADER_HEIGHT,
                move |_s, i| std::borrow::Cow::Owned(format!("vrow-{}", key_files[i].path)),
                move |_s, i| {
                    let file = &files_owned[i];
                    let open = expanded_owned.contains(&file.path);
                    let card = file_card(
                        file,
                        open,
                        i == count - 1,
                        mode,
                        &labels_owned,
                        &toggle,
                        &expansions_owned,
                        &on_expand,
                        width,
                        &card_tips,
                        &card_stop,
                        &self.render_diff,
                        &self.render_file_icon,
                        &self.previews,
                        &theme,
                    );
                    card.key(format!("diff-file-{i}"))
                },
            );
            list = list.child(cards);
        } else {
            for (index, file) in files.iter().enumerate() {
                let open = expanded.contains(&file.path) || forced_open.as_deref() == Some(file.path.as_str());
                let card = file_card(
                    file,
                    open,
                    index == files.len() - 1,
                    self.mode,
                    labels,
                    &on_toggle,
                    expansions,
                    &on_expand,
                    self.width,
                    &tips,
                    &stop,
                    &self.render_diff,
                    &self.render_file_icon,
                    &self.previews,
                    k,
                );
                list = list.child(card.key(format!("diff-file-{index}")));
            }
        }
        let moves = self.state.pending_scroll.is_some() || self.jump_to_path != self.state.jump_seen;
        let probe = diff_scroll_probe(
            &self.access,
            &self.list_key,
            Rc::new(files.iter().map(|file| file.path.clone()).collect()),
            self.jump_to_path.clone(),
            browser,
            moves,
        );
        list.child(probe)
    }
}

/// The invisible probe a diff list lays out: when `jump_to_path` changes, or the changed-files
/// tree picks a path, it scrolls the card's top to the list's top.
fn diff_scroll_probe(
    access: &Lens<DiffViewState>,
    list_key: &str,
    paths: Rc<Vec<String>>,
    jump: Option<String>,
    browser: bool,
    moves: bool,
) -> El {
    let probe_access = Rc::clone(access);
    let probe_list = list_key.to_owned();
    el().key(format!("{list_key}-scroll-probe"))
        .absolute(0.0, 0.0)
        .size(if moves { 2.0 } else { 1.0 }, 1.0)
        .inert()
        .a11y_hidden()
        .on_layout_handler(LayoutHandler::from_erased(move |mut s, _rect, tx| {
            let state = probe_access(s.reborrow());
            let mut target: Option<String> = None;
            if jump != state.jump_seen {
                state.jump_seen = jump.clone();
                target = jump.clone();
            }
            if let Some(path) = state.pending_scroll.take() {
                target = Some(path);
            }
            let Some(path) = target else { return };
            let Some(index) = paths.iter().position(|candidate| candidate == &path) else { return };
            let card_key = format!("diff-file-{index}");
            if !browser {
                tx.scroll_into_view(card_key);
                return;
            }
            let list_key = probe_list.clone();
            let card_outer = card_key.clone();
            tx.read_scroll_offset_erased(list_key.clone(), move |_s, pos, tx| {
                let Some(pos) = pos else { return };
                let offset = pos.offset[1].max(0.0);
                let card_key = card_outer.clone();
                let list_key = list_key.clone();
                tx.read_layout_erased(list_key.clone(), move |_s, viewport, tx| {
                    let Some(viewport) = viewport else { return };
                    let card_key = card_key.clone();
                    let list_key = list_key.clone();
                    tx.read_layout_erased(card_key, move |_s, target, tx| {
                        let Some(target) = target else { return };
                        let y = (offset + (target[1] - viewport[1])).max(0.0);
                        tx.scroll_to_instant(list_key, 0.0, y);
                    });
                });
            });
        }))
}

/// The changed-files tree beside the diff list on wide screens.
///
/// ```
/// # use kumo_rune::artifacts::{ArtifactsDiffBrowser, DiffFile, DiffMode, DiffViewState, Labels};
/// # use kumo_rune::Theme;
/// # struct App { diff: DiffViewState, mode: DiffMode, open: bool, open_path: Option<String> }
/// let files = [DiffFile::default()];
/// let state = DiffViewState::new();
/// let labels = Labels::default();
/// let _ = ArtifactsDiffBrowser::new(&files, DiffMode::Split, &labels, &state, |s: &mut App| &mut s.diff)
///     .on_mode_change(|s: &mut App, mode: DiffMode| s.mode = mode)
///     .on_toggle(|s: &mut App, path: String| s.open_path = Some(path))
///     .on_expand_all(|s: &mut App| s.open = true)
///     .on_collapse_all(|s: &mut App| s.open = false)
///     .build(&Theme::light(), &mut Vec::new());
/// ```
pub struct ArtifactsDiffBrowser<'a, S: 'static> {
    list: ArtifactsDiffList<'a>,
    width: f32,
    browser_key: String,
    state: &'a DiffViewState,
    access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut DiffViewState>,
}

impl<'a, S: 'static> ArtifactsDiffBrowser<'a, S> {
    /// `access` reaches the [`DiffViewState`] in your state.
    pub fn new(
        files: &'a [DiffFile],
        mode: DiffMode,
        labels: &'a Labels,
        state: &'a DiffViewState,
        access: impl for<'b> Fn(&'b mut S) -> &'b mut DiffViewState + 'static,
    ) -> ArtifactsDiffBrowser<'a, S> {
        let access: Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut DiffViewState> = Rc::new(access);
        let list_access = Rc::clone(&access);
        ArtifactsDiffBrowser {
            list: ArtifactsDiffList::from_lens(files, mode, labels, state, lens(move |s: &mut S| list_access(s))),
            width: 0.0,
            browser_key: "artifacts-diff-browser".into(),
            state,
            access,
        }
    }

    pub fn mode(mut self, mode: DiffMode) -> Self {
        self.list = self.list.mode(mode);
        self
    }

    /// Switches split and unified view: `.on_mode_change(|s: &mut App, mode| s.mode = mode)`.
    pub fn on_mode_change(mut self, f: impl Fn(&mut S, DiffMode) + 'static) -> Self {
        self.list = self.list.on_mode_change_handler(Some(crate::base::on(f)));
        self
    }

    pub(crate) fn on_mode_change_handler(mut self, on_mode_change: Option<On<DiffMode>>) -> Self {
        self.list = self.list.on_mode_change_handler(on_mode_change);
        self
    }

    pub fn stats(mut self, stats: Option<DiffStats>) -> Self {
        self.list = self.list.stats(stats);
        self
    }

    pub fn truncated(mut self, truncated: bool) -> Self {
        self.list = self.list.truncated(truncated);
        self
    }

    pub fn omitted_files(mut self, omitted_files: Option<usize>) -> Self {
        self.list = self.list.omitted_files(omitted_files);
        self
    }

    pub fn expanded(mut self, expanded: Option<&'a HashSet<String>>) -> Self {
        self.list = self.list.expanded(expanded);
        self
    }

    /// Opens or closes a file: `.on_toggle(|s: &mut App, path| s.open.insert(path))`.
    pub fn on_toggle(mut self, f: impl Fn(&mut S, String) + 'static) -> Self {
        self.list = self.list.on_toggle_handler(Some(crate::base::on(f)));
        self
    }

    pub(crate) fn on_toggle_handler(mut self, on_toggle: Option<On<String>>) -> Self {
        self.list = self.list.on_toggle_handler(on_toggle);
        self
    }

    /// Expands every file: `.on_expand_all(|s: &mut App| s.open_all = true)`.
    pub fn on_expand_all(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.list = self.list.on_expand_all_handler(Some(crate::base::on(move |s: &mut S, ()| f(s))));
        self
    }

    pub(crate) fn on_expand_all_handler(mut self, on_expand_all: Option<On<()>>) -> Self {
        self.list = self.list.on_expand_all_handler(on_expand_all);
        self
    }

    /// Collapses every file: `.on_collapse_all(|s: &mut App| s.open_all = false)`.
    pub fn on_collapse_all(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.list = self.list.on_collapse_all_handler(Some(crate::base::on(move |s: &mut S, ()| f(s))));
        self
    }

    pub(crate) fn on_collapse_all_handler(mut self, on_collapse_all: Option<On<()>>) -> Self {
        self.list = self.list.on_collapse_all_handler(on_collapse_all);
        self
    }

    pub fn jump_to_path(mut self, jump_to_path: Option<String>) -> Self {
        self.list = self.list.jump_to_path(jump_to_path);
        self
    }

    pub fn hide_toolbar(mut self, hide_toolbar: bool) -> Self {
        self.list = self.list.hide_toolbar(hide_toolbar);
        self
    }

    /// Draws each file's diff lines instead of the built-in viewer. File headers stay drawn by the browser.
    pub fn render_diff(mut self, render: Option<DiffRenderer>) -> Self {
        self.list = self.list.render_diff(render);
        self
    }

    /// Draws file icons in headers and the changed-files tree, before preview icons and built-in glyphs.
    pub fn render_file_icon(mut self, render: Option<FileIconRenderer>) -> Self {
        self.list = self.list.render_file_icon(render);
        self
    }

    /// The previews whose icons file headers and the changed-files tree fall back to. Default none.
    pub fn previews(mut self, previews: Vec<ArtifactsPreview>) -> Self {
        self.list = self.list.previews(previews);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self.list = self.list.width(width);
        self
    }

    pub fn browser_key(mut self, key: impl Into<String>) -> Self {
        self.browser_key = key.into();
        self
    }

    /// Lets the buttons show their tooltips.
    pub fn ui(mut self, ui: Option<&'a Ui>) -> Self {
        self.list = self.list.ui(ui);
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let labels = self.list.labels;
        let files = self.list.files;
        let nav = files.len() > 1 && self.width >= 1024.0;
        let paths: Vec<String> = files.iter().map(|f| f.path.clone()).collect();
        let files_key = paths.join("\n");
        let list_key = format!("{}-list", self.browser_key);
        let memory = self.state.browser.for_key(&files_key);
        let selected = memory.selected.clone();
        let list_access = Rc::clone(&self.list.access);
        let render_file_icon = self.list.render_file_icon.clone();
        let previews = self.list.previews.clone();
        let list = self.list.list_key(list_key.clone()).forced_open(selected).build_inner(k, layer, true);
        let mut outer = col().w_full().min_w(0.0).min_h(0.0).grow(1.0);
        if nav {
            let tree = browser_tree(
                files,
                &paths,
                &files_key,
                &self.browser_key,
                labels,
                self.state,
                &self.access,
                &render_file_icon,
                &previews,
                k,
            );
            outer = outer
                .grid_columns(&[rune::GridTrack::fixed(288.0), rune::GridTrack::new(0.0, 1.0)])
                .child(tree)
                .child(col().w_full().min_w(0.0).min_h(0.0).grow(1.0).child(list));
        } else {
            outer = outer.child(list);
        }
        let _ = list_access;
        outer
    }
}

#[allow(clippy::too_many_arguments)]
fn browser_tree<S: 'static>(
    files: &[DiffFile],
    paths: &[String],
    files_key: &str,
    browser_key: &str,
    labels: &Labels,
    state: &DiffViewState,
    access: &Rc<dyn for<'b> Fn(&'b mut S) -> &'b mut DiffViewState>,
    render_file_icon: &Option<FileIconRenderer>,
    previews: &[ArtifactsPreview],
    k: &Theme,
) -> El {
    let mut hasher = DefaultHasher::new();
    files_key.hash(&mut hasher);
    let tree_key = format!("{browser_key}-{:x}", hasher.finish());
    let empty = FileTreeState::new();
    let tree_state = state.trees.get(&tree_key).unwrap_or(&empty);
    let selected = state.browser.for_key(files_key).selected;
    let access_for_tree = Rc::clone(access);
    let key_for_access = tree_key.clone();
    let select_access = Rc::clone(access);
    let files_key_owned = files_key.to_owned();
    let stats: Rc<HashMap<String, (u32, u32)>> =
        Rc::new(files.iter().map(|f| (f.path.clone(), (f.additions, f.deletions))).collect());
    let labels_owned: Rc<Labels> = Rc::new(labels.clone());
    let theme = *k;
    let selected_label = selected.clone();
    let icon_render = render_file_icon.clone();
    let previews_owned = previews.to_vec();
    let mut tree = FileTree::new(tree_key, tree_state, move |s: &mut S| {
        let state = access_for_tree(s);
        state.trees.entry(key_for_access.clone()).or_default()
    })
    .paths(paths.to_vec())
    .default_expand_all(true)
    .compact_folders(true)
    .sticky_folders(true)
    .label(labels.changed_files.clone())
    .on_select(move |s: &mut S, path: String| {
        let state = select_access(s);
        state.browser.files_key = files_key_owned.clone();
        state.browser.selected = Some(path.clone());
        state.pending_scroll = Some(path);
    })
    .render_icon(move |item| {
        if item.directory {
            None
        } else {
            Some(diff_file_icon(&item.path, 16.0, &theme, &icon_render, &previews_owned))
        }
    })
    .render_label(move |item| {
        if item.directory {
            None
        } else {
            let ink = if selected_label.as_deref() == Some(item.path.as_str()) { 500.0 } else { 400.0 };
            let style = weight(SM, ink);
            Some(
                row()
                    .min_w(0.0)
                    .grow(1.0)
                    .shrink()
                    .child(ArtifactsFileLabel::new(&item.label).style(style).build(&theme)),
            )
        }
    })
    .render_trailing(move |item| {
        if item.directory {
            return None;
        }
        let (additions, deletions) = *stats.get(&item.path)?;
        Some(diff_stats_text(additions, deletions, labels_owned.as_ref(), &theme))
    });
    if let Some(path) = selected {
        tree = tree.selected(path);
    } else {
        tree = tree.no_selection();
    }
    let inner = col().w_full().h_full().max_h_frac(1.0).min_h(0.0).sticky_top(0.0).child(tree.build(k));
    let nav = col()
        .w_full()
        .min_w(0.0)
        .self_stretch()
        .border_sides([0.0, 1.0, 0.0, 0.0], k.hairline)
        .border_layout()
        .fill(k.base)
        .child(inner);
    el().role("navigation").label(labels.changed_files.clone()).min_h(0.0).child(nav)
}

const _: () = {
    let _ = MENLO_CH;
};
