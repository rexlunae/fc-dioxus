//! Static status labels and keyboard keys from `badge.css`.

use crate::{
    ActiveTheme, Theme, Token,
    core::styling::{
        KBD_FONT_SIZE_EM, KBD_LINE_HEIGHT, KBD_MIN_WIDTH_EM, KBD_PAD_INLINE_EM, line_height,
        pad_block, pad_inline, relative_line_height, row_direction, scaled_length,
        transparent_color, zero_length,
    },
};
use gpui::{
    App, ElementId, Hsla, IntoElement, Refineable, RenderOnce, Role, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*,
};

/// Semantic badge tones from `badge.css`, including upstream's checked solid accent pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum BadgeTone {
    /// Neutral label (`--fc-color-bg-muted` / `--fc-color-text-muted`).
    #[default]
    Neutral,
    /// Accent tint (`--fc-color-accent-bg-subtle` / `--fc-color-accent-text`).
    Accent,
    /// Informational tint (`--fc-color-info-bg-subtle` / `--fc-color-info-text`).
    Info,
    /// Success tint (`--fc-color-success-bg-subtle` / `--fc-color-success-text`).
    Success,
    /// Warning tint (`--fc-color-warning-bg-subtle` / `--fc-color-warning-text`).
    Warning,
    /// Danger/error tint (`--fc-color-danger-bg-subtle` / `--fc-color-danger-text`).
    Danger,
    /// Solid accent (`--fc-color-accent-bg` / `--fc-color-text-on-accent`).
    Solid,
}

impl BadgeTone {
    /// Every badge tone variant.
    pub const ALL: &'static [Self] = &[
        Self::Neutral,
        Self::Accent,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Solid,
    ];

    /// Resolves `(background, foreground)` tokens in `theme`.
    ///
    /// When `subtle` is `true`, semantic tones use their `-bg-subtle` / `-text`
    /// pair (matching upstream's default `.fc-badge--*` classes), except
    /// [`BadgeTone::Solid`] which always uses the checked solid accent pair.
    /// When `subtle` is `false`, each tone uses its solid background paired with
    /// its checked `on-*` foreground token.
    #[must_use]
    pub fn colors(self, theme: Theme, subtle: bool) -> (Hsla, Hsla) {
        let (bg, fg) = if subtle && self != Self::Solid {
            match self {
                Self::Neutral => (Token::ColorBgMuted, Token::ColorTextMuted),
                Self::Accent => (Token::ColorAccentBgSubtle, Token::ColorAccentText),
                Self::Info => (Token::ColorInfoBgSubtle, Token::ColorInfoText),
                Self::Success => (Token::ColorSuccessBgSubtle, Token::ColorSuccessText),
                Self::Warning => (Token::ColorWarningBgSubtle, Token::ColorWarningText),
                Self::Danger => (Token::ColorDangerBgSubtle, Token::ColorDangerText),
                Self::Solid => (Token::ColorAccentBg, Token::ColorTextOnAccent),
            }
        } else {
            match self {
                Self::Neutral => (Token::ColorBgInverse, Token::ColorTextInverse),
                Self::Accent | Self::Solid => (Token::ColorAccentBg, Token::ColorTextOnAccent),
                Self::Info => (Token::ColorInfoBg, Token::ColorTextOnInfo),
                Self::Success => (Token::ColorSuccessBg, Token::ColorTextOnSuccess),
                Self::Warning => (Token::ColorWarningBg, Token::ColorTextOnWarning),
                Self::Danger => (Token::ColorDangerBg, Token::ColorTextOnDanger),
            }
        };
        (theme.color(bg), theme.color(fg))
    }

    /// Resolves the readable text/border colour for an outlined badge in `theme`.
    #[must_use]
    pub fn outline_color(self, theme: Theme) -> Hsla {
        let effective = if self == Self::Solid {
            Self::Accent
        } else {
            self
        };
        effective.colors(theme, true).1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum BadgeShape {
    #[default]
    Pill,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum BadgeFormat {
    #[default]
    Text,
    Count,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum BadgeOverflow {
    #[default]
    Full,
    Clipped,
}

/// A static status, count, or category label matching `.fc-badge` in `badge.css`.
///
/// Not interactive and not focusable. Exposes [`Role::Label`] with its visible
/// text so assistive technology always receives the label regardless of tone or
/// truncation.
#[derive(IntoElement)]
pub struct Badge {
    id: ElementId,
    label: SharedString,
    tone: BadgeTone,
    subtle: bool,
    outline: bool,
    dot: bool,
    shape: BadgeShape,
    format: BadgeFormat,
    overflow: BadgeOverflow,
    refinement: StyleRefinement,
}

impl Badge {
    /// Creates a subtle neutral pill badge displaying `label`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tone: BadgeTone::Neutral,
            subtle: true,
            outline: false,
            dot: false,
            shape: BadgeShape::Pill,
            format: BadgeFormat::Text,
            overflow: BadgeOverflow::Full,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the semantic tone.
    #[must_use]
    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    /// Prepends a decorative status dot (`.fc-badge__dot`) at inline-start.
    #[must_use]
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    /// Toggles between subtle tinted fills (`true`, upstream default) and solid
    /// semantic fills (`false`).
    #[must_use]
    pub fn subtle(mut self, subtle: bool) -> Self {
        self.subtle = subtle;
        self
    }

    /// Toggles solid semantic fill (`true`, equivalent to `.subtle(false)`) vs
    /// subtle tinted fill (`false`, equivalent to `.subtle(true)`), without
    /// altering the selected [`BadgeTone`].
    #[must_use]
    pub fn solid(mut self, solid: bool) -> Self {
        self.subtle = !solid;
        self
    }

    /// Renders an outlined badge with transparent background and foreground border
    /// (`.fc-badge--outline`).
    #[must_use]
    pub fn outline(mut self, outline: bool) -> Self {
        self.outline = outline;
        self
    }

    /// Uses small corner rounding (`.fc-badge--square`) instead of a full pill.
    #[must_use]
    pub fn square(mut self, square: bool) -> Self {
        self.shape = if square {
            BadgeShape::Square
        } else {
            BadgeShape::Pill
        };
        self
    }

    /// Compact centred counter treatment (`.fc-badge--count`).
    #[must_use]
    pub fn count(mut self, count: bool) -> Self {
        self.format = if count {
            BadgeFormat::Count
        } else {
            BadgeFormat::Text
        };
        self
    }

    /// Truncates long label text with an ellipsis while keeping the full string
    /// on the accessibility node (`.fc-badge__label`).
    #[must_use]
    pub fn clipped(mut self, clipped: bool) -> Self {
        self.overflow = if clipped {
            BadgeOverflow::Clipped
        } else {
            BadgeOverflow::Full
        };
        self
    }

    /// Resolves `(background, foreground, border)` colours for this badge in `theme`.
    #[must_use]
    pub fn resolved_colors(&self, theme: Theme) -> (Hsla, Hsla, Hsla) {
        if self.outline {
            // Outline badges always draw with a readable foreground token against transparent.
            let outline_ink = self.tone.outline_color(theme);
            (transparent_color(), outline_ink, outline_ink)
        } else {
            let (fill_surface, fill_ink) = self.tone.colors(theme, self.subtle);
            (fill_surface, fill_ink, transparent_color())
        }
    }
}

impl Styled for Badge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let (bg, ink, border_color) = self.resolved_colors(theme);

        let is_count = self.format == BadgeFormat::Count;
        let mut el = row_direction(div().flex().items_center().max_w_full(), direction)
            .bg(bg)
            .text_color(ink)
            .border_color(border_color)
            .font_weight(theme.font_weight(Token::FontWeightMedium))
            .whitespace_nowrap();

        if let Some(gap) = theme.length(Token::Space1) {
            el = el.gap(gap);
        }
        if let Some(pad_y) = theme.length(Token::Space05) {
            el = pad_block(el, pad_y);
        }
        let pad_x_token = if is_count {
            Token::Space15
        } else {
            Token::Space2
        };
        if let Some(pad_x) = theme.length(pad_x_token) {
            el = pad_inline(el, pad_x);
        }
        if let Some(border) = theme.length(Token::BorderWidthThin) {
            el = el.border(border);
        }
        let radius_token = match self.shape {
            BadgeShape::Square => Token::RadiusSm,
            BadgeShape::Pill => Token::RadiusFull,
        };
        if let Some(radius) = theme.length(radius_token) {
            el = el.rounded(radius);
        }
        if let Some(size) = theme.length(Token::FontSizeXs) {
            el = el.text_size(size);
        }
        if let Some(lh) = line_height(theme, Token::LineHeightSnug) {
            el = el.line_height(lh);
        }
        if is_count {
            el = el.justify_center();
            if let Some(min_w) = theme.length(Token::Space5) {
                el = el.min_w(min_w);
            }
        }

        if self.dot {
            let mut dot_el = div().flex_shrink_0().bg(ink);
            if let Some(dot_size) = theme.length(Token::Space15) {
                dot_el = dot_el.w(dot_size).h(dot_size);
            }
            if let Some(full) = theme.length(Token::RadiusFull) {
                dot_el = dot_el.rounded(full);
            }
            el = el.child(dot_el);
        }

        let a11y_label = self.label.clone();
        if self.overflow == BadgeOverflow::Clipped {
            el = el.child(div().min_w(zero_length(theme)).truncate().child(self.label));
        } else {
            el = el.child(self.label);
        }

        el.style().refine(&self.refinement);
        let id_for_debug = self.id.clone();
        el.id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::Label)
            .aria_label(a11y_label)
    }
}

/// A visible keyboard shortcut keycap matching `.fc-kbd` in `badge.css`.
#[derive(IntoElement)]
pub struct Kbd {
    id: ElementId,
    key: SharedString,
    refinement: StyleRefinement,
}

impl Kbd {
    /// Creates a keycap displaying `key` (for example `"Enter"` or `"⌘K"`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, key: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            key: key.into(),
            refinement: StyleRefinement::default(),
        }
    }
}

impl Styled for Kbd {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let mut el = div()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.color(Token::ColorBgSurface))
            .text_color(theme.color(Token::ColorTextMuted))
            .border_color(theme.color(Token::ColorBorderDefault))
            .line_height(relative_line_height(KBD_LINE_HEIGHT))
            .whitespace_nowrap();

        if let Some(mono) = theme.font_family(Token::FontFamilyMono) {
            el = el.font_family(mono);
        }
        if let Some(font_size) = scaled_length(theme, Token::FontSizeMd, KBD_FONT_SIZE_EM) {
            el = el.text_size(font_size);
        }
        if let Some(min_w) = scaled_length(theme, Token::FontSizeMd, KBD_MIN_WIDTH_EM) {
            el = el.min_w(min_w);
        }
        if let Some(pad_x) = scaled_length(theme, Token::FontSizeMd, KBD_PAD_INLINE_EM) {
            el = pad_inline(el, pad_x);
        }
        if let Some(thin) = theme.length(Token::BorderWidthThin) {
            el = el.border(thin);
        }
        if let Some(thick) = theme.length(Token::BorderWidthThick) {
            el = el.border_b(thick);
        }
        if let Some(radius) = theme.length(Token::RadiusSm) {
            el = el.rounded(radius);
        }

        el.style().refine(&self.refinement);
        let a11y_label = self.key.clone();
        let id_for_debug = self.id.clone();
        el.id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::Label)
            .aria_label(a11y_label)
            .child(self.key)
    }
}
