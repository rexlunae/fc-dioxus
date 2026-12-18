//! Token vocabulary generated from the pinned future-css build.
//!
//! Regenerate with `cargo xtask sync-upstream`. Values, designs, palettes,
//! high-contrast overrides, and icons are upstream data, never authored here.
#![forbid(unsafe_code)]

mod generated;
mod icons;
mod themes;
mod value;
pub use generated::Token;
pub use icons::{IconName, ICON_STROKE_WIDTH, ICON_VIEWBOX};
pub use themes::{Contrast, Design, Palette, ThemeToken};
pub use value::{BorderStyle, Easing, Font, Length, LinearGradient, Rgba, Shadow, Value};

/// The schemes represented in upstream's token JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Scheme {
    /// Light scheme.
    #[default]
    Light,
    /// Dark scheme.
    Dark,
}
