//! Token-backed styling helpers, colour mixing, and RTL-mirroring logical edges.

#![allow(dead_code, reason = "used by Phase 1 components in Tasks 4-8")]

use crate::{Direction, Theme, Token};
use fc_tokens::{Length as TokenLength, Value};
use gpui::{AbsoluteLength, DefiniteLength, Hsla, Length, Styled};

/// Estimated ratio of `1ch` (width of `0`) to `1em` for font-relative measures
/// (`--fc-size-measure`, `--fc-size-content-max`) in gpui layout.
const CH_TO_EM_RATIO: f32 = 0.55;

/// Background surface tokens from `utilities.css` and `tokens.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) enum SurfaceKind {
    /// Page canvas background (`--fc-color-bg-canvas`).
    Canvas,
    /// Default elevated surface (`--fc-color-bg-surface`).
    #[default]
    Surface,
    /// Subtle surface (`--fc-color-bg-subtle`).
    Subtle,
    /// Raised floating surface (`--fc-color-bg-raised`).
    Raised,
    /// Recessed inset surface (`--fc-color-bg-sunken`).
    Sunken,
    /// Overlay surface (`--fc-color-bg-overlay`).
    Overlay,
    /// Muted surface (`--fc-color-bg-muted`).
    Muted,
    /// Inverse high-contrast surface (`--fc-color-bg-inverse`).
    Inverse,
}

/// Applies inline-start padding, mirroring left/right when `direction` is RTL.
pub(crate) fn pad_start<E: Styled>(
    el: E,
    direction: Direction,
    length: impl Into<DefiniteLength> + Clone,
) -> E {
    if direction == Direction::Rtl {
        el.pr(length)
    } else {
        el.pl(length)
    }
}

/// Applies inline-end padding, mirroring right/left when `direction` is RTL.
pub(crate) fn pad_end<E: Styled>(
    el: E,
    direction: Direction,
    length: impl Into<DefiniteLength> + Clone,
) -> E {
    if direction == Direction::Rtl {
        el.pl(length)
    } else {
        el.pr(length)
    }
}

/// Applies inline-start margin, mirroring left/right when `direction` is RTL.
pub(crate) fn margin_start<E: Styled>(
    el: E,
    direction: Direction,
    length: impl Into<Length> + Clone,
) -> E {
    if direction == Direction::Rtl {
        el.mr(length)
    } else {
        el.ml(length)
    }
}

/// Applies inline-end margin, mirroring right/left when `direction` is RTL.
pub(crate) fn margin_end<E: Styled>(
    el: E,
    direction: Direction,
    length: impl Into<Length> + Clone,
) -> E {
    if direction == Direction::Rtl {
        el.ml(length)
    } else {
        el.mr(length)
    }
}

/// Applies inline-start border width, mirroring left/right when `direction` is RTL.
pub(crate) fn border_start<E: Styled>(el: E, direction: Direction, length: AbsoluteLength) -> E {
    if direction == Direction::Rtl {
        el.border_r(length)
    } else {
        el.border_l(length)
    }
}

/// Applies inline-end border width, mirroring right/left when `direction` is RTL.
pub(crate) fn border_end<E: Styled>(el: E, direction: Direction, length: AbsoluteLength) -> E {
    if direction == Direction::Rtl {
        el.border_l(length)
    } else {
        el.border_r(length)
    }
}

/// Blends `a` and `b` in premultiplied sRGB space, where `weight_b` in `0.0..=1.0`
/// controls `b`'s contribution (analogous to CSS `color-mix(in srgb, a, b p%)`).
#[must_use]
pub(crate) fn mix(a: Hsla, b: Hsla, weight_b: f32) -> Hsla {
    if weight_b.is_nan() {
        return a;
    }
    let t = weight_b.clamp(0.0, 1.0);
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    let ra = gpui::Rgba::from(a);
    let rb = gpui::Rgba::from(b);
    let wa = 1.0 - t;
    let wb = t;
    let alpha = ra.a * wa + rb.a * wb;
    if alpha <= 0.0 {
        return gpui::transparent_black();
    }
    gpui::Rgba {
        r: ((ra.r * ra.a * wa + rb.r * rb.a * wb) / alpha).clamp(0.0, 1.0),
        g: ((ra.g * ra.a * wa + rb.g * rb.a * wb) / alpha).clamp(0.0, 1.0),
        b: ((ra.b * ra.a * wa + rb.b * rb.a * wb) / alpha).clamp(0.0, 1.0),
        a: alpha.clamp(0.0, 1.0),
    }
    .into()
}

/// Scales a length token from `theme` by `scale`.
#[must_use]
pub(crate) fn scaled_length(theme: Theme, token: Token, scale: f32) -> Option<AbsoluteLength> {
    crate::theme::scale_absolute_length(theme.length(token)?, scale)
}

/// Resolves a character-width (`ch`), `em`, or absolute length token against
/// `font_size` in `theme`.
#[must_use]
pub(crate) fn ch_length(theme: Theme, token: Token, font_size: Token) -> Option<AbsoluteLength> {
    match token.resolve_in(
        theme.design(),
        theme.palette(),
        theme.scheme(),
        theme.contrast(),
    ) {
        Value::Length(TokenLength::Ch(ch)) if ch.is_finite() => {
            crate::theme::scale_absolute_length(theme.length(font_size)?, ch * CH_TO_EM_RATIO)
        }
        _ => theme.em_length(token, font_size),
    }
}

/// Converts a unitless line-height token to a gpui relative [`DefiniteLength`].
#[must_use]
pub(crate) fn line_height(theme: Theme, token: Token) -> Option<DefiniteLength> {
    theme
        .number(token)
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(gpui::relative)
}

/// Resolves the background colour for a semantic [`SurfaceKind`].
#[must_use]
pub(crate) fn surface_bg(theme: Theme, kind: SurfaceKind) -> Hsla {
    let token = match kind {
        SurfaceKind::Canvas => Token::ColorBgCanvas,
        SurfaceKind::Surface => Token::ColorBgSurface,
        SurfaceKind::Subtle => Token::ColorBgSubtle,
        SurfaceKind::Raised => Token::ColorBgRaised,
        SurfaceKind::Sunken => Token::ColorBgSunken,
        SurfaceKind::Overlay => Token::ColorBgOverlay,
        SurfaceKind::Muted => Token::ColorBgMuted,
        SurfaceKind::Inverse => Token::ColorBgInverse,
    };
    theme.color(token)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*, px, rems};

    #[test]
    fn logical_edge_helpers_mirror_under_rtl() {
        let len = px(12.0);
        let mut ltr_pad = pad_start(div(), Direction::Ltr, len);
        assert_eq!(ltr_pad.style().padding.left, Some(len.into()));
        assert_eq!(ltr_pad.style().padding.right, None);

        let mut rtl_pad = pad_start(div(), Direction::Rtl, len);
        assert_eq!(rtl_pad.style().padding.right, Some(len.into()));
        assert_eq!(rtl_pad.style().padding.left, None);

        let mut ltr_pad_end = pad_end(div(), Direction::Ltr, len);
        assert_eq!(ltr_pad_end.style().padding.right, Some(len.into()));
        let mut rtl_pad_end = pad_end(div(), Direction::Rtl, len);
        assert_eq!(rtl_pad_end.style().padding.left, Some(len.into()));

        let mut ltr_margin = margin_start(div(), Direction::Ltr, len);
        assert_eq!(ltr_margin.style().margin.left, Some(len.into()));
        let mut rtl_margin = margin_start(div(), Direction::Rtl, len);
        assert_eq!(rtl_margin.style().margin.right, Some(len.into()));

        let mut ltr_margin_end = margin_end(div(), Direction::Ltr, len);
        assert_eq!(ltr_margin_end.style().margin.right, Some(len.into()));
        let mut rtl_margin_end = margin_end(div(), Direction::Rtl, len);
        assert_eq!(rtl_margin_end.style().margin.left, Some(len.into()));

        let abs = AbsoluteLength::from(len);
        let mut ltr_border = border_start(div(), Direction::Ltr, abs);
        assert_eq!(ltr_border.style().border_widths.left, Some(abs));
        let mut rtl_border = border_start(div(), Direction::Rtl, abs);
        assert_eq!(rtl_border.style().border_widths.right, Some(abs));

        let mut ltr_border_end = border_end(div(), Direction::Ltr, abs);
        assert_eq!(ltr_border_end.style().border_widths.right, Some(abs));
        let mut rtl_border_end = border_end(div(), Direction::Rtl, abs);
        assert_eq!(rtl_border_end.style().border_widths.left, Some(abs));
    }

    #[test]
    fn mix_blends_srgb_and_handles_edge_weights() {
        let black = gpui::black();
        let white = gpui::white();
        assert_eq!(mix(black, white, 0.0), black);
        assert_eq!(mix(black, white, 1.0), white);
        assert_eq!(mix(black, white, -0.5), black);
        assert_eq!(mix(black, white, 2.0), white);
        assert_eq!(mix(black, white, f32::NAN), black);

        let mid = gpui::Rgba::from(mix(black, white, 0.5));
        assert!((mid.r - 0.5).abs() < 1e-4);
        assert!((mid.g - 0.5).abs() < 1e-4);
        assert!((mid.b - 0.5).abs() < 1e-4);
        assert!((mid.a - 1.0).abs() < 1e-4);

        let clear = gpui::transparent_black();
        assert!(mix(clear, clear, 0.5).is_transparent());
    }

    #[test]
    fn scaled_length_ch_length_line_height_and_surfaces_resolve_tokens() {
        let theme = Theme::new(Scheme::Light);
        assert_eq!(
            scaled_length(theme, Token::Space2, 2.0),
            Some(rems(1.0).into())
        );
        assert_eq!(
            scaled_length(theme, Token::BorderWidthThin, 3.0),
            Some(px(3.0).into())
        );
        assert_eq!(scaled_length(theme, Token::Space2, f32::NAN), None);
        assert_eq!(scaled_length(theme, Token::ColorAccentBg, 2.0), None);

        assert_eq!(
            ch_length(theme, Token::SizeMeasure, Token::FontSizeMd),
            Some(rems(65.0 * 0.55).into())
        );
        assert_eq!(
            line_height(theme, Token::LineHeightNormal),
            Some(gpui::relative(1.6))
        );

        assert_eq!(
            surface_bg(theme, SurfaceKind::Canvas),
            theme.color(Token::ColorBgCanvas)
        );
        assert_eq!(
            surface_bg(theme, SurfaceKind::Surface),
            theme.color(Token::ColorBgSurface)
        );
        assert_eq!(
            surface_bg(theme, SurfaceKind::Subtle),
            theme.color(Token::ColorBgSubtle)
        );
        assert_eq!(
            surface_bg(theme, SurfaceKind::Raised),
            theme.color(Token::ColorBgRaised)
        );
        assert_eq!(
            surface_bg(theme, SurfaceKind::Sunken),
            theme.color(Token::ColorBgSunken)
        );
        assert_eq!(
            surface_bg(theme, SurfaceKind::Overlay),
            theme.color(Token::ColorBgOverlay)
        );
        assert_eq!(
            surface_bg(theme, SurfaceKind::Muted),
            theme.color(Token::ColorBgMuted)
        );
        assert_eq!(
            surface_bg(theme, SurfaceKind::Inverse),
            theme.color(Token::ColorBgInverse)
        );
    }

    struct EdgeProbe(Direction);

    impl Render for EdgeProbe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let mut inner = div()
                .id("inner")
                .debug_selector(|| "inner".to_owned())
                .w(px(10.0))
                .h(px(10.0));
            inner = margin_start(inner, self.0, px(16.0));
            div().w(px(100.0)).flex().flex_row().child(inner)
        }
    }

    #[gpui::test]
    fn logical_margin_shifts_layout_bounds_between_ltr_and_rtl(cx: &mut TestAppContext) {
        let (_view, ltr_cx) = cx.add_window_view(|_, _| EdgeProbe(Direction::Ltr));
        ltr_cx.run_until_parked();
        let ltr_bounds = ltr_cx.debug_bounds("inner");
        assert_eq!(ltr_bounds.map(|b| b.origin.x), Some(px(16.0)));

        let (_view, rtl_cx) = cx.add_window_view(|_, _| EdgeProbe(Direction::Rtl));
        rtl_cx.run_until_parked();
        let rtl_bounds = rtl_cx.debug_bounds("inner");
        assert_eq!(rtl_bounds.map(|b| b.origin.x), Some(px(0.0)));
    }
}
