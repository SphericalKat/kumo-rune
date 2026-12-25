//! What the Artifacts block remembers between frames.

use std::cell::RefCell;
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

    /// True while a requested picture is still decoding. Keeps the frame loop awake until it lands.
    pub(crate) fn pending(&self, tx: &mut Tx) -> bool {
        self.images.pending(tx)
    }
}

/// Pictures decoded for previews, owned by the window's [`crate::Ui`].
pub(crate) struct PreviewImages {
    cache: ImageCache,
    pictures: RefCell<HashMap<String, Picture>>,
}

struct Picture {
    image: Image,
    drawn: bool,
}

impl PreviewImages {
    fn new() -> PreviewImages {
        PreviewImages { cache: ImageCache::new(Arc::new(|| {})), pictures: RefCell::new(HashMap::new()) }
    }

    /// Decodes raster bytes, or reuses the last decode for `key`.
    pub(crate) fn raster(&self, key: &str, bytes: Arc<[u8]>) -> Image {
        if let Some(picture) = self.pictures.borrow().get(key) {
            return picture.image.clone();
        }
        let image = self.cache.load(bytes);
        self.pictures.borrow_mut().insert(key.to_owned(), Picture { image: image.clone(), drawn: false });
        image
    }

    /// Rasterizes SVG text at `size` points and `scale` device pixels per point.
    pub(crate) fn svg(&self, key: &str, bytes: Arc<[u8]>, size: f32, scale: f32) -> Image {
        if let Some(picture) = self.pictures.borrow().get(key) {
            return picture.image.clone();
        }
        let image = self.cache.svg(bytes, size, scale);
        self.pictures.borrow_mut().insert(key.to_owned(), Picture { image: image.clone(), drawn: false });
        image
    }

    /// Marks the picture shown ready or failed, so the next poll stops asking for a repaint.
    pub(crate) fn drawn(&self, key: &str) {
        if let Some(picture) = self.pictures.borrow_mut().get_mut(key) {
            picture.drawn = true;
        }
    }

    /// True while a requested picture is still decoding. Keeps the frame loop awake until it lands.
    fn pending(&self, tx: &mut Tx) -> bool {
        let pending = self.pictures.borrow().values().any(|picture| !picture.drawn);
        if pending {
            tx.wake_after(std::time::Duration::ZERO);
        }
        pending
    }
}
