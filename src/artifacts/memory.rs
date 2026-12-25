//! What the Artifacts block remembers between frames.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use rune::{Image, ImageCache, Tx};

use super::previews::PatchMemory;

/// Previews, consent gates, open JSON nodes, measured widths and patch layouts of the Artifacts block.
pub(crate) struct ArtifactsMemory {
    images: PreviewImages,
    /// Files whose size consent gate has been accepted.
    shown: HashSet<String>,
    /// Open or closed JSON preview nodes, keyed by file path and node path.
    json: HashMap<String, bool>,
    /// The width a table or a bar of the Artifacts block was given, by key.
    measured_widths: HashMap<String, f32>,
    /// Layout and open files of patch previews, keyed by file path.
    patches: HashMap<String, PatchMemory>,
}

impl Default for ArtifactsMemory {
    fn default() -> ArtifactsMemory {
        ArtifactsMemory {
            images: PreviewImages::new(),
            shown: HashSet::new(),
            json: HashMap::new(),
            measured_widths: HashMap::new(),
            patches: HashMap::new(),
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

    /// Ends the frame: true while a requested picture is still decoding. Keeps the frame loop awake until it lands.
    pub(crate) fn pending(&self, tx: &mut Tx) -> bool {
        self.images.end_frame(tx)
    }
}

/// The most pictures kept at once.
const MAX_PICTURES: usize = 8;
/// The most bytes of picture source kept at once.
const MAX_PICTURE_BYTES: usize = 32 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Raster,
    Svg,
}

/// Pictures decoded for previews, owned by the window's [`crate::Ui`].
pub(crate) struct PreviewImages {
    cache: ImageCache,
    pictures: RefCell<Vec<Picture>>,
    used: Cell<u64>,
}

#[derive(Clone)]
struct Picture {
    kind: Kind,
    content: String,
    scale: f32,
    image: Option<Image>,
    bytes: usize,
    used: u64,
    asked_last: bool,
    asked_now: bool,
    drawn: bool,
}

fn is_settled(image: &Image) -> bool {
    image.is_ready() || image.error().is_some()
}

impl PreviewImages {
    fn new() -> PreviewImages {
        PreviewImages {
            cache: ImageCache::new(Arc::new(|| {})),
            pictures: RefCell::new(Vec::new()),
            used: Cell::new(0),
        }
    }

    /// Decodes a base64 or percent-encoded image data URL, or reuses the decode for the same URL text.
    ///
    /// Returns an error when the URL is not a supported data URL.
    pub(crate) fn raster(&self, url: &str) -> Result<Image, ()> {
        if let Some(picture) = self.find(Kind::Raster, url, 0.0) {
            return picture.image.clone().ok_or(());
        }
        let Some(bytes) = super::previews::data_url_bytes(url) else {
            self.store(Kind::Raster, url.to_owned(), 0.0, None, url.len(), true);
            return Err(());
        };
        let image = self.cache.load(Arc::<[u8]>::from(bytes));
        self.store(Kind::Raster, url.to_owned(), 0.0, Some(image.clone()), url.len(), false);
        Ok(image)
    }

    /// Rasterizes SVG text at `size` points and `scale` device pixels per point, or reuses a picture
    /// of the same text and scale. While a new scale decodes, the old picture stays on screen.
    pub(crate) fn svg(&self, text: &str, scale: f32) -> Image {
        if let Some(picture) = self.find(Kind::Svg, text, scale) {
            let image = picture.image.clone().expect("SVG picture has an image");
            if is_settled(&image) {
                return image;
            }
            if let Some(old) = self.find_other_scale(text, scale) {
                return old.image.clone().expect("old SVG picture has an image");
            }
            return image;
        }
        let old = self.find_other_scale(text, scale);
        let bytes: Arc<[u8]> = Arc::from(text.as_bytes());
        let image = self.cache.svg(bytes, 480.0, scale);
        self.store(Kind::Svg, text.to_owned(), scale, Some(image.clone()), text.len(), false);
        if let Some(old) = old {
            return old.image.clone().expect("old SVG picture has an image");
        }
        image
    }

    /// Marks the picture shown ready or failed, so the next poll stops asking for a repaint.
    pub(crate) fn drawn(&self, image: &Image) {
        let id = image.id();
        for picture in self.pictures.borrow_mut().iter_mut() {
            if picture.image.as_ref().is_some_and(|kept| kept.id() == id) {
                picture.drawn = true;
            }
        }
    }

    fn find(&self, kind: Kind, content: &str, scale: f32) -> Option<Picture> {
        let mut pictures = self.pictures.borrow_mut();
        let index = pictures
            .iter()
            .position(|p| p.kind == kind && p.scale.to_bits() == scale.to_bits() && p.content == content)?;
        let used = self.used.get() + 1;
        self.used.set(used);
        let picture = &mut pictures[index];
        picture.used = used;
        picture.asked_now = true;
        Some(picture.clone())
    }

    fn find_other_scale(&self, text: &str, scale: f32) -> Option<Picture> {
        let mut pictures = self.pictures.borrow_mut();
        let candidates =
            |p: &&Picture| p.kind == Kind::Svg && p.scale.to_bits() != scale.to_bits() && p.content == text;
        let settled = pictures
            .iter()
            .filter(candidates)
            .filter(|p| p.image.as_ref().is_some_and(is_settled))
            .max_by_key(|p| p.used);
        let pick = settled.or_else(|| pictures.iter().filter(candidates).max_by_key(|p| p.used))?;
        let index = pictures.iter().position(|p| std::ptr::eq(p, pick))?;
        let used = self.used.get() + 1;
        self.used.set(used);
        let picture = &mut pictures[index];
        picture.used = used;
        picture.asked_now = true;
        Some(picture.clone())
    }

    fn store(&self, kind: Kind, content: String, scale: f32, image: Option<Image>, bytes: usize, drawn: bool) {
        if bytes > MAX_PICTURE_BYTES {
            return;
        }
        let used = self.used.get() + 1;
        self.used.set(used);
        let mut pictures = self.pictures.borrow_mut();
        if kind == Kind::Svg {
            for picture in pictures.iter_mut() {
                if picture.kind == Kind::Svg && picture.content == content && picture.scale.to_bits() != scale.to_bits()
                {
                    // A newer scale replaces this one, so waiting on it no longer matters.
                    picture.drawn = true;
                }
            }
        }
        pictures.push(Picture { kind, content, scale, image, bytes, used, asked_last: true, asked_now: true, drawn });
        while pictures.len() > MAX_PICTURES || pictures.iter().map(|p| p.bytes).sum::<usize>() > MAX_PICTURE_BYTES {
            let Some(index) = pictures
                .iter()
                .enumerate()
                .filter(|(_, p)| !p.asked_now && !p.asked_last)
                .min_by_key(|(_, p)| p.used)
                .map(|(i, _)| i)
            else {
                break;
            };
            if let Some(image) = pictures.remove(index).image {
                self.cache.evict(image.id());
            }
        }
    }

    fn end_frame(&self, tx: &mut Tx) -> bool {
        let mut pictures = self.pictures.borrow_mut();
        let pending = pictures.iter().any(|picture| !picture.drawn);
        if pending {
            tx.wake_after(std::time::Duration::ZERO);
        }
        for picture in pictures.iter_mut() {
            picture.asked_last = picture.asked_now;
            picture.asked_now = false;
        }
        pending
    }
}
