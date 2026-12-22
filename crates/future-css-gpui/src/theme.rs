//! Token values as gpui types.

use fc_spec::Direction;
use fc_tokens::{
    BorderStyle, Contrast, Design, Length, Palette, Rgba, Scheme, ThemeToken, Token, Value,
};
use gpui::{
    AbsoluteLength, App, Background, BoxShadow, FontWeight, Global, Hsla, Pixels, SharedString,
    WindowAppearance, linear_color_stop, linear_gradient, px, rems,
};
use std::time::Duration;

/// The active future-css theme: which design, palette, scheme, contrast, and
/// reading direction components use.
///
/// Install it once with [`Theme::install`] or [`Theme::install_with`], and
/// mutate live with [`Theme::set_design`], [`Theme::set_palette`],
/// [`Theme::set_scheme`], [`Theme::set_contrast`], or [`Theme::set_direction`].
/// Components read it through [`ActiveTheme::fc_theme`], which falls back to the
/// default light theme when none is installed rather than failing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Theme {
    design: Design,
    palette: Palette,
    scheme: Scheme,
    contrast: Contrast,
    direction: Direction,
}

impl Global for Theme {}

impl Theme {
    /// A theme for one scheme using the default design, palette, standard
    /// contrast, and left-to-right direction.
    #[must_use]
    pub const fn new(scheme: Scheme) -> Self {
        Self {
            design: Design::Future,
            palette: Palette::Default,
            scheme,
            contrast: Contrast::Standard,
            direction: Direction::Ltr,
        }
    }

    /// A theme with explicit design, palette, scheme, contrast, and direction.
    #[must_use]
    pub const fn with_config(
        design: Design,
        palette: Palette,
        scheme: Scheme,
        contrast: Contrast,
        direction: Direction,
    ) -> Self {
        Self {
            design,
            palette,
            scheme,
            contrast,
            direction,
        }
    }

    /// The scheme that matches a window's system appearance.
    #[must_use]
    pub fn for_appearance(appearance: WindowAppearance) -> Self {
        Self::new(match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Scheme::Dark,
            _ => Scheme::Light,
        })
    }

    /// Makes the default theme for `scheme` the active global theme.
    pub fn install(cx: &mut App, scheme: Scheme) {
        Self::install_with(cx, Self::new(scheme));
    }

    /// Makes `theme` the active global theme that every component reads.
    pub fn install_with(cx: &mut App, theme: Self) {
        cx.set_global(theme);
    }

    /// Updates the active theme's design preset and notifies global observers.
    pub fn set_design(cx: &mut App, design: Design) {
        update_global_theme(cx, |theme| theme.design = design);
    }

    /// Updates the active theme's colour palette and notifies global observers.
    pub fn set_palette(cx: &mut App, palette: Palette) {
        update_global_theme(cx, |theme| theme.palette = palette);
    }

    /// Updates the active theme's light/dark scheme and notifies global observers.
    pub fn set_scheme(cx: &mut App, scheme: Scheme) {
        update_global_theme(cx, |theme| theme.scheme = scheme);
    }

    /// Updates the active theme's contrast mode and notifies global observers.
    pub fn set_contrast(cx: &mut App, contrast: Contrast) {
        update_global_theme(cx, |theme| theme.contrast = contrast);
    }

    /// Updates the active theme's reading direction and notifies global observers.
    pub fn set_direction(cx: &mut App, direction: Direction) {
        update_global_theme(cx, |theme| theme.direction = direction);
    }

    /// The design preset this theme draws.
    #[must_use]
    pub const fn design(self) -> Design {
        self.design
    }

    /// The colour palette this theme draws.
    #[must_use]
    pub const fn palette(self) -> Palette {
        self.palette
    }

    /// The scheme this theme draws.
    #[must_use]
    pub const fn scheme(self) -> Scheme {
        self.scheme
    }

    /// The contrast mode this theme draws.
    #[must_use]
    pub const fn contrast(self) -> Contrast {
        self.contrast
    }

    /// The inline reading direction this theme draws.
    #[must_use]
    pub const fn direction(self) -> Direction {
        self.direction
    }

    #[must_use]
    fn resolve_token(self, token: Token) -> Value {
        token.resolve_in(self.design, self.palette, self.scheme, self.contrast)
    }

    /// A colour token resolved through the theme cascade. A token that is not a
    /// colour gives transparent, so a wrong token is invisible rather than a crash;
    /// the parity tests catch it.
    #[must_use]
    pub fn color(self, token: Token) -> Hsla {
        match self.resolve_token(token) {
            Value::Color(color) => hsla(color),
            _ => gpui::transparent_black(),
        }
    }

    /// A theme-only colour token (such as card or button primary tokens). Returns
    /// `None` if the token resolves to something other than a colour (e.g. `none`
    /// or a gradient).
    #[must_use]
    pub fn theme_color(self, token: ThemeToken) -> Option<Hsla> {
        match token.resolve(self.design, self.palette, self.scheme, self.contrast)? {
            Value::Color(color) => Some(hsla(color)),
            _ => None,
        }
    }

    /// A length token in units gpui lays out without a font: rem and px. Lengths
    /// relative to the element's font (em, ch) and other kinds of token give `None`.
    #[must_use]
    pub fn length(self, token: Token) -> Option<AbsoluteLength> {
        length_from_value(self.resolve_token(token))
    }

    /// A theme-only length token (such as `--fc-border-width-control`) in rem or px.
    #[must_use]
    pub fn theme_length(self, token: ThemeToken) -> Option<AbsoluteLength> {
        length_from_value(token.resolve(self.design, self.palette, self.scheme, self.contrast)?)
    }

    /// A font-relative `em` length resolved against `font_size`, or an absolute
    /// length (`rem`, `px`, `0`) directly. Character-width (`ch`) and non-length
    /// tokens return `None`.
    #[must_use]
    pub fn em_length(self, token: Token, font_size: Token) -> Option<AbsoluteLength> {
        match self.resolve_token(token) {
            Value::Length(Length::Em(em)) if em.is_finite() => {
                scale_absolute_length(self.length(font_size)?, em)
            }
            other => length_from_value(other),
        }
    }

    /// A unitless numeric token (such as opacity, line-height multiplier, or z-index).
    #[must_use]
    pub fn number(self, token: Token) -> Option<f32> {
        match self.resolve_token(token) {
            Value::Number(value) => Some(value),
            _ => None,
        }
    }

    /// A font weight token, defaulting to [`FontWeight::NORMAL`] for non-weight
    /// tokens.
    #[must_use]
    pub fn font_weight(self, token: Token) -> FontWeight {
        match self.resolve_token(token) {
            Value::Number(weight) if weight.is_finite() && weight > 0.0 => FontWeight(weight),
            _ => FontWeight::NORMAL,
        }
    }

    /// The primary gpui font family name for a font-family token, translating CSS
    /// generic UI keywords to gpui's `.SystemUIFont` or the first concrete fallback.
    #[must_use]
    pub fn font_family(self, token: Token) -> Option<SharedString> {
        match self.resolve_token(token) {
            Value::FontFamily(families) => resolve_font_family(families),
            _ => None,
        }
    }

    /// Box-shadow layers for a shadow token, or an empty vector when the active
    /// design disables the shadow (`none`) or the token is not a shadow list.
    #[must_use]
    pub fn shadows(self, token: Token) -> Vec<BoxShadow> {
        shadows_from_value(self.resolve_token(token))
    }

    /// Box-shadow layers for a theme-only shadow or elevation token (such as
    /// [`ThemeToken::CardShadow`]).
    #[must_use]
    pub fn theme_shadows(self, token: ThemeToken) -> Vec<BoxShadow> {
        token
            .resolve(self.design, self.palette, self.scheme, self.contrast)
            .map_or_else(Vec::new, shadows_from_value)
    }

    /// A border line style for a theme-only token (such as
    /// [`ThemeToken::CardBorderStyle`]).
    #[must_use]
    pub fn theme_border_style(self, token: ThemeToken) -> Option<BorderStyle> {
        match token.resolve(self.design, self.palette, self.scheme, self.contrast)? {
            Value::BorderStyle(style) => Some(style),
            _ => None,
        }
    }

    /// A two-stop linear gradient background for a theme-only image token (such as
    /// [`ThemeToken::ThemeFeatureImage`]), or `None` when the theme sets `none`.
    #[must_use]
    pub fn gradient(self, token: ThemeToken) -> Option<Background> {
        match token.resolve(self.design, self.palette, self.scheme, self.contrast)? {
            Value::Gradient(gradient) => {
                let angle = if gradient.angle_deg.is_finite() {
                    gradient.angle_deg.rem_euclid(360.0)
                } else {
                    0.0
                };
                Some(linear_gradient(
                    angle,
                    linear_color_stop(hsla(gradient.start), 0.0),
                    linear_color_stop(hsla(gradient.end), 1.0),
                ))
            }
            _ => None,
        }
    }

    /// A duration token resolved through the theme cascade.
    #[must_use]
    pub fn duration(self, token: Token) -> Option<Duration> {
        match self.resolve_token(token) {
            // Whole microseconds: upstream durations are whole milliseconds, and a
            // float division would turn 120ms into 119.999997ms.
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "finite, non-negative and far below u64::MAX microseconds"
            )]
            Value::Millis(ms) if ms.is_finite() && ms >= 0.0 => Some(Duration::from_micros(
                (f64::from(ms) * 1000.0).round() as u64,
            )),
            _ => None,
        }
    }
}

fn update_global_theme(cx: &mut App, update: impl FnOnce(&mut Theme)) {
    let current = cx.try_global::<Theme>().copied();
    let mut next = current.unwrap_or_default();
    update(&mut next);
    if current != Some(next) {
        cx.set_global(next);
    }
}

pub(crate) fn scale_absolute_length(length: AbsoluteLength, scale: f32) -> Option<AbsoluteLength> {
    if !scale.is_finite() {
        return None;
    }
    Some(match length {
        AbsoluteLength::Pixels(value) => (value * scale).into(),
        AbsoluteLength::Rems(value) => rems(value.0 * scale).into(),
    })
}

fn length_from_value(value: Value) -> Option<AbsoluteLength> {
    match value {
        Value::Length(Length::Rem(value)) => Some(rems(value).into()),
        Value::Length(Length::Px(value)) => Some(px(value).into()),
        // Upstream writes a zero length as a bare `0`.
        Value::Number(0.0) => Some(px(0.0).into()),
        _ => None,
    }
}

fn length_to_pixels(length: Length) -> Pixels {
    const REM_PX: f32 = 16.0;
    const CH_PX: f32 = 8.0;
    match length {
        Length::Px(value) => px(value),
        Length::Rem(value) | Length::Em(value) => px(value * REM_PX),
        Length::Ch(value) => px(value * CH_PX),
        _ => px(0.0),
    }
}

fn shadows_from_value(value: Value) -> Vec<BoxShadow> {
    match value {
        Value::Shadows(layers) => layers
            .iter()
            .map(|layer| {
                BoxShadow::new(
                    length_to_pixels(layer.x),
                    length_to_pixels(layer.y),
                    hsla(layer.color),
                )
                .blur_radius(length_to_pixels(layer.blur))
                .spread_radius(length_to_pixels(layer.spread))
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn resolve_font_family(families: &[&'static str]) -> Option<SharedString> {
    for &family in families {
        match family {
            "system-ui" => return Some(SharedString::new_static(".SystemUIFont")),
            "-apple-system" | "ui-sans-serif" | "ui-serif" | "ui-monospace" | "ui-rounded" => {}
            other => return Some(SharedString::new_static(other)),
        }
    }
    families.first().map(|&first| match first {
        "system-ui" | "-apple-system" | "ui-sans-serif" => {
            SharedString::new_static(".SystemUIFont")
        }
        "ui-serif" => SharedString::new_static("serif"),
        "ui-monospace" => SharedString::new_static("monospace"),
        other => SharedString::new_static(other),
    })
}

fn hsla(color: Rgba) -> Hsla {
    gpui::Rgba {
        r: f32::from(color.r) / 255.0,
        g: f32::from(color.g) / 255.0,
        b: f32::from(color.b) / 255.0,
        a: color.a,
    }
    .into()
}

/// Access to the installed [`Theme`] from any gpui context.
pub trait ActiveTheme {
    /// The installed theme, or the light scheme when none is installed.
    fn fc_theme(&self) -> Theme;
}

impl ActiveTheme for App {
    fn fc_theme(&self) -> Theme {
        self.try_global::<Theme>().copied().unwrap_or_default()
    }
}
