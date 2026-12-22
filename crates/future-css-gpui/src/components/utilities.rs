//! Utility primitives and helpers from `utilities.css` and `layout.css`.

use crate::{
    ActiveTheme, Clipped, Theme, Token,
    components::typography::{TextAlign, TextRole, TextTone},
    core::{
        a11y::{AUTO_ID_TRUNCATE, AUTO_ID_VISUALLY_HIDDEN, auto_element_id},
        styling::{SurfaceKind, pad_block, pad_inline, surface_bg, visually_hidden, zero_length},
        surface::active_surface,
    },
};
use gpui::{
    App, BoxShadow, ElementId, Hsla, IntoElement, ParentElement, Refineable, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Window, div, prelude::*,
};
use std::panic::Location;

/// Semantic surface treatments from `utilities.css` and `tokens.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Surface {
    /// Page canvas background (`--fc-color-bg-canvas`).
    Canvas,
    /// Default elevated container surface (`--fc-color-bg-surface`).
    #[default]
    Surface,
    /// Subtle surface (`--fc-color-bg-subtle`).
    Subtle,
    /// Raised floating surface (`--fc-color-bg-raised` with `--fc-shadow-raised`).
    Raised,
    /// Recessed inset surface (`--fc-color-bg-sunken`).
    Inset,
}

impl Surface {
    /// Every surface variant, in documentation order.
    pub const ALL: &'static [Self] = &[
        Self::Canvas,
        Self::Surface,
        Self::Subtle,
        Self::Raised,
        Self::Inset,
    ];

    pub(crate) const fn kind(self) -> SurfaceKind {
        match self {
            Self::Canvas => SurfaceKind::Canvas,
            Self::Surface => SurfaceKind::Surface,
            Self::Subtle => SurfaceKind::Subtle,
            Self::Raised => SurfaceKind::Raised,
            Self::Inset => SurfaceKind::Sunken,
        }
    }

    /// Background colour resolved from `theme`.
    #[must_use]
    pub fn bg(self, theme: Theme) -> Hsla {
        surface_bg(theme, self.kind())
    }

    /// Elevation shadows resolved from `theme` (`Token::ShadowRaised` for [`Self::Raised`]).
    #[must_use]
    pub fn shadows(self, theme: Theme) -> Vec<BoxShadow> {
        match self {
            Self::Raised => theme.shadows(Token::ShadowRaised),
            _ => Vec::new(),
        }
    }

    /// Applies the surface background (and elevation shadow for [`Self::Raised`]) to `el`.
    #[must_use]
    pub fn apply<E: Styled>(self, mut el: E, theme: Theme) -> E {
        el = el.bg(self.bg(theme));
        let shadows = self.shadows(theme);
        if !shadows.is_empty() {
            el = el.shadow(shadows);
        }
        el
    }
}

/// Content hidden visually while remaining in the tree for assistive technology,
/// matching `.fc-u-visually-hidden` from `utilities.css`.
///
/// Automatically receives a stable element id even when [`VisuallyHidden::id`]
/// is omitted, exposing a [`Role::Label`] node whenever constructed with text.
#[derive(IntoElement)]
pub struct VisuallyHidden {
    id: Option<ElementId>,
    caller: &'static Location<'static>,
    text: Option<SharedString>,
    refinement: StyleRefinement,
    children: Vec<gpui::AnyElement>,
}

impl VisuallyHidden {
    /// Visually hidden text.
    #[track_caller]
    #[must_use]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            caller: Location::caller(),
            text: Some(text.into()),
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// An empty visually hidden container for arbitrary child elements.
    #[track_caller]
    #[must_use]
    pub fn container() -> Self {
        Self {
            id: None,
            caller: Location::caller(),
            text: None,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the auto-generated element id for this visually hidden node.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Default for VisuallyHidden {
    fn default() -> Self {
        Self::container()
    }
}

impl ParentElement for VisuallyHidden {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for VisuallyHidden {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for VisuallyHidden {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let mut el = visually_hidden(div(), theme);
        el.style().refine(&self.refinement);
        let label = self.text.clone();
        if let Some(text) = self.text {
            el = el.child(text);
        }
        el = el.children(self.children);
        let id = self
            .id
            .unwrap_or_else(|| auto_element_id(AUTO_ID_VISUALLY_HIDDEN, self.caller, window, cx));
        let mut stateful = el.id(id);
        if let Some(label) = label {
            stateful = stateful.role(Role::Label).aria_label(label);
        }
        stateful
    }
}

/// Text truncated with an ellipsis when space runs out (`.fc-truncate` / `.fc-clamp-*`).
///
/// Automatically receives a stable [`Role::Label`] node carrying the full
/// untruncated string via `aria_label` even when [`Truncate::id`] is omitted,
/// so assistive technology always receives the complete value.
#[derive(IntoElement)]
pub struct Truncate {
    id: Option<ElementId>,
    caller: &'static Location<'static>,
    text: Clipped,
    lines: usize,
    role: Option<TextRole>,
    tone: Option<TextTone>,
    refinement: StyleRefinement,
}

impl Truncate {
    /// Single-line truncated text.
    #[track_caller]
    #[must_use]
    pub fn new(text: impl Into<SharedString>) -> Self {
        let full: SharedString = text.into();
        Self {
            id: None,
            caller: Location::caller(),
            text: Clipped::lines(full.to_string(), 1),
            lines: 1,
            role: None,
            tone: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Truncated text backed by a [`Clipped`] declaration holding the full value.
    #[track_caller]
    #[must_use]
    pub fn clipped(text: Clipped) -> Self {
        let lines = match text.mode() {
            crate::ClipMode::Lines(count) => usize::from(count.max(1)),
            _ => 1,
        };
        Self {
            id: None,
            caller: Location::caller(),
            text,
            lines,
            role: None,
            tone: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Overrides the auto-generated element id for this truncated text node.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets how many lines to show before truncating (`1` uses single-line ellipsis).
    #[must_use]
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines.max(1);
        self
    }

    /// Applies a [`TextRole`] to the truncated text.
    #[must_use]
    pub fn role(mut self, role: TextRole) -> Self {
        self.role = Some(role);
        self
    }

    /// Applies a [`TextTone`] to the truncated text.
    #[must_use]
    pub fn tone(mut self, tone: TextTone) -> Self {
        self.tone = Some(tone);
        self
    }
}

impl Styled for Truncate {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Truncate {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let surface = active_surface(cx, theme);
        let mut el = div().min_w(zero_length(theme));
        el = if self.lines <= 1 {
            el.truncate()
        } else {
            el.line_clamp(self.lines)
        };
        if let Some(role) = self.role {
            el = role.apply(el, theme);
        }
        if let Some(tone) = self.tone {
            el = tone.apply_in_surface(el, surface);
        }
        el.style().refine(&self.refinement);
        let full = self.text.full_text().to_owned();
        let shown = self.text.shown();
        el = el.child(shown);
        let id = if let Some(id) = self.id {
            #[cfg(feature = "testing")]
            if let Some(color) = self.tone.and_then(|t| t.color_in_surface(surface)) {
                crate::core::surface::record_resolved_text_color(cx, &id, color);
            }
            id
        } else {
            auto_element_id(AUTO_ID_TRUNCATE, self.caller, window, cx)
        };
        el.id(id).role(Role::Label).aria_label(full)
    }
}

/// Typed utility modifiers from `utilities.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Utility {
    /// Body text colour (`--fc-color-text-default`).
    TextDefault,
    /// Muted text colour (`--fc-color-text-muted`).
    TextMuted,
    /// Subtle text colour (`--fc-color-text-subtle`).
    TextSubtle,
    /// Accent text colour (`--fc-color-accent-text`).
    TextAccent,
    /// Danger text colour (`--fc-color-danger-text`).
    TextDanger,
    /// Align text to inline-start.
    TextStart,
    /// Centre text.
    TextCenter,
    /// Align text to inline-end.
    TextEnd,
    /// Monospace font family (`--fc-font-family-mono`).
    Mono,
    /// Hide from layout and rendering (`display: none`).
    Hidden,
    /// Raised box shadow (`--fc-shadow-raised`).
    ShadowRaised,
    /// Canvas background (`--fc-color-bg-canvas`).
    BgCanvas,
    /// Surface background (`--fc-color-bg-surface`).
    BgSurface,
    /// Subtle background (`--fc-color-bg-subtle`).
    BgSubtle,
    /// Raised surface background and shadow.
    BgRaised,
    /// Recessed inset background (`--fc-color-bg-sunken`).
    BgInset,
    /// Zero margin (`--fc-space-0`).
    M0,
    /// Top margin (`--fc-space-4`).
    Mt4,
    /// Bottom margin (`--fc-space-4`).
    Mb4,
    /// Zero padding (`--fc-space-0`).
    P0,
    /// Padding of `--fc-space-2`.
    P2,
    /// Padding of `--fc-space-4`.
    P4,
    /// Padding of `--fc-space-6`.
    P6,
    /// Horizontal padding of `--fc-space-4`.
    Px4,
    /// Vertical padding of `--fc-space-2`.
    Py2,
}

/// Applies a single [`Utility`] to any styled gpui element using `theme` tokens.
#[must_use]
pub fn apply_utility<E: Styled>(mut el: E, utility: Utility, theme: Theme) -> E {
    let direction = theme.direction();
    match utility {
        Utility::TextDefault => TextTone::Default.apply(el, theme),
        Utility::TextMuted => TextTone::Muted.apply(el, theme),
        Utility::TextSubtle => TextTone::Subtle.apply(el, theme),
        Utility::TextAccent => TextTone::Accent.apply(el, theme),
        Utility::TextDanger => TextTone::Danger.apply(el, theme),
        Utility::TextStart => TextAlign::Start.apply(el, direction),
        Utility::TextCenter => TextAlign::Center.apply(el, direction),
        Utility::TextEnd => TextAlign::End.apply(el, direction),
        Utility::Mono => {
            if let Some(family) = theme.font_family(Token::FontFamilyMono) {
                el = el.font_family(family);
            }
            el
        }
        Utility::Hidden => el.hidden(),
        Utility::ShadowRaised => {
            let shadows = theme.shadows(Token::ShadowRaised);
            if !shadows.is_empty() {
                el = el.shadow(shadows);
            }
            el
        }
        Utility::BgCanvas => Surface::Canvas.apply(el, theme),
        Utility::BgSurface => Surface::Surface.apply(el, theme),
        Utility::BgSubtle => Surface::Subtle.apply(el, theme),
        Utility::BgRaised => Surface::Raised.apply(el, theme),
        Utility::BgInset => Surface::Inset.apply(el, theme),
        Utility::M0 => el.m(zero_length(theme)),
        Utility::Mt4 => {
            if let Some(len) = theme.length(Token::Space4) {
                el = el.mt(len);
            }
            el
        }
        Utility::Mb4 => {
            if let Some(len) = theme.length(Token::Space4) {
                el = el.mb(len);
            }
            el
        }
        Utility::P0 => el.p(zero_length(theme)),
        Utility::P2 => {
            if let Some(len) = theme.length(Token::Space2) {
                el = el.p(len);
            }
            el
        }
        Utility::P4 => {
            if let Some(len) = theme.length(Token::Space4) {
                el = el.p(len);
            }
            el
        }
        Utility::P6 => {
            if let Some(len) = theme.length(Token::Space6) {
                el = el.p(len);
            }
            el
        }
        Utility::Px4 => {
            if let Some(len) = theme.length(Token::Space4) {
                el = pad_inline(el, len);
            }
            el
        }
        Utility::Py2 => {
            if let Some(len) = theme.length(Token::Space2) {
                el = pad_block(el, len);
            }
            el
        }
    }
}

/// Applies a slice of [`Utility`] modifiers in order.
#[must_use]
pub fn apply_utilities<E: Styled>(mut el: E, utilities: &[Utility], theme: Theme) -> E {
    for &utility in utilities {
        el = apply_utility(el, utility, theme);
    }
    el
}
