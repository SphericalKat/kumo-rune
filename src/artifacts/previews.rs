//! Preview matching, size limits and the built-in previews.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use rune::text::advance;
use rune::{
    Cursor, El, IconSource, Image, IntoPressHandler, LinkHandler, Shape, Span, SurfaceFit, TextStyle, TxHandler, col,
    el, rich, row,
};

use super::diff::{format_unified_patch, parse_unified_patch};
use super::diff_view::{ArtifactsDiffList, DiffViewState, initially_expanded};
use super::glyphs::ArtifactsFileIcon;
use super::labels::Labels;
use super::markdown::{ArtifactsMarkdown, ColumnSizes, plain_text, scroll_table};
use super::shared::{ArtifactsEmpty, ArtifactsLoading, footer_classes};
use super::types::{
    ArtifactsOptions, DiffFile, DiffFileKind, DiffMode, DiffRenderer, FileData, FileIconRenderer, MarkdownHref,
};
use super::util::{base_name, format_bytes};

use rune_headless::Lens;

use crate::base::{On, press_ink_feel};
use crate::type_::{BASE, XS, weight};
use crate::{Button, ButtonVariant, Size, Theme, Ui};

/// The inline source limit and the default limit for text previews.
pub const MAX_PREVIEW_BYTES: u64 = 1024 * 1024;
const MAX_TABLE_ROWS: usize = 1000;
const MAX_JSON_ENTRIES: usize = 1000;
const DIFF_SNIFF_BYTES: usize = 16 * 1024;

/// A preview renderer failed; the slot shows its error state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewError {
    /// What went wrong, as `Display` shows it. The preview slot shows its own generic message instead.
    pub message: String,
}

impl PreviewError {
    pub fn new(message: impl Into<String>) -> PreviewError {
        PreviewError { message: message.into() }
    }
}

impl fmt::Display for PreviewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PreviewError {}

/// A last check on the loaded file, such as sniffing its contents.
pub type PreviewTest = Rc<dyn Fn(&FileData) -> bool>;

/// Which files a preview accepts.
#[derive(Clone, Default)]
pub struct ArtifactsPreviewMatch {
    /// File names to match, ignoring case. A name includes its extension, such as `"package.json"`.
    pub names: Option<Vec<String>>,
    /// Extensions to match, ignoring case and without the leading dot. A longer extension such as `"tar.gz"`
    /// beats a shorter one.
    pub extensions: Option<Vec<String>>,
    /// A last check on the loaded file. The preview matches only when it returns true.
    pub test: Option<PreviewTest>,
}

impl ArtifactsPreviewMatch {
    pub fn new() -> ArtifactsPreviewMatch {
        ArtifactsPreviewMatch::default()
    }

    /// Sets the file names to match. A name match beats any extension match.
    pub fn names(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.names = Some(names.into_iter().map(Into::into).collect());
        self
    }

    /// Sets the extensions to match.
    pub fn extensions(mut self, extensions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.extensions = Some(extensions.into_iter().map(Into::into).collect());
        self
    }

    /// Sets the check on the loaded file. It runs after a name or extension match.
    pub fn test(mut self, test: impl Fn(&FileData) -> bool + 'static) -> Self {
        self.test = Some(Rc::new(test));
        self
    }
}

/// What a preview reads: text (skipping binary files) or a raw URL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewNeeds {
    Text,
    Url,
}

/// What a preview renderer receives.
pub struct PreviewInput<'a> {
    /// The file's path in the repository.
    pub path: &'a str,
    /// The file's contents as text.
    pub text: &'a str,
    /// The file's raw URL, when the app's data provides one.
    pub url: Option<&'a str>,
    /// The file's size in bytes.
    pub size: u64,
    /// The loaded file.
    pub file: &'a FileData,
    /// The block's localized text.
    pub labels: &'a Labels,
    /// The block's link handler, which Markdown links use.
    pub link: Option<&'a LinkHandler>,
    /// Gives a repository path inside Markdown its address, when the block links places.
    pub link_href: Option<&'a MarkdownHref>,
    /// The theme the preview draws with.
    pub theme: &'a Theme,
    /// The window UI, which keeps the pictures of image previews.
    pub ui: &'a Ui,
    /// The app's open handler, shown as the Open button on PDF, audio, video and HTML cards.
    pub open: Option<&'a TxHandler>,
    /// Saves the file, for a preview that shows only a part of it.
    pub download: Option<&'a TxHandler>,
    /// The width the preview has.
    pub width: f32,
    /// Where menus and dialogs of the preview go.
    pub layer: &'a RefCell<Vec<El>>,
    /// The app's custom file icon renderer, when the block has one.
    pub render_file_icon: Option<&'a FileIconRenderer>,
    /// The app's custom diff renderer, when the block has one.
    pub render_diff: Option<&'a DiffRenderer>,
    /// The previews whose icons file icons fall back to.
    pub previews: &'a [ArtifactsPreview],
}

/// What a preview renderer gives back.
pub enum PreviewState {
    /// The preview is ready; the slot shows this element.
    Ready(El),
    /// The preview is not ready yet; the slot shows its loading state. The renderer runs again when the app
    /// draws the next frame.
    Loading,
}

impl From<El> for PreviewState {
    fn from(el: El) -> PreviewState {
        PreviewState::Ready(el)
    }
}

/// Renders one preview as it goes: an element when ready, [`PreviewState::Loading`] while its data is on the way,
/// or an error the slot shows with a code button. The closure can hold the app's state, so it can return a new
/// state on each frame.
pub type PreviewRender = Rc<dyn for<'a> Fn(&PreviewInput<'a>) -> Result<PreviewState, PreviewError>>;

/// A file preview, shown beside the Code view.
#[derive(Clone)]
pub struct ArtifactsPreview {
    /// The preview's name, such as `"markdown"`. The slot uses it in the key that remembers whether you chose
    /// to show a large file.
    pub id: String,
    /// Which files the preview accepts.
    pub r#match: ArtifactsPreviewMatch,
    /// What the preview reads. A `Url` preview matches only files with a raw URL and is not subject to the
    /// text size limit.
    pub needs: Option<PreviewNeeds>,
    /// The largest file in bytes the preview accepts. Defaults to 1 MiB for text previews and no limit for
    /// URL previews.
    pub max_bytes: Option<u64>,
    /// The name shown in the preview tab and on the button that opens it. Defaults to the block's Preview label.
    pub label: Option<String>,
    /// The icon file icons use for matching files. It wins over the built-in file glyph.
    pub icon: Option<IconSource>,
    /// Draws the preview for a matched file.
    pub render: PreviewRender,
}

impl ArtifactsPreview {
    /// A preview for the files that `match` accepts. `render` returns an [`El`], or a [`PreviewState`] when its data
    /// may still be on the way.
    pub fn new<S: Into<PreviewState>>(
        id: impl Into<String>,
        r#match: ArtifactsPreviewMatch,
        render: impl Fn(&PreviewInput<'_>) -> Result<S, PreviewError> + 'static,
    ) -> ArtifactsPreview {
        let render: PreviewRender = Rc::new(move |input| render(input).map(Into::into));
        ArtifactsPreview { id: id.into(), r#match, needs: None, max_bytes: None, label: None, icon: None, render }
    }

    /// Sets what the preview reads. The default treats the file as text and skips binary files.
    pub fn needs(mut self, needs: PreviewNeeds) -> Self {
        self.needs = Some(needs);
        self
    }

    /// Sets the largest file size in bytes the preview accepts.
    pub fn max_bytes(mut self, max_bytes: u64) -> Self {
        self.max_bytes = Some(max_bytes);
        self
    }

    /// Sets the name shown in the preview tab and on the button that opens it.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the icon file icons use for matching files.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// A preview's size gate, or no limit for URL previews without `maxBytes`.
pub fn preview_byte_limit(preview: Option<&ArtifactsPreview>) -> u64 {
    preview.and_then(|p| p.max_bytes).unwrap_or_else(|| {
        if preview.and_then(|p| p.needs) == Some(PreviewNeeds::Url) { u64::MAX } else { MAX_PREVIEW_BYTES }
    })
}

/// The file's byte size, measuring the text when the loader did not supply it.
pub fn file_byte_size(file: &FileData) -> u64 {
    file.size.unwrap_or(file.file.contents.len() as u64)
}

/// A file, or just its path while it loads.
pub enum PreviewTarget<'a> {
    File(&'a FileData),
    Path(&'a str),
}

/// The preview for a file: a name match beats the longest extension match, which
/// beats `test` alone; on a tie the later preview wins.
pub fn find_preview<'a>(previews: &'a [ArtifactsPreview], target: PreviewTarget<'_>) -> Option<&'a ArtifactsPreview> {
    let path = match &target {
        PreviewTarget::File(file) => file.path.as_str(),
        PreviewTarget::Path(path) => path,
    };
    let name = base_name(path).to_lowercase();
    let extensions = path_extensions(&name);
    let mut best: Option<&'a ArtifactsPreview> = None;
    let mut best_score = -1i32;
    for preview in previews {
        let names = preview.r#match.names.as_ref();
        let wanted = preview.r#match.extensions.as_ref();
        let test = preview.r#match.test.as_deref();
        let score = if names.is_some() || wanted.is_some() {
            let score = path_match_score(&preview.r#match, &name, &extensions);
            if score < 0 {
                continue;
            }
            score
        } else if test.is_none() {
            continue;
        } else {
            0
        };
        if score < best_score {
            continue;
        }
        match &target {
            PreviewTarget::Path(_) => {
                if preview.needs == Some(PreviewNeeds::Url) || test.is_some() {
                    continue;
                }
            }
            PreviewTarget::File(file) => {
                if preview.needs == Some(PreviewNeeds::Url) {
                    if file.url.is_none() {
                        continue;
                    }
                } else if file.is_binary {
                    continue;
                }
                if let Some(test) = test
                    && !test(file)
                {
                    continue;
                }
            }
        }
        best = Some(preview);
        best_score = score;
    }
    best
}

/// [`find_preview`] for a loaded file.
pub fn find_preview_for_file<'a>(previews: &'a [ArtifactsPreview], file: &FileData) -> Option<&'a ArtifactsPreview> {
    find_preview(previews, PreviewTarget::File(file))
}

/// [`find_preview`] for a path alone, before the file loads.
pub fn find_preview_for_path<'a>(previews: &'a [ArtifactsPreview], path: &str) -> Option<&'a ArtifactsPreview> {
    find_preview(previews, PreviewTarget::Path(path))
}

/// The custom icon for a path's matching preview, ignoring `test`-only previews.
pub fn find_preview_icon(previews: &[ArtifactsPreview], path: &str) -> Option<IconSource> {
    let name = base_name(path).to_lowercase();
    let extensions = path_extensions(&name);
    let mut best: Option<&ArtifactsPreview> = None;
    let mut best_score = -1i32;
    for preview in previews {
        let score = path_match_score(&preview.r#match, &name, &extensions);
        if score < 0 || score < best_score {
            continue;
        }
        best = Some(preview);
        best_score = score;
    }
    best.and_then(|preview| preview.icon.clone())
}

/// A file's icon with the app's custom renderer first, then a matching preview icon, then the built-in glyph.
pub(crate) fn file_icon(
    path: &str,
    render: Option<&FileIconRenderer>,
    previews: &[ArtifactsPreview],
    size: f32,
    k: &Theme,
) -> El {
    let custom = render.and_then(|render| render(path));
    ArtifactsFileIcon::new(path).custom(custom).preview(find_preview_icon(previews, path)).size(size).build(k)
}

/// A file's icon from the block's options.
pub(crate) fn options_file_icon(path: &str, options: &ArtifactsOptions, size: f32, k: &Theme) -> El {
    file_icon(path, options.render_file_icon.as_ref(), &options.previews, size, k)
}

fn path_extensions(name: &str) -> Vec<String> {
    let segments: Vec<&str> = name.split('.').collect();
    if segments.len() <= 1 {
        return Vec::new();
    }
    (1..segments.len()).map(|i| segments[i..].join(".")).collect()
}

fn path_match_score(m: &ArtifactsPreviewMatch, name: &str, extensions: &[String]) -> i32 {
    if let Some(names) = &m.names
        && names.iter().any(|n| n.to_lowercase() == name)
    {
        return 1000;
    }
    if let Some(wanted) = &m.extensions {
        let wanted: Vec<String> = wanted.iter().map(|w| w.to_lowercase()).collect();
        if let Some(hit) = extensions.iter().find(|ext| wanted.iter().any(|w| w == *ext)) {
            return hit.split('.').count() as i32;
        }
    }
    -1
}

/// The built-in previews, keyed as in Kumo.
pub struct Builtins {
    /// The built-in Markdown preview. It matches `.md`, `.markdown` and `.mdx` files.
    pub markdown: ArtifactsPreview,
    /// The built-in SVG preview. It matches `.svg` files and renders them from their text.
    pub svg: ArtifactsPreview,
    /// The built-in image preview for PNG, JPEG, GIF, WebP, AVIF, ICO, BMP and animated PNG files. It reads
    /// the file's raw URL.
    pub image: ArtifactsPreview,
    /// The built-in CSV and TSV table preview. It accepts files up to 2 MiB.
    pub csv: ArtifactsPreview,
    /// The built-in JSON tree preview. It matches `.json`, `.jsonc`, `.geojson` and `.webmanifest` files.
    pub json: ArtifactsPreview,
    /// The built-in diff preview. It matches `.diff` and `.patch` files whose text looks like a unified patch.
    pub diff: ArtifactsPreview,
    /// The built-in PDF card. It reads the file's raw URL and shows an Open button when the app sets `open`.
    pub pdf: ArtifactsPreview,
    /// The built-in audio player for MP3, WAV, Ogg, M4A, FLAC, AAC and Opus files. It plays the file from its raw
    /// URL with Rune's player, and it shows the file card with an Open button when the system cannot play the file.
    pub audio: ArtifactsPreview,
    /// The built-in video player for MP4, WebM, MOV, M4V and OGV files. It plays the file from its raw URL with Rune's
    /// player, and it shows the file card with an Open button when the system cannot play the file.
    pub video: ArtifactsPreview,
    /// The built-in HTML card. It is opt-in and stays out of [`previews`].
    pub html: ArtifactsPreview,
}

/// The built-in previews. HTML is opt-in and stays out of [`previews`].
pub fn builtins() -> Builtins {
    Builtins {
        markdown: ArtifactsPreview::new(
            "markdown",
            ArtifactsPreviewMatch::new().extensions(["md", "markdown", "mdx"]),
            render_markdown,
        ),
        svg: ArtifactsPreview::new("svg", ArtifactsPreviewMatch::new().extensions(["svg"]), render_svg),
        image: ArtifactsPreview::new(
            "image",
            ArtifactsPreviewMatch::new()
                .extensions(["png", "jpg", "jpeg", "gif", "webp", "avif", "ico", "bmp", "apng"]),
            render_image,
        )
        .needs(PreviewNeeds::Url),
        csv: ArtifactsPreview::new("csv", ArtifactsPreviewMatch::new().extensions(["csv", "tsv"]), render_csv)
            .max_bytes(2 * 1024 * 1024),
        json: ArtifactsPreview::new(
            "json",
            ArtifactsPreviewMatch::new().extensions(["json", "jsonc", "geojson", "webmanifest"]),
            render_json,
        ),
        diff: ArtifactsPreview::new(
            "diff",
            ArtifactsPreviewMatch::new().extensions(["diff", "patch"]).test(looks_like_unified_patch),
            render_diff,
        ),
        pdf: ArtifactsPreview::new("pdf", ArtifactsPreviewMatch::new().extensions(["pdf"]), render_pdf)
            .needs(PreviewNeeds::Url),
        audio: ArtifactsPreview::new(
            "audio",
            ArtifactsPreviewMatch::new().extensions(["mp3", "wav", "ogg", "oga", "m4a", "flac", "aac", "opus"]),
            render_audio,
        )
        .needs(PreviewNeeds::Url),
        video: ArtifactsPreview::new(
            "video",
            ArtifactsPreviewMatch::new().extensions(["mp4", "webm", "mov", "m4v", "ogv"]),
            render_video,
        )
        .needs(PreviewNeeds::Url),
        html: ArtifactsPreview::new("html", ArtifactsPreviewMatch::new().extensions(["html", "htm"]), render_file_card),
    }
}

/// The default preview order: Markdown, SVG, image, CSV, JSON, diff, PDF, audio and video.
pub fn previews() -> Vec<ArtifactsPreview> {
    let b = builtins();
    vec![b.markdown, b.svg, b.image, b.csv, b.json, b.diff, b.pdf, b.audio, b.video]
}

fn render_markdown(input: &PreviewInput) -> Result<El, PreviewError> {
    let mut markdown = ArtifactsMarkdown::new(input.text, input.path).labels(input.labels);
    if let Some(link) = input.link {
        markdown = markdown.on_link_handler(link.clone());
    }
    if let Some(href) = input.link_href {
        markdown = markdown.on_link_href(href.clone());
    }
    Ok(markdown.build_with_ui(input.theme, input.ui))
}

fn render_svg(input: &PreviewInput) -> Result<El, PreviewError> {
    let ui = input.ui;
    let image = ui.artifacts.images().svg(input.text, crate::base::screen_scale(), ui.now);
    let image = image.ok_or_else(|| PreviewError::new("Image has no data"))?;
    picture(&image, base_name(input.path).as_str(), input)
}

fn render_image(input: &PreviewInput) -> Result<El, PreviewError> {
    let ui = input.ui;
    let url = input.url.ok_or_else(|| PreviewError::new("Image URL unavailable"))?;
    let image = ui.artifacts.images().raster(url, ui.now);
    let image = image.ok_or_else(|| PreviewError::new("Only data URLs can be drawn"))?;
    picture(&image, base_name(input.path).as_str(), input)
}

fn picture(image: &Image, name: &str, input: &PreviewInput) -> Result<El, PreviewError> {
    let k = input.theme;
    if let Some(error) = image.error() {
        let message = error.to_string();
        // Rune's ImageError is only a String (`rune-image/src/lib.rs:501`), with no kind. Match the shortest
        // stable words of every codec stub (`need rune's \`...\` feature`), so an absent decoder shows the
        // file card while a broken file of an enabled decoder keeps its error.
        let missing = message.contains("need rune's `")
            || message.contains("need rune-image's `")
            || message.contains("disabled on wasm32 without the `")
            || message.contains("not supported on 32-bit ARM targets");
        if missing {
            return render_file_card(input);
        }
        return Err(PreviewError::new(message));
    }
    if !image.is_ready() {
        return Ok(ArtifactsLoading::new().label(input.labels.loading_preview.clone()).build(k));
    }
    let [width, height] = image.intrinsic_size().ok_or_else(|| PreviewError::new("Image has no size"))?;
    if !(width > 0.0 && height > 0.0) {
        return Err(PreviewError::new("Image has no size"));
    }
    let scale = (480.0 / height).min(1.0);
    let shown_w = width * scale;
    let frame = row().w_full().justify_center().items_center().fill(k.recessed).padding(24.0).child(
        el().w(shown_w)
            .aspect_ratio(width / height)
            .max_h(480.0)
            .max_w_full()
            .pixels_fit(image.pixels(), SurfaceFit::Fit)
            .role("img")
            .label(name.to_owned()),
    );
    Ok(frame)
}

pub(super) fn data_url_bytes(url: &str) -> Option<Vec<u8>> {
    let rest = url.strip_prefix("data:")?;
    let (meta, payload) = rest.split_once(',')?;
    if meta.ends_with(";base64") { decode_base64(payload) } else { Some(percent_decode(payload)) }
}

fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let mut carry = 0u32;
    let mut bits = 0u32;
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => return None,
        };
        carry = (carry << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((carry >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

fn percent_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
        {
            out.push(high * 16 + low);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    out
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// The largest PDF the PDF preview opens, in MiB. A larger PDF shows a download card.
const MAX_PDF_MIB: u64 = 50;
const MAX_PDF_BYTES: u64 = MAX_PDF_MIB * 1024 * 1024;

fn render_pdf(input: &PreviewInput) -> Result<El, PreviewError> {
    if input.size <= MAX_PDF_BYTES {
        return render_file_card(input);
    }
    let k = input.theme;
    let size = format_bytes(input.size);
    let shown_size = (size != format_bytes(MAX_PDF_BYTES)).then_some(size.as_str());
    let mut card = ArtifactsEmpty::new(input.labels.pdf_too_large.clone())
        .icon(file_icon(input.path, input.render_file_icon, input.previews, 32.0, k))
        .description(input.labels.pdf_limit(MAX_PDF_MIB, shown_size));
    if let Some(download) = input.download {
        card = card.contents(
            Button::new(input.labels.download.clone())
                .variant(ButtonVariant::Secondary)
                .size(Size::Sm)
                .on_press(download.clone())
                .build(k),
        );
    }
    Ok(card.build(k))
}

fn render_audio(input: &PreviewInput) -> Result<El, PreviewError> {
    super::media::render(input, super::media::MediaKind::Audio)
}

fn render_video(input: &PreviewInput) -> Result<El, PreviewError> {
    super::media::render(input, super::media::MediaKind::Video)
}

pub(super) fn render_file_card(input: &PreviewInput) -> Result<El, PreviewError> {
    let k = input.theme;
    let mut card = ArtifactsEmpty::new(base_name(input.path))
        .icon(file_icon(input.path, input.render_file_icon, input.previews, 32.0, k))
        .description(format_bytes(input.size));
    if let Some(open) = input.open {
        card = card.contents(Button::new("Open".to_owned()).size(Size::Sm).on_press(open.clone()).build(k));
    }
    Ok(card.build(k))
}

fn render_csv(input: &PreviewInput) -> Result<El, PreviewError> {
    Ok(delimited_table(input))
}

/// What a patch preview remembers: its layout, its open files and the diff list's own state.
#[derive(Default)]
pub(crate) struct PatchMemory {
    diff: DiffViewState,
    mode: Option<DiffMode>,
    expanded: Option<HashSet<String>>,
}

fn render_diff(input: &PreviewInput) -> Result<El, PreviewError> {
    let files = patch_files(input.text);
    let k = input.theme;
    let ui = input.ui;
    let mut hasher = DefaultHasher::new();
    input.text.hash(&mut hasher);
    let key = format!("{}:{:x}", input.path, hasher.finish());
    let empty = PatchMemory::default();
    let memory = ui.artifacts.preview_patch(&key).unwrap_or(&empty);
    let expanded = memory.expanded.clone().unwrap_or_else(|| initially_expanded(&files));
    let patch: Lens<PatchMemory> = {
        let lens = Rc::clone(&ui.lens);
        Rc::new(move |s| lens(s).artifacts.preview_patch_mut(&key))
    };
    let diff: Lens<DiffViewState> = {
        let patch = Rc::clone(&patch);
        Rc::new(move |s| &mut patch(s).diff)
    };
    let set_expanded = |next: HashSet<String>| {
        let patch = Rc::clone(&patch);
        TxHandler::from_erased(move |s, _tx| patch(s).expanded = Some(next.clone()))
    };
    let all: HashSet<String> = files.iter().map(|file| file.path.clone()).collect();
    let (open_all, close_all) = (set_expanded(all), set_expanded(HashSet::new()));
    let on_mode: On<DiffMode> = {
        let patch = Rc::clone(&patch);
        Rc::new(move |mode| {
            let patch = Rc::clone(&patch);
            TxHandler::from_erased(move |s, _tx| patch(s).mode = Some(mode))
        })
    };
    let on_toggle: On<String> = {
        let patch = Rc::clone(&patch);
        let shown = expanded.clone();
        Rc::new(move |path: String| {
            let patch = Rc::clone(&patch);
            let mut next = shown.clone();
            if !next.remove(&path) {
                next.insert(path);
            }
            TxHandler::from_erased(move |s, _tx| patch(s).expanded = Some(next.clone()))
        })
    };
    let mode = memory.mode.unwrap_or(DiffMode::Split);
    let list = ArtifactsDiffList::from_lens(ui, &files, mode, input.labels, &memory.diff, diff)
        .expanded(Some(&expanded))
        .on_mode_change_handler(Some(on_mode))
        .on_toggle_handler(Some(on_toggle))
        .on_expand_all_handler(Some(Rc::new(move |()| open_all.clone())))
        .on_collapse_all_handler(Some(Rc::new(move |()| close_all.clone())))
        .render_diff(input.render_diff.cloned())
        .render_file_icon(input.render_file_icon.cloned())
        .previews(input.previews.to_vec())
        .width(input.width);
    Ok(list.build(k, &mut input.layer.borrow_mut()))
}

fn render_json(input: &PreviewInput) -> Result<El, PreviewError> {
    let text = if input.path.to_lowercase().ends_with(".jsonc") {
        strip_json_comments(input.text)
    } else {
        input.text.to_owned()
    };
    let value = parse_json(&text).map_err(|_| PreviewError::new("Invalid JSON"))?;
    let limit = json_limit(&value);
    let tree = col().w_full().child(json_node(None, &value, 0, "", input));
    let mut out = col().w_full().child(
        el().w_full()
            .scroll_x()
            .focusable(true)
            .focus_ring(2.0, -2.0, input.theme.brand)
            .role("group")
            .label(input.labels.preview.clone())
            .child(el().w_full().px(16.0).py(12.0).child(tree)),
    );
    if limit.hidden > 0 {
        let text = if limit.groups == 1 {
            input.labels.showing_json_entries(MAX_JSON_ENTRIES, limit.total, limit.list)
        } else {
            input.labels.hidden_entries(limit.hidden)
        };
        out = out.child(preview_limit(&text, input));
    }
    Ok(out)
}

fn preview_limit(text: &str, input: &PreviewInput) -> El {
    let k = input.theme;
    let bar = footer_classes(row().flex_wrap().items_center().gap(12.0).fill(k.base).sticky_bottom(0.0), k);
    let bar = bar.child(plain_text(text.to_owned(), XS, k.text_subtle).role("status"));
    let Some(download) = input.download else {
        return bar;
    };
    bar.child(Button::new(input.labels.download.clone()).size(Size::Sm).on_press(download.clone()).build(k))
}

fn delimited_table(input: &PreviewInput) -> El {
    let k = input.theme;
    let labels = input.labels;
    let delimiter = if input.path.to_lowercase().ends_with(".tsv") { '\t' } else { ',' };
    let rows = parse_delimited(input.text, delimiter);
    let mut iter = rows.into_iter();
    let head = iter.next().unwrap_or_default();
    let rows: Vec<Vec<String>> = iter.collect();
    let shown: Vec<Vec<String>> = rows.iter().take(MAX_TABLE_ROWS).cloned().collect();
    let columns = shown.iter().map(Vec::len).max().unwrap_or(0).max(head.len());
    let table = if columns == 0 {
        col().w_full()
    } else {
        let mut sizes = ColumnSizes::new(columns);
        for (data, header) in std::iter::once((&head, true)).chain(shown.iter().map(|data| (data, false))) {
            for (column, text) in data.iter().enumerate() {
                let font = table_font(header);
                let word = text.split_whitespace().map(|word| advance(word, font)).fold(0.0, f32::max);
                sizes.add(column, word, advance(text, font));
            }
        }
        let mut hasher = DefaultHasher::new();
        input.text.hash(&mut hasher);
        let key = format!("{}:{:x}", input.path, hasher.finish());
        let mut cells: Vec<El> = Vec::with_capacity(columns * (shown.len() + 1));
        for column in 0..columns {
            let text = head.get(column).map(String::as_str).unwrap_or("");
            let cell = row()
                .w_full()
                .items_center()
                .padding(12.0)
                .fill(k.base)
                .border_sides([0.0, 0.0, 1.0, 0.0], k.fill)
                .border_layout();
            let words = plain_text(text.to_owned(), table_font(true), k.text_default);
            cells.push(cell.child(words.wrap().wrap_greedy().min_w(0.0).grow(1.0).shrink()));
        }
        for (index, data) in shown.iter().enumerate() {
            for column in 0..columns {
                let text = data.get(column).map(String::as_str).unwrap_or("");
                let mut cell = row().w_full().items_center().padding(12.0);
                if index % 2 == 1 {
                    cell = cell.fill(k.elevated);
                }
                let words = plain_text(text.to_owned(), table_font(false), k.text_default);
                cells.push(cell.child(words.wrap().wrap_greedy().min_w(0.0).grow(1.0).shrink()));
            }
        }
        scroll_table(key, &sizes, cells, labels, Some(input.ui), k)
    };
    let wrapper = table;
    if shown.len() < rows.len() {
        col().w_full().child(wrapper).child(preview_limit(&labels.showing_rows(shown.len(), rows.len()), input))
    } else {
        wrapper
    }
}

fn table_font(header: bool) -> TextStyle {
    let style = TextStyle { size: 14.0, ..BASE }.lh(21.0);
    if header { weight(style, 600.0) } else { style }
}

fn parse_delimited(text: &str, delimiter: char) -> Vec<Vec<String>> {
    let chars: Vec<char> = text.chars().collect();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if quoted {
            if c != '"' {
                cell.push(c);
            } else if chars.get(i + 1) == Some(&'"') {
                cell.push('"');
                i += 1;
            } else {
                quoted = false;
            }
        } else if c == '"' {
            quoted = true;
        } else if c == delimiter {
            row.push(std::mem::take(&mut cell));
        } else if c == '\n' {
            row.push(std::mem::take(&mut cell));
            rows.push(std::mem::take(&mut row));
        } else if c != '\r' {
            cell.push(c);
        }
        i += 1;
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

// =============================================================================
// JSON
// =============================================================================

#[derive(Clone, Debug)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn entries(&self) -> Vec<(Option<String>, &Json)> {
        match self {
            Json::Array(items) => items.iter().enumerate().map(|(i, v)| (Some(i.to_string()), v)).collect(),
            Json::Object(items) => items.iter().map(|(k, v)| (Some(k.clone()), v)).collect(),
            _ => Vec::new(),
        }
    }

    fn is_array(&self) -> bool {
        matches!(self, Json::Array(_))
    }

    fn is_container(&self) -> bool {
        matches!(self, Json::Array(_) | Json::Object(_))
    }
}

fn strip_json_comments(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            let start = i;
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            let end = (i + 1).min(chars.len());
            out.extend(&chars[start..end]);
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            out.push('\n');
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            let mut end = None;
            let mut j = i + 2;
            while j + 1 < chars.len() {
                if chars[j] == '*' && chars[j + 1] == '/' {
                    end = Some(j);
                    break;
                }
                j += 1;
            }
            i = match end {
                Some(end) => end + 2,
                None => chars.len(),
            };
            continue;
        }
        if c == ',' {
            let mut j = i + 1;
            loop {
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
                if j + 1 < chars.len() && chars[j] == '/' && chars[j + 1] == '/' {
                    while j < chars.len() && chars[j] != '\n' {
                        j += 1;
                    }
                    continue;
                }
                if j + 1 < chars.len() && chars[j] == '/' && chars[j + 1] == '*' {
                    let mut end = None;
                    let mut k = j + 2;
                    while k + 1 < chars.len() {
                        if chars[k] == '*' && chars[k + 1] == '/' {
                            end = Some(k);
                            break;
                        }
                        k += 1;
                    }
                    if let Some(end) = end {
                        j = end + 2;
                        continue;
                    }
                }
                break;
            }
            if matches!(chars.get(j), Some('}') | Some(']')) {
                i += 1;
                continue;
            }
            out.push(',');
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

struct JsonParser<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<char> {
        self.text.get(self.pos..)?.chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn parse_value(&mut self) -> Result<Json, ()> {
        self.skip_ws();
        match self.peek().ok_or(())? {
            '{' => self.parse_object(),
            '[' => self.parse_array(),
            '"' => Ok(Json::String(self.parse_string()?)),
            't' => self.literal("true", Json::Bool(true)),
            'f' => self.literal("false", Json::Bool(false)),
            'n' => self.literal("null", Json::Null),
            '-' | '0'..='9' => self.parse_number(),
            _ => Err(()),
        }
    }

    fn literal(&mut self, word: &str, value: Json) -> Result<Json, ()> {
        if self.text.get(self.pos..).is_some_and(|rest| rest.starts_with(word)) {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(())
        }
    }

    fn parse_object(&mut self) -> Result<Json, ()> {
        self.pos += 1;
        self.skip_ws();
        let mut entries = Vec::new();
        if self.peek() == Some('}') {
            self.pos += 1;
            return Ok(Json::Object(entries));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some('"') {
                return Err(());
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.next() != Some(':') {
                return Err(());
            }
            let value = self.parse_value()?;
            entries.push((key, value));
            self.skip_ws();
            match self.next() {
                Some(',') => continue,
                Some('}') => return Ok(Json::Object(entries)),
                _ => return Err(()),
            }
        }
    }

    fn parse_array(&mut self) -> Result<Json, ()> {
        self.pos += 1;
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(']') {
            self.pos += 1;
            return Ok(Json::Array(items));
        }
        loop {
            let value = self.parse_value()?;
            items.push(value);
            self.skip_ws();
            match self.next() {
                Some(',') => continue,
                Some(']') => return Ok(Json::Array(items)),
                _ => return Err(()),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, ()> {
        if self.next() != Some('"') {
            return Err(());
        }
        let mut out = String::new();
        loop {
            let c = self.next().ok_or(())?;
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let escape = self.next().ok_or(())?;
                    match escape {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000C}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let high = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&high) {
                                if self.text.get(self.pos..).is_some_and(|rest| rest.starts_with("\\u")) {
                                    let saved = self.pos;
                                    self.pos += 2;
                                    let low = self.parse_hex4()?;
                                    if (0xDC00..=0xDFFF).contains(&low) {
                                        let code = 0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00);
                                        out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                                    } else {
                                        self.pos = saved;
                                        out.push('\u{FFFD}');
                                    }
                                } else {
                                    out.push('\u{FFFD}');
                                }
                            } else {
                                out.push(char::from_u32(high).unwrap_or('\u{FFFD}'));
                            }
                        }
                        _ => return Err(()),
                    }
                }
                c if c < '\u{20}' => return Err(()),
                c => out.push(c),
            }
        }
    }

    fn parse_hex4(&mut self) -> Result<u32, ()> {
        let mut value = 0u32;
        for _ in 0..4 {
            let c = self.next().ok_or(())?;
            let digit = c.to_digit(16).ok_or(())?;
            value = value * 16 + digit;
        }
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<Json, ()> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        match self.peek() {
            Some('0') => self.pos += 1,
            Some('1'..='9') => {
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.pos += 1;
                }
            }
            _ => return Err(()),
        }
        if self.peek() == Some('.') {
            self.pos += 1;
            if !self.peek().is_some_and(|c| c.is_ascii_digit()) {
                return Err(());
            }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            self.pos += 1;
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.pos += 1;
            }
            if !self.peek().is_some_and(|c| c.is_ascii_digit()) {
                return Err(());
            }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        let number: f64 = self.text[start..self.pos].parse().map_err(|_| ())?;
        Ok(Json::Number(number))
    }
}

fn parse_json(text: &str) -> Result<Json, ()> {
    let mut parser = JsonParser { text, pos: 0 };
    let value = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != text.len() {
        return Err(());
    }
    Ok(value)
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_scalar(value: &Json) -> Option<String> {
    match value {
        Json::Null => Some("null".to_owned()),
        Json::Bool(true) => Some("true".to_owned()),
        Json::Bool(false) => Some("false".to_owned()),
        Json::Number(number) => Some(json_number(*number)),
        Json::String(text) => Some(json_string(text)),
        _ => None,
    }
}

fn json_number(number: f64) -> String {
    if !number.is_finite() {
        return "null".to_owned();
    }
    if number == 0.0 {
        return "0".to_owned();
    }
    if number.fract() == 0.0 && number.abs() < 1e15 {
        return (number as i64).to_string();
    }
    let text = format!("{number}");
    if let Some((mantissa, exponent)) = text.split_once('e') {
        if exponent.starts_with('-') || exponent.starts_with('+') {
            return text;
        }
        return format!("{mantissa}e+{exponent}");
    }
    text
}

fn json_node(name: Option<&str>, value: &Json, depth: usize, key_path: &str, input: &PreviewInput) -> El {
    let k = input.theme;
    let font = TextStyle { size: 12.0, ..BASE }.lh(20.0).mono();
    let label = name.map(|name| format!("{}: ", json_string(name)));
    if let Some(scalar) = json_scalar(value) {
        let mut content = String::new();
        let mut spans = Vec::new();
        if let Some(label) = &label {
            content.push_str(label);
            spans.push(Span::new(0, label.len()).color(k.text_link));
        }
        let start = content.len();
        content.push_str(&scalar);
        let color = if matches!(value, Json::String(_)) { k.text_success } else { k.text_warning };
        spans.push(Span::new(start, content.len()).color(color));
        return el()
            .w_full()
            .min_h(20.0)
            .child(rich(content, spans).font(font).color(k.text_default).wrap().wrap_greedy());
    }
    let list = value.is_array();
    let entries = value.entries();
    let shown = &entries[..entries.len().min(MAX_JSON_ENTRIES)];
    let memory_key = format!("{}:{}", input.path, key_path);
    let open = input.ui.artifacts.json_open(&memory_key, depth < 2);
    let mut content = String::new();
    let mut spans = Vec::new();
    if let Some(label) = &label {
        content.push_str(label);
        spans.push(Span::new(0, label.len()).color(k.text_link));
    }
    content.push(if list { '[' } else { '{' });
    let count_start = content.len();
    content.push(' ');
    content.push_str(&input.labels.json_entries(entries.len(), list));
    content.push(' ');
    spans.push(Span::new(count_start, content.len()).color(k.text_subtle));
    let summary_text = rich(content, spans).font(font).color(k.text_default).wrap().wrap_greedy();
    let triangle = if open { [[0.0, 7.0], [7.5, 7.0], [3.75, 13.5]] } else { [[0.0, 6.5], [6.5, 10.25], [0.0, 14.0]] };
    let color = k.text_subtle;
    let marker = el().w(10.2).h(20.0).shrink().shape_with(move |_, _| Shape::new().fill(triangle, color));
    let mut summary = row()
        .w_full()
        .min_h(20.0)
        .items_start()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .press_on_return()
        .role("button")
        .expanded(open);
    let lens = Rc::clone(&input.ui.lens);
    let key = memory_key.clone();
    summary = press_ink_feel(summary, k).on_press(TxHandler::from_erased(move |s, _tx| {
        lens(s).artifacts.set_json_open(&key, !open);
    }));
    let summary = summary.child(marker).child(el().min_w(0.0).grow(1.0).shrink().child(summary_text));
    let mut node = col().w_full().child(summary);
    if open {
        let mut children = col().w_full();
        for (index, (child_name, child)) in shown.iter().enumerate() {
            let child_key = if key_path.is_empty() { index.to_string() } else { format!("{key_path}/{index}") };
            let name = if list { None } else { child_name.as_deref() };
            children = children.child(json_node(name, child, depth + 1, &child_key, input));
        }
        if depth > 0 && shown.len() < entries.len() {
            children = children.child(
                el().w_full().min_h(20.0).child(
                    plain_text(input.labels.more_json_entries(entries.len() - shown.len()), font, k.text_subtle)
                        .wrap()
                        .wrap_greedy(),
                ),
            );
        }
        node = node.child(
            el().ml(6.0).border_sides([0.0, 0.0, 0.0, 1.0], k.hairline).border_layout().pl(16.0).child(children),
        );
        node = node.child(el().w_full().min_h(20.0).child(plain_text(
            if list { "]" } else { "}" }.to_owned(),
            font,
            k.text_default,
        )));
    }
    node
}

struct JsonLimit {
    hidden: usize,
    total: usize,
    list: bool,
    groups: usize,
}

fn json_limit(value: &Json) -> JsonLimit {
    let mut pending = vec![value];
    let mut hidden = 0usize;
    let mut groups = 0usize;
    let mut total = 0usize;
    let mut list = false;
    while let Some(group) = pending.pop() {
        let entries: Vec<&Json> = match group {
            Json::Array(items) => items.iter().collect(),
            Json::Object(items) => items.iter().map(|(_, value)| value).collect(),
            _ => continue,
        };
        if entries.len() > MAX_JSON_ENTRIES {
            groups += 1;
            total = entries.len();
            list = group.is_array();
            hidden += total - MAX_JSON_ENTRIES;
        }
        for child in entries.iter().take(MAX_JSON_ENTRIES) {
            if child.is_container() {
                pending.push(child);
            }
        }
    }
    JsonLimit { hidden, total, list, groups }
}

// =============================================================================
// Diffs and patches
// =============================================================================

fn looks_like_unified_patch(file: &FileData) -> bool {
    let contents = &file.file.contents;
    let sample: String = if file_byte_size(file) > MAX_PREVIEW_BYTES {
        contents.chars().take(DIFF_SNIFF_BYTES).collect()
    } else {
        contents.clone()
    };
    has_diff_header(&sample) && has_diff_hunk(&sample) && has_diff_change(&sample)
}

fn has_diff_header(sample: &str) -> bool {
    let lines: Vec<&str> = sample.split('\n').collect();
    for (index, line) in lines.iter().enumerate() {
        if line.starts_with("diff --git ") {
            return true;
        }
        if let Some(rest) = line.strip_prefix("--- ")
            && !rest.is_empty()
            && lines.get(index + 1).is_some_and(|next| next.starts_with("+++ "))
        {
            return true;
        }
    }
    false
}

fn has_diff_hunk(sample: &str) -> bool {
    sample.split('\n').any(|line| {
        let Some(rest) = line.strip_prefix("@@ -") else {
            return false;
        };
        let Some((old, rest)) = parse_hunk_range(rest) else {
            return false;
        };
        if old.is_empty() {
            return false;
        }
        let Some(rest) = rest.strip_prefix(' ') else {
            return false;
        };
        let Some(rest) = rest.strip_prefix('+') else {
            return false;
        };
        let Some((new, rest)) = parse_hunk_range(rest) else {
            return false;
        };
        !new.is_empty() && rest.starts_with(" @@")
    })
}

fn parse_hunk_range(text: &str) -> Option<(&str, &str)> {
    let digits = text.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let (start, rest) = text.split_at(digits);
    if let Some(rest) = rest.strip_prefix(',') {
        let more = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
        if more == 0 {
            return None;
        }
        let (_, rest) = rest.split_at(more);
        Some((start, rest))
    } else {
        Some((start, rest))
    }
}

fn has_diff_change(sample: &str) -> bool {
    sample.split('\n').any(|line| {
        if let Some(rest) = line.strip_prefix('+') {
            !rest.starts_with("++")
        } else if let Some(rest) = line.strip_prefix('-') {
            !rest.starts_with("--")
        } else {
            false
        }
    })
}

fn patch_files(text: &str) -> Vec<DiffFile> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    parse_unified_patch(text)
        .into_iter()
        .map(|diff| {
            let name = if diff.path.is_empty() { "patch".to_owned() } else { diff.path.clone() };
            let times = seen.entry(name.clone()).or_insert(0);
            *times += 1;
            let times = *times;
            DiffFile {
                path: if times > 1 { format!("{name} ({times})") } else { name },
                old_path: if diff.status == super::types::ChangeStatus::Renamed { diff.old_path.clone() } else { None },
                status: diff.status,
                kind: if diff.binary { DiffFileKind::Binary } else { DiffFileKind::Text },
                additions: diff.additions,
                deletions: diff.deletions,
                patch: format_unified_patch(&diff),
                old_mode: diff.old_mode.clone(),
                new_mode: diff.new_mode.clone(),
                ..DiffFile::default()
            }
        })
        .collect()
}

// =============================================================================
// Preview execution: size gate, loading and failure state
// =============================================================================

/// One preview, with its size consent gate, its loading state while the renderer
/// returns [`PreviewState::Loading`], and its failure state.
pub struct PreviewSlot<'a> {
    preview: Option<&'a ArtifactsPreview>,
    file: &'a FileData,
    size: Option<u64>,
    labels: Labels,
    link: Option<LinkHandler>,
    link_href: Option<MarkdownHref>,
    on_show_code: Option<TxHandler>,
    fallback: Option<El>,
    ui: &'a Ui,
    open: Option<TxHandler>,
    download: Option<TxHandler>,
    width: f32,
    render_file_icon: Option<FileIconRenderer>,
    render_diff: Option<DiffRenderer>,
    previews: Vec<ArtifactsPreview>,
}

impl<'a> PreviewSlot<'a> {
    /// Starts the preview of `file`. `preview` is `None` when no preview matches the file.
    pub fn new(ui: &'a Ui, preview: Option<&'a ArtifactsPreview>, file: &'a FileData) -> PreviewSlot<'a> {
        PreviewSlot {
            preview,
            file,
            size: None,
            labels: Labels::default(),
            link: None,
            link_href: None,
            on_show_code: None,
            fallback: None,
            ui,
            open: None,
            download: None,
            width: 1024.0,
            render_file_icon: None,
            render_diff: None,
            previews: Vec::new(),
        }
    }

    /// The width the preview has. Default 1024.
    pub fn width(mut self, points: f32) -> Self {
        self.width = points;
        self
    }

    pub fn size(mut self, size: u64) -> Self {
        self.size = Some(size);
        self
    }

    pub fn labels(mut self, labels: &Labels) -> Self {
        self.labels = labels.clone();
        self
    }

    pub fn on_link_handler(mut self, handler: LinkHandler) -> Self {
        self.link = Some(handler);
        self
    }

    pub(crate) fn on_link_href(mut self, href: MarkdownHref) -> Self {
        self.link_href = Some(href);
        self
    }

    pub fn on_show_code<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_show_code = Some(handler.into_tx_handler());
        self
    }

    pub fn fallback(mut self, fallback: El) -> Self {
        self.fallback = Some(fallback);
        self
    }

    /// Calls the app's opener from the Open button on PDF, audio, video and HTML cards.
    pub fn on_open<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.open = Some(handler.into_tx_handler());
        self
    }

    /// Saves the file from the note under a preview that is cut short.
    pub fn on_download(mut self, handler: Option<TxHandler>) -> Self {
        self.download = handler;
        self
    }

    /// Draws file icons in the preview cards with the app's custom renderer.
    pub fn render_file_icon(mut self, render: Option<FileIconRenderer>) -> Self {
        self.render_file_icon = render;
        self
    }

    /// Draws diff previews with the app's custom diff renderer.
    pub fn render_diff(mut self, render: Option<DiffRenderer>) -> Self {
        self.render_diff = render;
        self
    }

    /// The previews whose icons file icons fall back to.
    pub fn previews(mut self, previews: Vec<ArtifactsPreview>) -> Self {
        self.previews = previews;
        self
    }

    pub fn build(self, k: &Theme, layer: &mut Vec<El>) -> El {
        let PreviewSlot {
            preview,
            file,
            size,
            labels,
            link,
            link_href,
            on_show_code,
            fallback,
            ui,
            open,
            download,
            width,
            render_file_icon,
            render_diff,
            previews,
        } = self;
        let size = size.unwrap_or_else(|| file_byte_size(file));
        let consent_key = format!("{}:{}", preview.map_or("", |p| p.id.as_str()), file.path);
        let shown = ui.artifacts.preview_shown(&consent_key);
        if size > preview_byte_limit(preview) && !shown {
            let lens = Rc::clone(&ui.lens);
            let key = consent_key.clone();
            let button = Button::new(labels.show_anyway.clone()).size(Size::Sm).on_press(TxHandler::from_erased(
                move |s, _tx| {
                    lens(s).artifacts.show_preview(&key);
                },
            ));
            return ArtifactsEmpty::new(labels.too_large_to_preview(&format_bytes(size)))
                .icon(file_icon(&file.path, render_file_icon.as_ref(), &previews, 32.0, k))
                .contents(button.build(k))
                .build(k);
        }
        let Some(preview) = preview else {
            return fallback.unwrap_or_else(col);
        };
        let menus = RefCell::new(Vec::new());
        let input = PreviewInput {
            path: &file.path,
            text: &file.file.contents,
            url: file.url.as_deref(),
            size,
            file,
            labels: &labels,
            link: link.as_ref(),
            link_href: link_href.as_ref(),
            theme: k,
            ui,
            open: open.as_ref(),
            download: download.as_ref(),
            width,
            layer: &menus,
            render_file_icon: render_file_icon.as_ref(),
            render_diff: render_diff.as_ref(),
            previews: &previews,
        };
        let drawn = (preview.render)(&input);
        layer.append(&mut menus.borrow_mut());
        match drawn {
            Ok(PreviewState::Ready(el)) => el,
            Ok(PreviewState::Loading) => ArtifactsLoading::new().label(labels.loading_preview.clone()).build(k),
            Err(_) => {
                let mut empty = ArtifactsEmpty::new(labels.preview_failed.clone())
                    .description(labels.something_went_wrong.clone())
                    .icon(file_icon(&file.path, render_file_icon.as_ref(), &previews, 32.0, k));
                if let Some(on_show_code) = on_show_code {
                    empty = empty
                        .contents(Button::new(labels.show_code.clone()).size(Size::Sm).on_press(on_show_code).build(k));
                }
                empty.build(k)
            }
        }
    }
}
