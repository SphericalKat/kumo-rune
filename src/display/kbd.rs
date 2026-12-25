use rune::{El, row};

use crate::Theme;
use crate::base::{ringed, say};
use crate::type_::{XS, weight};

/// Draws keys such as `⌘K` as a small keycap. `keys` is one key or a chord.
pub fn kbd(keys: impl Into<String>, k: &Theme) -> El {
    let e = row().min_w(24.0).justify_center().px(6.0).py(4.0).radius(6.0).fill(k.base);
    ringed(e, 1.0, k.line, &[]).child(say(keys, weight(XS.mono(), 500.0), k.text_default))
}
