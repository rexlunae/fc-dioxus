//! Token values as typed data, for renderers that cannot read CSS.
//!
//! `cargo xtask sync-upstream` parses every upstream value when it generates the token
//! table, and fails on any syntax it does not know, so a renderer never parses CSS at
//! run time and a new kind of value upstream cannot slip through as text.

use crate::{Scheme, Token};

/// An sRGB colour. Upstream writes colours as hex or as `rgb(r g b / a)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    /// Red, 0 to 255.
    pub r: u8,
    /// Green, 0 to 255.
    pub g: u8,
    /// Blue, 0 to 255.
    pub b: u8,
    /// Opacity, 0.0 to 1.0.
    pub a: f32,
}

/// A CSS length, in the unit upstream wrote it in.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Length {
    /// Root em: a multiple of the root font size.
    Rem(f32),
    /// CSS pixels.
    Px(f32),
    /// A multiple of the element's own font size.
    Em(f32),
    /// A multiple of the width of the element font's `0` glyph.
    Ch(f32),
}

/// A timing function.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Easing {
    /// `linear`.
    Linear,
    /// `cubic-bezier(x1, y1, x2, y2)`.
    CubicBezier([f32; 4]),
}

/// One layer of a `box-shadow`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    /// Horizontal offset.
    pub x: Length,
    /// Vertical offset.
    pub y: Length,
    /// Blur radius.
    pub blur: Length,
    /// Spread distance.
    pub spread: Length,
    /// Shadow colour.
    pub color: Rgba,
}

/// The parts of a `font` shorthand, each another token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Font {
    /// Weight token.
    pub weight: Token,
    /// Size token.
    pub size: Token,
    /// Line height token.
    pub line_height: Token,
    /// Family token.
    pub family: Token,
}

/// A two-stop linear gradient collapsed from an upstream theme background image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearGradient {
    /// Gradient angle in CSS degrees (`0.0` = up, `90.0` = right, `180.0` = down).
    pub angle_deg: f32,
    /// First parsed colour stop.
    pub start: Rgba,
    /// Last parsed colour stop.
    pub end: Rgba,
}

/// A CSS border line style used by theme surface tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BorderStyle {
    /// `solid`.
    Solid,
    /// `dashed`.
    Dashed,
}

/// A token's value as typed data.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// An explicit `none` value.
    None,
    /// A colour.
    Color(Rgba),
    /// A two-stop linear gradient.
    Gradient(LinearGradient),
    /// A border line style.
    BorderStyle(BorderStyle),
    /// A length.
    Length(Length),
    /// A unitless number, including a bare `0`.
    Number(f32),
    /// A duration in milliseconds.
    Millis(f32),
    /// A timing function.
    Easing(Easing),
    /// Shadow layers, painted first to last.
    Shadows(&'static [Shadow]),
    /// A font shorthand.
    Font(Font),
    /// A font family list, in preference order.
    FontFamily(&'static [&'static str]),
    /// The value of another token.
    Alias(Token),
}

impl Token {
    /// The upstream value as typed data, with aliases followed to a concrete value.
    ///
    /// Upstream's token graph has no cycles; a chain longer than the token count is cut
    /// off and returned as the alias it stopped on.
    #[must_use]
    pub fn resolve(self, scheme: Scheme) -> Value {
        let mut value = self.typed(scheme);
        for _ in 0..Self::ALL.len() {
            match value {
                Value::Alias(next) => value = next.typed(scheme),
                other => return other,
            }
        }
        value
    }
}
