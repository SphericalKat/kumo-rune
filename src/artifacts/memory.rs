//! What the Artifacts block remembers between frames.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use rune::{Image, ImageCache, Tx};

use super::media::MediaMemory;
use super::previews::PatchMemory;
use super::refresh::ArtifactsRefresh;

/// What the Artifacts block keeps in the window's [`crate::Ui`].
pub(crate) struct ArtifactsMemory {
    images: PreviewImages,
    /// The players of the open audio and video files.
    pub(super) media: MediaMemory,
    /// Files whose size consent gate has been accepted.
    shown: HashSet<String>,
    /// Open or closed JSON preview nodes, keyed by file path and node path.
    json: HashMap<String, bool>,
    /// The width a table or a bar of the Artifacts block was given, by key.
    measured_widths: HashMap<String, f32>,
    /// The open finders, by the key of their cell.
    open_finders: HashMap<String, OpenFinder>,
    /// Layout and open files of patch previews, keyed by file path.
    patches: HashMap<String, PatchMemory>,
    /// The refresh timers of the blocks, by block key.
    pub(super) refresh: ArtifactsRefresh,
}

/// Seconds that the finder takes to open.
const FINDER_OPENS: f64 = 0.2;

/// A finder that is open.
struct OpenFinder {
    /// When it began to open.
    since: f64,
    follows: bool,
}

impl Default for ArtifactsMemory {
    fn default() -> ArtifactsMemory {
        ArtifactsMemory {
            images: PreviewImages::new(),
            media: MediaMemory::default(),
            shown: HashSet::new(),
            json: HashMap::new(),
            measured_widths: HashMap::new(),
            open_finders: HashMap::new(),
            patches: HashMap::new(),
            refresh: ArtifactsRefresh::default(),
        }
    }
}

impl ArtifactsMemory {
    pub(crate) fn images(&self) -> &PreviewImages {
        &self.images
    }

    pub(crate) fn preview_shown(&self, key: &str) -> bool {
        self.shown.contains(key)
    }

    pub(crate) fn show_preview(&mut self, key: &str) {
        self.shown.insert(key.to_owned());
    }

    pub(crate) fn json_open(&self, key: &str, default: bool) -> bool {
        self.json.get(key).copied().unwrap_or(default)
    }

    pub(crate) fn set_json_open(&mut self, key: &str, open: bool) {
        self.json.insert(key.to_owned(), open);
    }

    pub(crate) fn preview_patch(&self, key: &str) -> Option<&PatchMemory> {
        self.patches.get(key)
    }

    pub(crate) fn preview_patch_mut(&mut self, key: &str) -> &mut PatchMemory {
        self.patches.entry(key.to_owned()).or_default()
    }

    pub(crate) fn measured_width(&self, key: &str) -> Option<f32> {
        self.measured_widths.get(key).copied()
    }

    pub(crate) fn set_measured_width(&mut self, key: &str, width: f32) {
        self.measured_widths.insert(key.to_owned(), width);
    }

    /// Whether the finder in `cell` takes a new width at once. Kumo's open field is `w-full`, and CSS does not animate a
    /// percentage, so it follows its cell. Opening and closing animate.
    pub(crate) fn finder_follows(&self, cell: &str) -> bool {
        self.open_finders.get(cell).is_some_and(|finder| finder.follows)
    }

    /// Records that the finder in `cell` has begun to open or to close.
    pub(crate) fn note_finder(&mut self, cell: &str, open: bool, clock: f64) {
        if open {
            self.open_finders.entry(cell.to_owned()).or_insert(OpenFinder { since: clock, follows: false });
        } else {
            self.open_finders.remove(cell);
        }
    }

    /// Records a new width of a finder's cell. A finder that is fully open follows from now on.
    pub(crate) fn resize_finder_cell(&mut self, cell: &str, width: f32, clock: f64) {
        self.set_measured_width(cell, width);
        if let Some(finder) = self.open_finders.get_mut(cell) {
            finder.follows |= clock - finder.since > FINDER_OPENS;
        }
    }

    /// Runs the refresh timers and waits for pictures. Returns whether the view must be built again.
    pub(crate) fn poll(&self, clock: f64, tx: &mut Tx) -> bool {
        self.refresh.poll(clock, tx) | self.images.poll(tx) | self.media.poll(clock, tx)
    }
}

/// How many pictures the cache keeps, unless one build shows more.
const MAX_PICTURES: usize = 8;

/// How many bytes of picture source the cache keeps, unless one build shows more.
const MAX_PICTURE_BYTES: usize = 32 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Raster,
    Svg,
}

/// The pictures of the previews, found by their content, so that new bytes never show an old picture.
pub(crate) struct PreviewImages {
    cache: ImageCache,
    pictures: RefCell<Vec<Picture>>,
    /// The times of the last two builds that asked for a picture.
    builds: Cell<[f64; 2]>,
}

struct Picture {
    kind: Kind,
    content: String,
    scale: f32,
    /// `None` when the content is no picture data at all.
    image: Option<Image>,
    /// When a build last asked for it.
    seen: f64,
    /// It is decoded or failed, and the view knows.
    settled: bool,
}

fn is_settled(image: &Image) -> bool {
    image.is_ready() || image.error().is_some()
}

impl PreviewImages {
    fn new() -> PreviewImages {
        PreviewImages {
            cache: ImageCache::new(Arc::new(|| {})),
            pictures: RefCell::new(Vec::new()),
            builds: Cell::new([f64::NEG_INFINITY; 2]),
        }
    }

    /// The picture in a data URL, or `None` when `url` is not one.
    pub(crate) fn raster(&self, url: &str, now: f64) -> Option<Image> {
        self.ask(Kind::Raster, url, 0.0, now, || {
            super::previews::data_url_bytes(url).map(|bytes| self.cache.load(Arc::<[u8]>::from(bytes)))
        })
    }

    /// SVG text drawn 480 points high for a screen of `scale`. The picture for the old scale stays until the new one is
    /// ready.
    pub(crate) fn svg(&self, text: &str, scale: f32, now: f64) -> Option<Image> {
        let image = self.ask(Kind::Svg, text, scale, now, || {
            Some(self.cache.svg(Arc::<[u8]>::from(text.as_bytes()), 480.0, scale))
        })?;
        if is_settled(&image) {
            return Some(image);
        }
        let mut pictures = self.pictures.borrow_mut();
        let old = pictures.iter_mut().find(|picture| {
            picture.kind == Kind::Svg && picture.image.as_ref().is_some_and(Image::is_ready) && picture.content == text
        });
        let Some(old) = old else { return Some(image) };
        old.seen = now;
        old.image.clone()
    }

    fn ask(
        &self,
        kind: Kind,
        content: &str,
        scale: f32,
        now: f64,
        decode: impl FnOnce() -> Option<Image>,
    ) -> Option<Image> {
        let [_, last] = self.builds.get();
        if now > last {
            self.builds.set([last, now]);
        }
        let mut pictures = self.pictures.borrow_mut();
        let known = pictures
            .iter_mut()
            .find(|p| p.kind == kind && p.scale.to_bits() == scale.to_bits() && p.content == content);
        if let Some(picture) = known {
            picture.seen = now;
            return picture.image.clone();
        }
        let image = decode();
        pictures.push(Picture {
            kind,
            content: content.to_owned(),
            scale,
            image: image.clone(),
            seen: now,
            settled: image.is_none(),
        });
        self.trim(&mut pictures);
        image
    }

    /// Drops the pictures that were not asked for the longest, but none that the last two builds asked for.
    fn trim(&self, pictures: &mut Vec<Picture>) {
        let [keep_from, _] = self.builds.get();
        while pictures.len() > MAX_PICTURES
            || pictures.iter().map(|picture| picture.content.len()).sum::<usize>() > MAX_PICTURE_BYTES
        {
            let oldest = (0..pictures.len()).min_by(|a, b| pictures[*a].seen.total_cmp(&pictures[*b].seen));
            let Some(oldest) = oldest.filter(|index| pictures[*index].seen < keep_from) else { return };
            if let Some(image) = pictures.remove(oldest).image {
                self.cache.evict(image.id());
            }
        }
    }

    /// Asks again while a picture decodes, and returns true once for each picture that got ready or failed.
    fn poll(&self, tx: &mut Tx) -> bool {
        let mut changed = false;
        for picture in self.pictures.borrow_mut().iter_mut().filter(|picture| !picture.settled) {
            if picture.image.as_ref().is_none_or(is_settled) {
                picture.settled = true;
                changed = true;
            } else {
                tx.wake_after(std::time::Duration::ZERO);
            }
        }
        changed
    }
}
