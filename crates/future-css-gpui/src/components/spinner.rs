//! Indeterminate activity indicators and shimmering status text from `spinner.css`.

use crate::{
    AccessibleName, ActiveTheme, Theme, Token,
    core::{
        a11y::{AUTO_ID_SHIMMER_TEXT, NodeExtras, auto_element_id, with_node_extras},
        spinner::{SpinnerDrawing, spinner_canvas},
        styling::{
            SPINNER_ARC_DURATION_SCALE, SPINNER_BARS_DURATION_SCALE, SPINNER_DOTS_DURATION_SCALE,
            SPINNER_DOTS_WIDTH_SCALE, SPINNER_ORBIT_DURATION_SCALE, SPINNER_PULSE_DURATION_SCALE,
            SPINNER_REDUCED_MOTION_SLOWDOWN, SPINNER_RING_DURATION_SCALE,
            SPINNER_SPARKLE_DURATION_SCALE, scaled_duration, scaled_length, zero_length,
        },
        surface::{SurfaceContext, active_surface},
    },
};
use gpui::{
    AbsoluteLength, App, ElementId, Hsla, IntoElement, Refineable, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*,
};
use std::{panic::Location, time::Duration};

/// Drawing style chosen by what work is happening, matching `.fc-spinner--*` in `spinner.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum SpinnerKind {
    /// Generic loading: a ring with one solid quarter.
    #[default]
    Ring,
    /// A softer tapering arc.
    Arc,
    /// Three bouncing dots (typing indicator).
    Dots,
    /// A live dot with an expanding ripple.
    Pulse,
    /// Four vertical streaming bars.
    Bars,
    /// Two orbiting satellites on a faint track.
    Orbit,
    /// A four-point breathing star filled with accent/info colours.
    Sparkle,
}

impl SpinnerKind {
    /// Every spinner drawing variant.
    pub const ALL: &'static [Self] = &[
        Self::Ring,
        Self::Arc,
        Self::Dots,
        Self::Pulse,
        Self::Bars,
        Self::Orbit,
        Self::Sparkle,
    ];

    const fn drawing(self) -> SpinnerDrawing {
        match self {
            Self::Ring => SpinnerDrawing::Ring,
            Self::Arc => SpinnerDrawing::Arc,
            Self::Dots => SpinnerDrawing::Dots,
            Self::Pulse => SpinnerDrawing::Pulse,
            Self::Bars => SpinnerDrawing::Bars,
            Self::Orbit => SpinnerDrawing::Orbit,
            Self::Sparkle => SpinnerDrawing::Sparkle,
        }
    }

    /// Resolves the cycle duration in `theme`, slowing to 3× when
    /// `reduced_motion` is `true` (`--fc-spinner-slow: 3` in `spinner.css`).
    #[must_use]
    pub fn cycle_duration(self, theme: Theme, reduced_motion: bool) -> Duration {
        let base_scale = match self {
            Self::Ring => SPINNER_RING_DURATION_SCALE,
            Self::Arc => SPINNER_ARC_DURATION_SCALE,
            Self::Dots => SPINNER_DOTS_DURATION_SCALE,
            Self::Pulse => SPINNER_PULSE_DURATION_SCALE,
            Self::Bars => SPINNER_BARS_DURATION_SCALE,
            Self::Orbit => SPINNER_ORBIT_DURATION_SCALE,
            Self::Sparkle => SPINNER_SPARKLE_DURATION_SCALE,
        };
        let scale = if reduced_motion {
            base_scale * SPINNER_REDUCED_MOTION_SLOWDOWN
        } else {
            base_scale
        };
        scaled_duration(theme, Token::DurationNormal, scale)
    }
}

/// Spinner sizes matching `.fc-spinner--xs` through `.fc-spinner--xl` in `spinner.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum SpinnerSize {
    /// Extra small (`0.75rem`, `--fc-space-3`).
    Xs,
    /// Small (`1rem`, `--fc-space-4`).
    Sm,
    /// Default (`1.25rem`, `--fc-space-5`).
    #[default]
    Md,
    /// Large (`2rem`, `--fc-space-8`).
    Lg,
    /// Extra large (`3rem`, `--fc-space-12`).
    Xl,
}

impl SpinnerSize {
    /// Every spinner size step.
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl];

    /// The spacing [`Token`] matching this spinner's block size.
    #[must_use]
    pub const fn token(self) -> Token {
        match self {
            Self::Xs => Token::Space3,
            Self::Sm => Token::Space4,
            Self::Md => Token::Space5,
            Self::Lg => Token::Space8,
            Self::Xl => Token::Space12,
        }
    }

    /// Resolves the spinner's block dimension in `theme`.
    #[must_use]
    pub fn length(self, theme: Theme) -> Option<AbsoluteLength> {
        theme.length(self.token())
    }
}

/// Spinner foreground colour matching `.fc-spinner--muted` and `.fc-spinner--current`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum SpinnerTone {
    /// The accent colour (`--fc-color-accent-text`).
    #[default]
    Accent,
    /// Muted foreground (`--fc-color-text-muted`).
    Muted,
    /// Inherits the surrounding text colour (`currentColor`).
    Current,
}

impl SpinnerTone {
    /// Every spinner tone variant.
    pub const ALL: &'static [Self] = &[Self::Accent, Self::Muted, Self::Current];

    /// Resolves the stroke/fill colour in `theme`, or `None` for [`Self::Current`].
    #[must_use]
    pub fn color(self, theme: Theme) -> Option<Hsla> {
        self.color_in_surface(SurfaceContext::default_for(theme))
    }

    pub(crate) const fn color_in_surface(self, surface: SurfaceContext) -> Option<Hsla> {
        match self {
            Self::Accent => Some(surface.accent),
            Self::Muted => Some(surface.muted),
            Self::Current => None,
        }
    }
}

/// An animated indeterminate progress indicator from `spinner.css`.
///
/// [`Spinner::new`] requires an [`AccessibleName`] by type and exposes
/// [`Role::ProgressIndicator`] with that name (plus AccessKit `busy` and polite
/// `live` hints). Use [`Spinner::decorative`] only when visible status text or
/// an enclosing busy control already announces the state.
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    label: Option<AccessibleName>,
    kind: SpinnerKind,
    size: SpinnerSize,
    tone: SpinnerTone,
    refinement: StyleRefinement,
}

impl Spinner {
    /// Creates an accessible spinner that exposes [`Role::ProgressIndicator`]
    /// with `label`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: AccessibleName) -> Self {
        Self {
            id: id.into(),
            label: Some(label),
            kind: SpinnerKind::Ring,
            size: SpinnerSize::Md,
            tone: SpinnerTone::Accent,
            refinement: StyleRefinement::default(),
        }
    }

    /// Creates a decorative spinner omitted from the accessibility tree, for
    /// use beside visible status text or inside a busy button.
    #[must_use]
    pub fn decorative(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            kind: SpinnerKind::Ring,
            size: SpinnerSize::Md,
            tone: SpinnerTone::Accent,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the spinner drawing style.
    #[must_use]
    pub fn kind(mut self, kind: SpinnerKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the spinner size.
    #[must_use]
    pub fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the spinner foreground tone.
    #[must_use]
    pub fn tone(mut self, tone: SpinnerTone) -> Self {
        self.tone = tone;
        self
    }
}

impl Styled for Spinner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let height = self
            .size
            .length(theme)
            .unwrap_or_else(|| zero_length(theme));
        let width = if self.kind == SpinnerKind::Dots {
            scaled_length(theme, self.size.token(), SPINNER_DOTS_WIDTH_SCALE).unwrap_or(height)
        } else {
            height
        };
        let min_stroke = theme
            .length(Token::BorderWidthThick)
            .unwrap_or_else(|| zero_length(theme));
        let color = self.tone.color_in_surface(active_surface(cx, theme));
        let sparkle_start = theme.color(Token::ColorAccentBg);
        let sparkle_end = theme.color(Token::ColorInfoBg);
        let reduced_motion = cx.reduce_motion();
        let duration = self.kind.cycle_duration(theme, reduced_motion);
        let anim_id: ElementId = (self.id.clone(), "drawing").into();

        let mut el = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w(width)
            .h(height)
            .child(spinner_canvas(
                anim_id,
                self.kind.drawing(),
                width,
                height,
                min_stroke,
                color,
                sparkle_start,
                sparkle_end,
                duration,
                direction,
                reduced_motion,
            ));
        el.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        if let Some(label) = self.label {
            with_node_extras(
                el.id(self.id)
                    .debug_selector(move || id_for_debug.to_string())
                    .role(Role::ProgressIndicator)
                    .aria_label(label.to_string()),
                NodeExtras {
                    busy: true,
                    live: Some(accesskit::Live::Polite),
                    ..NodeExtras::default()
                },
            )
            .into_any_element()
        } else {
            el.id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .into_any_element()
        }
    }
}

/// Status text styled for in-progress messages (`.fc-shimmer-text` in `spinner.css`).
///
/// Uses `--fc-color-text-muted` (matching reduced-motion fallback in upstream CSS)
/// so the copy stays WCAG-AA readable on every surface.
#[derive(IntoElement)]
pub struct ShimmerText {
    id: Option<ElementId>,
    caller: &'static Location<'static>,
    text: SharedString,
    refinement: StyleRefinement,
}

impl ShimmerText {
    /// Creates a status text run.
    ///
    /// Automatically receives a stable [`Role::Label`] node for assistive
    /// technology even when [`ShimmerText::id`] is omitted.
    #[track_caller]
    #[must_use]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            caller: Location::caller(),
            text: text.into(),
            refinement: StyleRefinement::default(),
        }
    }

    /// Overrides the auto-generated element id and attaches a debug selector
    /// for tests.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Styled for ShimmerText {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for ShimmerText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let fg = active_surface(cx, theme).muted;
        let mut el = div().text_color(fg);
        el.style().refine(&self.refinement);

        let label = self.text.clone();
        el = el.child(self.text);
        let stateful = if let Some(id) = self.id {
            #[cfg(feature = "testing")]
            crate::core::surface::record_resolved_text_color(cx, &id, fg);
            let id_for_debug = id.clone();
            el.id(id).debug_selector(move || id_for_debug.to_string())
        } else {
            let id = auto_element_id(AUTO_ID_SHIMMER_TEXT, self.caller, window, cx);
            el.id(id)
        };
        stateful
            .role(Role::Label)
            .aria_label(label)
            .into_any_element()
    }
}
