//! Window splitter arithmetic, ported from upstream's `splitter.ts`. Shared with
//! future-css-gpui through [`fc_spec::splitter`]; this adds the Dioxus key adapter.

use dioxus::prelude::Key;
pub use fc_spec::splitter::{drag_value, settle, KeyContext, SplitUnit};

/// The value a key asks for, and the size to remember for Enter, or `None` for keys the
/// splitter leaves alone. See [`fc_spec::splitter::key_value`].
///
/// ```
/// use dioxus::prelude::Key;
/// use fc_dioxus::behavior::splitter::{key_value, KeyContext};
/// let bar = KeyContext { inline: true, rtl: false, growth: 1.0, current: 35.0, min: 15.0, max: 70.0, step: 5.0, restore: None };
/// assert_eq!(key_value(&Key::ArrowRight, false, bar), Some((40.0, None)));
/// assert_eq!(key_value(&Key::Enter, false, bar), Some((15.0, Some(35.0))));
/// assert_eq!(key_value(&Key::ArrowDown, false, bar), None);
/// ```
#[must_use]
pub fn key_value(key: &Key, shift: bool, bar: KeyContext) -> Option<(f64, Option<f64>)> {
    fc_spec::splitter::key_value(super::spec_key(key)?, shift, bar)
}
