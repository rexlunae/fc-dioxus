//! Token values as gpui types.

use fc_tokens::{Length, Rgba, Scheme, Token, Value};
use gpui::{AbsoluteLength, App, Global, Hsla, WindowAppearance, px, rems};
use std::time::Duration;

/// The active future-css theme: which scheme's token values components use.
///
/// Install it once with [`Theme::install`]. Components read it through
/// [`ActiveTheme::fc_theme`], which falls back to the light scheme when none is
/// installed rather than failing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Theme {
    scheme: Scheme,
}

impl Global for Theme {}

impl Theme {
    /// A theme for one scheme.
    #[must_use]
    pub const fn new(scheme: Scheme) -> Self {
        Self { scheme }
    }

    /// The scheme that matches a window's system appearance.
    #[must_use]
    pub fn for_appearance(appearance: WindowAppearance) -> Self {
        Self::new(match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Scheme::Dark,
            _ => Scheme::Light,
        })
    }

    /// Makes this the theme every component in the app reads.
    pub fn install(cx: &mut App, scheme: Scheme) {
        cx.set_global(Self::new(scheme));
    }

    /// The scheme this theme draws.
    #[must_use]
    pub const fn scheme(self) -> Scheme {
        self.scheme
    }

    /// A colour token. A token that is not a colour gives transparent, so a wrong
    /// token is invisible rather than a crash; the parity tests catch it.
    #[must_use]
    pub fn color(self, token: Token) -> Hsla {
        match token.resolve(self.scheme) {
            Value::Color(color) => hsla(color),
            _ => gpui::transparent_black(),
        }
    }

    /// A length token in units gpui lays out without a font: rem and px. Lengths
    /// relative to the element's font (em, ch) and other kinds of token give `None`.
    #[must_use]
    pub fn length(self, token: Token) -> Option<AbsoluteLength> {
        match token.resolve(self.scheme) {
            Value::Length(Length::Rem(value)) => Some(rems(value).into()),
            Value::Length(Length::Px(value)) => Some(px(value).into()),
            // Upstream writes a zero length as a bare `0`.
            Value::Number(0.0) => Some(px(0.0).into()),
            _ => None,
        }
    }

    /// A duration token.
    #[must_use]
    pub fn duration(self, token: Token) -> Option<Duration> {
        match token.resolve(self.scheme) {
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
