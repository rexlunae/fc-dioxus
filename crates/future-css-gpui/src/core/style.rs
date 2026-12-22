//! Token-backed styling helpers, colour mixing, and RTL-mirroring logical edges.

#![allow(dead_code, reason = "used by Phase 1 components in Tasks 4-8")]

use crate::{Direction, Theme, Token};
use fc_tokens::{Length as TokenLength, Value};
use gpui::{
    AbsoluteLength, BoxShadow, DefiniteLength, FontFeatures, FontWeight, Hsla, Length, Pixels,
    SharedString, Styled, UnderlineStyle,
};
use std::{sync::Arc, time::Duration};

/// Estimated ratio of `1ch` (width of `0`) to `1em` for font-relative measures
/// (`--fc-size-measure`, `--fc-size-content-max`) in gpui layout.
const CH_TO_EM_RATIO: f32 = 0.55;

/// CSS `rem` measure constants from `layout.css`, scaled from `Token::Space4` (`1rem`).
pub(crate) const GRID_AUTO_DENSE_REMS: f32 = 12.0;
pub(crate) const GRID_AUTO_DEFAULT_REMS: f32 = 16.0;
pub(crate) const GRID_AUTO_WIDE_REMS: f32 = 24.0;
pub(crate) const SIDEBAR_DEFAULT_BASIS_REMS: f32 = 20.0;
pub(crate) const CONTAINER_NARROW_REMS: f32 = 48.0;
pub(crate) const CONTAINER_DEFAULT_REMS: f32 = 80.0;
pub(crate) const CONTAINER_WIDE_REMS: f32 = 90.0;
pub(crate) const SIDEBAR_MAIN_GROW: f32 = 999.0;

/// Common aspect ratios for [`crate::components::layout::Frame`].
pub(crate) const RATIO_SQUARE: f32 = 1.0;
pub(crate) const RATIO_STANDARD: f32 = 4.0 / 3.0;
pub(crate) const RATIO_LANDSCAPE: f32 = 16.0 / 9.0;
pub(crate) const RATIO_WIDE: f32 = 21.0 / 9.0;
pub(crate) const RATIO_PORTRAIT: f32 = 3.0 / 4.0;

/// Relative `em` scales for [`crate::components::icon::IconSize`] (`icon.css`).
pub(crate) const ICON_SIZE_SM_EM: f32 = 1.0;
pub(crate) const ICON_SIZE_MD_EM: f32 = 1.25;
pub(crate) const ICON_SIZE_LG_EM: f32 = 1.5;

/// Width-to-height ratio for `.fc-spinner--dots` (`spinner.css`).
pub(crate) const SPINNER_DOTS_WIDTH_SCALE: f32 = 1.6;
/// Multipliers over `--fc-duration-normal` (`200ms`) for upstream spinner cycles (`spinner.css`).
pub(crate) const SPINNER_RING_DURATION_SCALE: f32 = 3.5; // 0.7s
pub(crate) const SPINNER_ARC_DURATION_SCALE: f32 = 4.5; // 0.9s
pub(crate) const SPINNER_DOTS_DURATION_SCALE: f32 = 6.0; // 1.2s
pub(crate) const SPINNER_PULSE_DURATION_SCALE: f32 = 8.0; // 1.6s
pub(crate) const SPINNER_BARS_DURATION_SCALE: f32 = 5.0; // 1.0s
pub(crate) const SPINNER_ORBIT_DURATION_SCALE: f32 = 7.0; // 1.4s
pub(crate) const SPINNER_SPARKLE_DURATION_SCALE: f32 = 8.0; // 1.6s
/// Reduced-motion slowdown multiplier (`--fc-spinner-slow: 3` in `spinner.css`).
pub(crate) const SPINNER_REDUCED_MOTION_SLOWDOWN: f32 = 3.0;

/// Relative `em` scales for `.fc-kbd` (`badge.css`).
pub(crate) const KBD_MIN_WIDTH_EM: f32 = 1.5;
pub(crate) const KBD_PAD_INLINE_EM: f32 = 0.35;
pub(crate) const KBD_FONT_SIZE_EM: f32 = 0.8;
pub(crate) const KBD_LINE_HEIGHT: f32 = 1.6;

/// Avatar size scales in `rem`, font ratio, overlap offset, and presence badge ratio (`avatar.css`).
pub(crate) const AVATAR_XS_REMS: f32 = 1.25;
pub(crate) const AVATAR_SM_REMS: f32 = 1.5;
pub(crate) const AVATAR_MD_REMS: f32 = 2.0;
pub(crate) const AVATAR_LG_REMS: f32 = 2.75;
pub(crate) const AVATAR_XL_REMS: f32 = 4.0;
pub(crate) const AVATAR_FONT_RATIO: f32 = 0.4;
pub(crate) const AVATAR_GROUP_OVERLAP_RATIO: f32 = -0.2;
pub(crate) const AVATAR_STATUS_RATIO: f32 = 0.28;
pub(crate) const AVATAR_STATUS_MIN_REMS: f32 = 0.375;

/// Mix ratios and fallback overlay opacities from `button.css`.
pub(crate) const BUTTON_SECONDARY_HOVER_BORDER_MIX: f32 = 0.40;
pub(crate) const BUTTON_SUBTLE_ACTIVE_OVERLAY_SCALE: f32 = 1.5;
const DEFAULT_HOVER_OVERLAY_OPACITY: f32 = 0.08;
const DEFAULT_PRESSED_OVERLAY_OPACITY: f32 = 0.12;
const FOCUS_RING_REM_PX: f32 = 16.0;

/// Mix ratios from `alert.css`.
pub(crate) const ALERT_BORDER_MIX: f32 = 0.35;
pub(crate) const ALERT_DISMISS_HOVER_MIX: f32 = 0.10;

/// Max inline measure in `rem` from `empty-state.css`.
pub(crate) const EMPTY_STATE_MAX_WIDTH_REMS: f32 = 28.0;

/// Scales, ratios, and durations from `loading.css`.
pub(crate) const SKELETON_SHIMMER_DURATION_SCALE: f32 = 8.0; // 1.6s
pub(crate) const SKELETON_SHIMMER_HIGHLIGHT_MIX: f32 = 0.60;
pub(crate) const SKELETON_TEXT_HEIGHT_RATIO: f32 = 0.75;
pub(crate) const SKELETON_TEXT_MARGIN_RATIO: f32 = 0.125;
pub(crate) const SKELETON_TEXT_LAST_WIDTH_FRACTION: f32 = 0.70;
pub(crate) const SKELETON_CIRCLE_REMS: f32 = 2.5;
pub(crate) const SKELETON_BLOCK_REMS: f32 = 8.0;
pub(crate) const PROGRESS_SWEEP_DURATION_SCALE: f32 = 7.0; // 1.4s
pub(crate) const PROGRESS_RING_SM_SIZE_REMS: f32 = 1.5;
pub(crate) const PROGRESS_RING_SM_STROKE_REMS: f32 = 0.1875;
pub(crate) const PROGRESS_RING_MD_SIZE_REMS: f32 = 2.5;
pub(crate) const PROGRESS_RING_MD_STROKE_REMS: f32 = 0.25;
pub(crate) const PROGRESS_RING_LG_SIZE_REMS: f32 = 4.0;
pub(crate) const PROGRESS_RING_LG_STROKE_REMS: f32 = 0.375;

/// Column/value width baselines in `rem` from `description-list.css`.
pub(crate) const DL_TERM_SIZE_REMS: f32 = 10.0;
pub(crate) const DL_VALUE_MIN_REMS: f32 = 12.0;
pub(crate) const DL_COMPACT_VALUE_MIN_REMS: f32 = 5.0;

/// Relative scales and `rem` baselines from `citation.css`.
pub(crate) const CITE_FONT_SIZE_EM: f32 = 0.7;
pub(crate) const CITE_BOX_EM: f32 = CITE_FONT_SIZE_EM * 1.25;
pub(crate) const CITE_MARGIN_INLINE_EM: f32 = CITE_FONT_SIZE_EM * 0.15;
pub(crate) const CITE_PAD_INLINE_EM: f32 = CITE_FONT_SIZE_EM * 0.3;
pub(crate) const CITE_LINE_HEIGHT: f32 = 1.0;
pub(crate) const CITATION_SOURCE_MIN_WIDTH_REMS: f32 = 12.0;
pub(crate) const CITATION_SOURCE_INDEX_SIZE_REMS: f32 = 1.5;

/// Inline code optical scale/padding (`base.css`) and copy-button hover tint (`code.css`).
pub(crate) const INLINE_CODE_FONT_SIZE_EM: f32 = 0.9375;
pub(crate) const INLINE_CODE_PAD_INLINE_EM: f32 = 0.25;
pub(crate) const CODE_COPY_HOVER_MIX: f32 = 0.10;

/// Keyboard horizontal scrolling constants shared by `ScrollX` and `CodeBlock`.
pub(crate) const HORIZONTAL_SCROLL_STEP_SCALE: f32 = 3.0;
const HORIZONTAL_SCROLL_FALLBACK_STEP_PX: f32 = 48.0;
pub(crate) const HORIZONTAL_SCROLL_PAGE_RATIO: f32 = 0.85;

/// Resolves the horizontal arrow-key scroll step from `Token::Space4` (`3 * 1rem`, fallback `48px`).
#[must_use]
pub(crate) fn horizontal_scroll_step(theme: Theme, rem_size: Pixels) -> Pixels {
    scaled_length(theme, Token::Space4, HORIZONTAL_SCROLL_STEP_SCALE).map_or_else(
        || gpui::px(HORIZONTAL_SCROLL_FALLBACK_STEP_PX),
        |length| length.to_pixels(rem_size),
    )
}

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

/// Applies symmetric inline (horizontal) padding (`padding-inline`).
pub(crate) fn pad_inline<E: Styled>(el: E, length: impl Into<DefiniteLength> + Clone) -> E {
    el.px(length)
}

/// Applies symmetric block (vertical) padding (`padding-block`).
pub(crate) fn pad_block<E: Styled>(el: E, length: impl Into<DefiniteLength> + Clone) -> E {
    el.py(length)
}

/// Applies symmetric inline (horizontal) margin (`margin-inline`).
pub(crate) fn margin_inline<E: Styled>(el: E, length: impl Into<Length> + Clone) -> E {
    el.mx(length)
}

/// Applies separate horizontal (column) and vertical (row) flex gaps.
pub(crate) fn gap_axes<E: Styled>(
    mut el: E,
    column_gap: impl Into<DefiniteLength>,
    row_gap: impl Into<DefiniteLength>,
) -> E {
    el.style().gap.width = Some(column_gap.into());
    el.style().gap.height = Some(row_gap.into());
    el
}

/// Enables OpenType `tnum` (tabular lining figures) for numeric alignment.
pub(crate) fn tabular_nums<E: Styled>(el: E) -> E {
    el.font_features(FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)])))
}

/// Token-backed underline style using `--fc-border-width-thin` thickness.
#[must_use]
pub(crate) fn underline_style(theme: Theme, color: Hsla) -> UnderlineStyle {
    let thickness = theme
        .length(Token::BorderWidthThin)
        .map_or_else(|| gpui::px(1.0), absolute_length_to_pixels);
    UnderlineStyle {
        thickness,
        color: Some(color),
        wavy: false,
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

/// Applies inline-start inset offset, mirroring left/right when `direction` is RTL.
pub(crate) fn inset_start<E: Styled>(
    el: E,
    direction: Direction,
    length: impl Into<Length> + Clone,
) -> E {
    if direction == Direction::Rtl {
        el.right(length)
    } else {
        el.left(length)
    }
}

/// Applies inline-end inset offset, mirroring right/left when `direction` is RTL.
pub(crate) fn inset_end<E: Styled>(
    el: E,
    direction: Direction,
    length: impl Into<Length> + Clone,
) -> E {
    if direction == Direction::Rtl {
        el.left(length)
    } else {
        el.right(length)
    }
}

/// Transparent colour helper so components avoid literal colour constructors.
#[must_use]
pub(crate) fn transparent_color() -> Hsla {
    gpui::transparent_black()
}

/// Overlay opacity for hovered neutral controls (`--fc-opacity-hover-overlay`).
#[must_use]
pub(crate) fn hover_overlay_opacity(theme: Theme) -> f32 {
    theme
        .number(Token::OpacityHoverOverlay)
        .filter(|value| value.is_finite())
        .unwrap_or(DEFAULT_HOVER_OVERLAY_OPACITY)
        .clamp(0.0, 1.0)
}

/// Overlay opacity for pressed neutral controls (`--fc-opacity-pressed-overlay`).
#[must_use]
pub(crate) fn pressed_overlay_opacity(theme: Theme) -> f32 {
    theme
        .number(Token::OpacityPressedOverlay)
        .filter(|value| value.is_finite())
        .unwrap_or(DEFAULT_PRESSED_OVERLAY_OPACITY)
        .clamp(0.0, 1.0)
}

/// Resolves an [`AbsoluteLength`] to [`Pixels`] using the `16px` root rem baseline.
#[must_use]
fn absolute_length_to_pixels(length: AbsoluteLength) -> Pixels {
    match length {
        AbsoluteLength::Pixels(value) => value,
        AbsoluteLength::Rems(value) => gpui::px(value.0 * FOCUS_RING_REM_PX),
    }
}

/// Two-ring focus indicator matching upstream's `:focus-visible` offset gap
/// (`--fc-space-0-5` in `--fc-color-focus-ring-offset`) surrounded by the focus
/// ring (`--fc-border-width-focus` in `--fc-color-focus-ring`).
///
/// GPUI paints shadows in slice order, so the wider outer ring goes first and
/// the inner offset ring paints on top of it.
#[must_use]
pub(crate) fn focus_ring_shadows(theme: Theme) -> Vec<BoxShadow> {
    let zero = gpui::px(0.0);
    let offset = theme
        .length(Token::Space05)
        .map_or(zero, absolute_length_to_pixels);
    let ring = theme
        .length(Token::BorderWidthFocus)
        .map_or(zero, absolute_length_to_pixels);
    let outer_spread = offset + ring;
    let ring_color = theme.color(Token::ColorFocusRing);
    let offset_color = theme.color(Token::ColorFocusRingOffset);
    vec![
        BoxShadow::new(zero, zero, ring_color)
            .blur_radius(zero)
            .spread_radius(outer_spread),
        BoxShadow::new(zero, zero, offset_color)
            .blur_radius(zero)
            .spread_radius(offset),
    ]
}

/// Relative line-height helper for CSS unitless line-height multipliers.
#[must_use]
pub(crate) fn relative_line_height(multiplier: f32) -> DefiniteLength {
    gpui::relative(multiplier)
}

/// Scales a theme duration token by `scale`, defaulting to a non-zero fallback
/// only if the token is missing or `scale` is non-positive.
#[must_use]
pub(crate) fn scaled_duration(theme: Theme, token: Token, scale: f32) -> Duration {
    let base = theme
        .duration(token)
        .unwrap_or_else(|| Duration::from_millis(200));
    if !scale.is_finite() || scale <= 0.0 {
        return base;
    }
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "finite positive scaled duration fits easily within u64 microseconds"
    )]
    let micros = (base.as_secs_f64() * f64::from(scale) * 1_000_000.0).round() as u64;
    Duration::from_micros(micros.max(1))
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

/// Zero length derived from `Token::Space0`.
#[must_use]
pub(crate) fn zero_length(theme: Theme) -> AbsoluteLength {
    theme
        .length(Token::Space0)
        .unwrap_or_else(|| gpui::px(0.0).into())
}

/// Full container fraction (`100%`).
#[must_use]
pub(crate) fn full_fraction() -> DefiniteLength {
    gpui::relative(1.0)
}

/// Clamped container fraction in `0.0..=1.0`.
#[must_use]
pub(crate) fn relative_fraction(fraction: f32) -> DefiniteLength {
    let clamped = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    gpui::relative(clamped)
}

/// Resolves a multiple of the body line-height box (`1lh` = `--fc-font-size-md` ×
/// `--fc-line-height-normal`) from `theme`.
#[must_use]
pub(crate) fn body_line_box(theme: Theme, multiple: f32) -> Option<AbsoluteLength> {
    let lh = theme.number(Token::LineHeightNormal).unwrap_or(1.5);
    scaled_length(theme, Token::FontSizeMd, lh * multiple)
}

/// Scales the root `1rem` spacing unit (`Token::Space4`) for layout measures
/// declared in `rem` in `layout.css`.
#[must_use]
pub(crate) fn layout_rems(theme: Theme, multiple: f32) -> Option<AbsoluteLength> {
    scaled_length(theme, Token::Space4, multiple)
}

/// Sets horizontal flex flow, reversing item order when `direction` is RTL.
pub(crate) fn row_direction<E: Styled>(el: E, direction: Direction) -> E {
    if direction == Direction::Rtl {
        el.flex_row_reverse()
    } else {
        el.flex_row()
    }
}

/// Packs flex items at inline-start (`justify-start` in LTR, `justify-end` in RTL).
pub(crate) fn justify_start<E: Styled>(el: E, direction: Direction) -> E {
    if direction == Direction::Rtl {
        el.justify_end()
    } else {
        el.justify_start()
    }
}

/// Packs flex items at inline-end (`justify-end` in LTR, `justify-start` in RTL).
pub(crate) fn justify_end<E: Styled>(el: E, direction: Direction) -> E {
    if direction == Direction::Rtl {
        el.justify_start()
    } else {
        el.justify_end()
    }
}

/// Aligns text to inline-start (left in LTR, right in RTL).
pub(crate) fn text_start<E: Styled>(el: E, direction: Direction) -> E {
    if direction == Direction::Rtl {
        el.text_right()
    } else {
        el.text_left()
    }
}

/// Aligns text to inline-end (right in LTR, left in RTL).
pub(crate) fn text_end<E: Styled>(el: E, direction: Direction) -> E {
    if direction == Direction::Rtl {
        el.text_left()
    } else {
        el.text_right()
    }
}

/// Applies explicit font tokens (family, size, weight, line height) from `theme`.
pub(crate) fn apply_font_tokens<E: Styled>(
    mut el: E,
    theme: Theme,
    family: Token,
    size: Token,
    weight: Token,
    lh: Token,
) -> E {
    if let Some(name) = theme.font_family(family) {
        el = el.font_family(name);
    }
    if let Some(font_size) = theme.length(size) {
        el = el.text_size(font_size);
    }
    el = el.font_weight(theme.font_weight(weight));
    if let Some(lh) = line_height(theme, lh) {
        el = el.line_height(lh);
    }
    el
}

/// Resolves a composite `--fc-type-*` [`Value::Font`] token and applies its
/// family, size, weight, and line height to `el`.
pub(crate) fn apply_type_token<E: Styled>(el: E, theme: Theme, type_token: Token) -> E {
    if let Value::Font(font) = type_token.resolve_in(
        theme.design(),
        theme.palette(),
        theme.scheme(),
        theme.contrast(),
    ) {
        apply_font_tokens(
            el,
            theme,
            font.family,
            font.size,
            font.weight,
            font.line_height,
        )
    } else {
        el
    }
}

/// Resolved font metrics for a composite `--fc-type-*` token.
#[derive(Debug, Clone)]
pub(crate) struct FontParts {
    pub(crate) family: Option<SharedString>,
    pub(crate) size: Option<AbsoluteLength>,
    pub(crate) weight: FontWeight,
    pub(crate) line_height: Option<DefiniteLength>,
}

/// Extracts resolved font fields from a `--fc-type-*` token.
#[must_use]
pub(crate) fn type_font_parts(theme: Theme, type_token: Token) -> Option<FontParts> {
    match type_token.resolve_in(
        theme.design(),
        theme.palette(),
        theme.scheme(),
        theme.contrast(),
    ) {
        Value::Font(font) => Some(FontParts {
            family: theme.font_family(font.family),
            size: theme.length(font.size),
            weight: theme.font_weight(font.weight),
            line_height: line_height(theme, font.line_height),
        }),
        _ => None,
    }
}

/// Applies `.fc-u-visually-hidden` styling from `utilities.css`:
/// positioned out of flow in a `1px` (`--fc-space-px`) clipped box with negative
/// margin so assistive technology keeps the content without affecting visual layout.
pub(crate) fn visually_hidden<E: Styled>(mut el: E, theme: Theme) -> E {
    let zero = zero_length(theme);
    el = el
        .absolute()
        .overflow_hidden()
        .whitespace_nowrap()
        .p(zero)
        .border(zero);
    if let Some(one_px) = theme.length(Token::SpacePx) {
        el = el.w(one_px).h(one_px);
    }
    if let Some(neg_px) = scaled_length(theme, Token::SpacePx, -1.0) {
        el = el.m(neg_px);
    }
    el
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

    #[test]
    fn layout_rems_direction_helpers_and_type_tokens_resolve() {
        let theme = Theme::new(Scheme::Light);
        assert_eq!(
            layout_rems(theme, SIDEBAR_DEFAULT_BASIS_REMS),
            Some(rems(20.0).into())
        );
        assert_eq!(zero_length(theme), px(0.0).into());

        let mut ltr_row = row_direction(div(), Direction::Ltr);
        assert_eq!(
            ltr_row.style().flex_direction,
            Some(gpui::FlexDirection::Row)
        );
        let mut rtl_row = row_direction(div(), Direction::Rtl);
        assert_eq!(
            rtl_row.style().flex_direction,
            Some(gpui::FlexDirection::RowReverse)
        );

        let mut ltr_start = justify_start(div(), Direction::Ltr);
        assert_eq!(
            ltr_start.style().justify_content,
            Some(gpui::JustifyContent::Start)
        );
        let mut rtl_start = justify_start(div(), Direction::Rtl);
        assert_eq!(
            rtl_start.style().justify_content,
            Some(gpui::JustifyContent::End)
        );
        let mut rtl_end = justify_end(div(), Direction::Rtl);
        assert_eq!(
            rtl_end.style().justify_content,
            Some(gpui::JustifyContent::Start)
        );

        let mut ltr_txt = text_start(div(), Direction::Ltr);
        assert_eq!(ltr_txt.style().text.text_align, Some(gpui::TextAlign::Left));
        let mut rtl_txt = text_start(div(), Direction::Rtl);
        assert_eq!(
            rtl_txt.style().text.text_align,
            Some(gpui::TextAlign::Right)
        );
        let mut rtl_txt_end = text_end(div(), Direction::Rtl);
        assert_eq!(
            rtl_txt_end.style().text.text_align,
            Some(gpui::TextAlign::Left)
        );

        let mut typed = apply_type_token(div(), theme, Token::TypeHeading1);
        assert_eq!(
            typed.style().text.font_size,
            theme.length(Token::FontSize4xl)
        );
        assert_eq!(
            typed.style().text.font_weight,
            Some(theme.font_weight(Token::FontWeightSemibold))
        );
        assert!(type_font_parts(theme, Token::ColorAccentBg).is_none());

        let mut hidden = visually_hidden(div(), theme);
        assert_eq!(hidden.style().position, Some(gpui::Position::Absolute));
        assert_eq!(
            hidden.style().size.width,
            theme.length(Token::SpacePx).map(Into::into)
        );

        let offset = px(8.0);
        let mut ltr_start_inset = inset_start(div(), Direction::Ltr, offset);
        assert_eq!(ltr_start_inset.style().inset.left, Some(offset.into()));
        let mut rtl_start_inset = inset_start(div(), Direction::Rtl, offset);
        assert_eq!(rtl_start_inset.style().inset.right, Some(offset.into()));
        let mut ltr_end_inset = inset_end(div(), Direction::Ltr, offset);
        assert_eq!(ltr_end_inset.style().inset.right, Some(offset.into()));
        let mut rtl_end_inset = inset_end(div(), Direction::Rtl, offset);
        assert_eq!(rtl_end_inset.style().inset.left, Some(offset.into()));

        assert_eq!(
            scaled_duration(theme, Token::DurationNormal, SPINNER_RING_DURATION_SCALE),
            Duration::from_millis(700)
        );
        assert_eq!(
            scaled_duration(theme, Token::DurationNormal, f32::NAN),
            Duration::from_millis(200)
        );

        let rings = focus_ring_shadows(theme);
        assert_eq!(rings.len(), 2);
        assert_eq!(
            rings.first().map(|s| s.color),
            Some(theme.color(Token::ColorFocusRing))
        );
        assert_eq!(
            rings.get(1).map(|s| s.color),
            Some(theme.color(Token::ColorFocusRingOffset))
        );
        assert!(rings.first().is_some_and(|outer| {
            rings
                .get(1)
                .is_some_and(|inner| outer.spread_radius > inner.spread_radius)
        }));
        assert!((hover_overlay_opacity(theme) - 0.08).abs() < 1e-4);
        assert!((pressed_overlay_opacity(theme) - 0.12).abs() < 1e-4);
    }
}
