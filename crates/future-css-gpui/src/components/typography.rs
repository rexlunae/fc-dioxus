//! Typography roles, tones, headings, and prose containers from `type.css`, `base.css`,
//! and `utilities.css`.

use crate::{
    ActiveTheme, Direction, HeadingLevel, Theme, Token,
    components::layout::StackGap,
    core::{
        a11y::{AUTO_ID_TEXT, auto_element_id},
        styling::{
            apply_font_tokens, apply_type_token, ch_length, text_end, text_start, zero_length,
        },
        surface::{SurfaceContext, active_surface},
    },
};
use gpui::{
    App, ElementId, Hsla, IntoElement, ParentElement, Refineable, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*,
};
use std::panic::Location;

/// Named type scale roles from `type.css`, plus `Display`, `Caption`, and `Overline`.
///
/// Changing [`TextRole`] changes visual presentation only: a [`Heading`] keeps its
/// semantic outline rank even when given a smaller visual role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum TextRole {
    /// Large display headline (`--fc-font-size-5xl`, bold, tight leading).
    Display,
    /// Heading level 1 scale (`--fc-type-heading-1`).
    Heading1,
    /// Heading level 2 scale (`--fc-type-heading-2`).
    Heading2,
    /// Heading level 3 scale (`--fc-type-heading-3`).
    Heading3,
    /// Heading level 4 scale (`--fc-type-heading-4`).
    Heading4,
    /// Heading level 5 scale (`--fc-type-heading-5`).
    Heading5,
    /// Heading level 6 scale (`--fc-type-heading-6`).
    Heading6,
    /// Page or panel title (`--fc-type-title`).
    Title,
    /// Standard body copy (`--fc-type-body`).
    #[default]
    Body,
    /// Smaller body copy (`--fc-type-body-small`).
    BodySmall,
    /// Control or field label (`--fc-type-label`).
    Label,
    /// Compact supporting caption (`--fc-font-size-xs`, snug leading).
    Caption,
    /// Small uppercase section kicker (`.fc-u-overline`).
    Overline,
    /// Inline monospace code (`--fc-type-code`).
    Code,
}

impl TextRole {
    /// Every type role, for coverage checks.
    pub const ALL: &'static [Self] = &[
        Self::Display,
        Self::Heading1,
        Self::Heading2,
        Self::Heading3,
        Self::Heading4,
        Self::Heading5,
        Self::Heading6,
        Self::Title,
        Self::Body,
        Self::BodySmall,
        Self::Label,
        Self::Caption,
        Self::Overline,
        Self::Code,
    ];

    pub(crate) fn apply<E: Styled>(self, el: E, theme: Theme) -> E {
        match self {
            Self::Display => apply_font_tokens(
                el,
                theme,
                Token::FontFamilySans,
                Token::FontSize5xl,
                Token::FontWeightBold,
                Token::LineHeightTight,
            ),
            Self::Heading1 => apply_type_token(el, theme, Token::TypeHeading1),
            Self::Heading2 => apply_type_token(el, theme, Token::TypeHeading2),
            Self::Heading3 => apply_type_token(el, theme, Token::TypeHeading3),
            Self::Heading4 => apply_type_token(el, theme, Token::TypeHeading4),
            Self::Heading5 => apply_type_token(el, theme, Token::TypeHeading5),
            Self::Heading6 => apply_type_token(el, theme, Token::TypeHeading6),
            Self::Title => apply_type_token(el, theme, Token::TypeTitle),
            Self::Body => apply_type_token(el, theme, Token::TypeBody),
            Self::BodySmall => apply_type_token(el, theme, Token::TypeBodySmall),
            Self::Label => apply_type_token(el, theme, Token::TypeLabel),
            Self::Caption => apply_font_tokens(
                el,
                theme,
                Token::FontFamilySans,
                Token::FontSizeXs,
                Token::FontWeightRegular,
                Token::LineHeightSnug,
            ),
            Self::Overline => apply_font_tokens(
                el,
                theme,
                Token::FontFamilySans,
                Token::FontSize2xs,
                Token::FontWeightSemibold,
                Token::LineHeightSnug,
            ),
            Self::Code => apply_type_token(el, theme, Token::TypeCode),
        }
    }
}

/// Semantic text foreground colours sourced from `Theme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum TextTone {
    /// Primary foreground colour (`--fc-color-text-default`).
    #[default]
    Default,
    /// Secondary muted foreground (`--fc-color-text-muted`).
    Muted,
    /// De-emphasized subtle foreground (`--fc-color-text-subtle`).
    Subtle,
    /// Accent colour (`--fc-color-accent-text`).
    Accent,
    /// Success colour (`--fc-color-success-text`).
    Success,
    /// Warning colour (`--fc-color-warning-text`).
    Warning,
    /// Danger/error colour (`--fc-color-danger-text`).
    Danger,
    /// Inherit the surrounding element's text colour.
    Inherit,
}

impl TextTone {
    /// Every text tone.
    pub const ALL: &'static [Self] = &[
        Self::Default,
        Self::Muted,
        Self::Subtle,
        Self::Accent,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Inherit,
    ];

    /// The resolved foreground colour in `theme`, or `None` for [`Self::Inherit`].
    #[must_use]
    pub fn color(self, theme: Theme) -> Option<Hsla> {
        self.color_in_surface(SurfaceContext::default_for(theme))
    }

    pub(crate) const fn color_in_surface(self, surface: SurfaceContext) -> Option<Hsla> {
        Some(match self {
            Self::Default => surface.fg,
            Self::Muted => surface.muted,
            Self::Subtle => surface.subtle,
            Self::Accent => surface.accent,
            Self::Success => surface.success,
            Self::Warning => surface.warning,
            Self::Danger => surface.danger,
            Self::Inherit => return None,
        })
    }

    pub(crate) fn apply<E: Styled>(self, el: E, theme: Theme) -> E {
        self.apply_in_surface(el, SurfaceContext::default_for(theme))
    }

    pub(crate) fn apply_in_surface<E: Styled>(self, el: E, surface: SurfaceContext) -> E {
        match self.color_in_surface(surface) {
            Some(color) => el.text_color(color),
            None => el,
        }
    }
}

/// Direction-aware horizontal text alignment (`utilities.css`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum TextAlign {
    /// Align to the inline-start edge (left in LTR, right in RTL).
    #[default]
    Start,
    /// Centre text horizontally.
    Center,
    /// Align to the inline-end edge (right in LTR, left in RTL).
    End,
}

impl TextAlign {
    pub(crate) fn apply<E: Styled>(self, el: E, direction: Direction) -> E {
        match self {
            Self::Start => text_start(el, direction),
            Self::Center => el.text_center(),
            Self::End => text_end(el, direction),
        }
    }
}

/// A styled run of text using `type.css` roles and semantic tones.
#[derive(IntoElement)]
pub struct Text {
    id: Option<ElementId>,
    caller: &'static Location<'static>,
    content: SharedString,
    role: TextRole,
    tone: TextTone,
    align: TextAlign,
    max_lines: Option<usize>,
    italic: bool,
    underline: bool,
    mono: bool,
    refinement: StyleRefinement,
}

impl Text {
    /// Body text with the default role and foreground tone.
    ///
    /// Automatically receives a stable [`Role::Label`] node for assistive
    /// technology even when [`Text::id`] is omitted.
    #[track_caller]
    #[must_use]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            caller: Location::caller(),
            content: text.into(),
            role: TextRole::Body,
            tone: TextTone::Default,
            align: TextAlign::Start,
            max_lines: None,
            italic: false,
            underline: false,
            mono: false,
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

    /// Sets the visual type role.
    #[must_use]
    pub fn role(mut self, role: TextRole) -> Self {
        self.role = role;
        self
    }

    /// Sets the semantic foreground tone.
    #[must_use]
    pub fn tone(mut self, tone: TextTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets logical horizontal text alignment.
    #[must_use]
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// Truncates single-line overflow with an ellipsis.
    #[must_use]
    pub fn truncate(mut self, truncate: bool) -> Self {
        self.max_lines = if truncate { Some(1) } else { None };
        self
    }

    /// Clamps text to at most `lines` lines before truncating.
    #[must_use]
    pub fn line_clamp(mut self, lines: usize) -> Self {
        self.max_lines = Some(lines.max(1));
        self
    }

    /// Renders text in italics.
    #[must_use]
    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// Underlines the text.
    #[must_use]
    pub fn underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    /// Uses the theme's monospace font family (`--fc-font-family-mono`).
    #[must_use]
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }
}

impl Styled for Text {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Text {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let surface = active_surface(cx, theme);
        let mut el = div();
        el = self.role.apply(el, theme);
        el = self.tone.apply_in_surface(el, surface);
        el = self.align.apply(el, direction);
        if self.mono
            && let Some(family) = theme.font_family(Token::FontFamilyMono)
        {
            el = el.font_family(family);
        }
        if self.italic {
            el = el.italic();
        }
        if self.underline {
            el = el.underline();
        }
        if let Some(lines) = self.max_lines {
            el = el.min_w(zero_length(theme));
            el = if lines <= 1 {
                el.truncate()
            } else {
                el.line_clamp(lines)
            };
        }
        el.style().refine(&self.refinement);

        let a11y_label = self.content.clone();
        // Per utilities.css, `.fc-u-overline` uppercases presentationally while
        // keeping the un-transformed sentence-case string for screen readers.
        let shown: SharedString = if self.role == TextRole::Overline {
            self.content.to_uppercase().into()
        } else {
            self.content
        };
        el = el.child(shown);
        let stateful = if let Some(id) = self.id {
            #[cfg(feature = "testing")]
            if let Some(color) = self.tone.color_in_surface(surface) {
                crate::core::surface::record_resolved_text_color(cx, &id, color);
            }
            let id_for_debug = id.clone();
            el.id(id).debug_selector(move || id_for_debug.to_string())
        } else {
            let id = auto_element_id(AUTO_ID_TEXT, self.caller, window, cx);
            el.id(id)
        };
        stateful
            .role(Role::Label)
            .aria_label(a11y_label)
            .into_any_element()
    }
}

/// A semantic heading exposing [`Role::Heading`], its level, and accessible name.
#[derive(IntoElement)]
pub struct Heading {
    id: ElementId,
    level: HeadingLevel,
    text: SharedString,
    role: Option<TextRole>,
    tone: Option<TextTone>,
    align: TextAlign,
    truncate: bool,
    refinement: StyleRefinement,
}

impl Heading {
    /// Creates a heading at `level` with an explicit element id for assistive technology.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        level: HeadingLevel,
        text: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            level,
            text: text.into(),
            role: None,
            tone: None,
            align: TextAlign::Start,
            truncate: false,
            refinement: StyleRefinement::default(),
        }
    }

    /// Overrides the visual [`TextRole`] while preserving the semantic heading level.
    #[must_use]
    pub fn role(mut self, role: TextRole) -> Self {
        self.role = Some(role);
        self
    }

    /// Overrides the foreground [`TextTone`].
    #[must_use]
    pub fn tone(mut self, tone: TextTone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// Sets logical horizontal text alignment.
    #[must_use]
    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// Truncates long headings on one line with an ellipsis.
    #[must_use]
    pub fn truncate(mut self, truncate: bool) -> Self {
        self.truncate = truncate;
        self
    }
}

impl Styled for Heading {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

const fn heading_role_and_rank(level: HeadingLevel) -> (TextRole, usize) {
    #[allow(
        clippy::match_same_arms,
        reason = "`HeadingLevel` is #[non_exhaustive]; fallback matches H3 default"
    )]
    match level {
        HeadingLevel::H1 => (TextRole::Heading1, 1),
        HeadingLevel::H2 => (TextRole::Heading2, 2),
        HeadingLevel::H3 => (TextRole::Heading3, 3),
        HeadingLevel::H4 => (TextRole::Heading4, 4),
        HeadingLevel::H5 => (TextRole::Heading5, 5),
        HeadingLevel::H6 => (TextRole::Heading6, 6),
        _ => (TextRole::Heading3, 3),
    }
}

impl RenderOnce for Heading {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let surface = active_surface(cx, theme);
        let (default_role, aria_level) = heading_role_and_rank(self.level);
        let role = self.role.unwrap_or(default_role);
        let default_tone = if self.level == HeadingLevel::H6 {
            TextTone::Muted
        } else {
            TextTone::Default
        };
        let tone = self.tone.unwrap_or(default_tone);

        let a11y_label = self.text.clone();
        let display_text: SharedString = if role == TextRole::Overline {
            self.text.to_uppercase().into()
        } else {
            self.text
        };

        #[cfg(feature = "testing")]
        if let Some(color) = tone.color_in_surface(surface) {
            crate::core::surface::record_resolved_text_color(cx, &self.id, color);
        }

        let id_for_debug = self.id.clone();
        let mut el = div()
            .id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::Heading)
            .aria_level(aria_level)
            .aria_label(a11y_label);
        el = role.apply(el, theme);
        el = tone.apply_in_surface(el, surface);
        el = self.align.apply(el, direction);
        if self.truncate {
            el = el.min_w(zero_length(theme)).truncate();
        }
        el.style().refine(&self.refinement);
        el.child(display_text)
    }
}

/// Long-form prose container enforcing readable measure (`--fc-size-measure` /
/// `--fc-size-content-max`) and vertical block rhythm from `base.css`.
#[derive(IntoElement)]
pub struct Prose {
    id: Option<ElementId>,
    wide: bool,
    gap: StackGap,
    tone: TextTone,
    refinement: StyleRefinement,
    children: Vec<gpui::AnyElement>,
}

impl Prose {
    /// A prose container capped at `--fc-size-measure` (`65ch`) with `--fc-space-4` rhythm.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            wide: false,
            gap: StackGap::S4,
            tone: TextTone::Default,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id on the prose container.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Uses `--fc-size-content-max` (`75ch`) instead of `--fc-size-measure` (`65ch`).
    #[must_use]
    pub fn wide(mut self, wide: bool) -> Self {
        self.wide = wide;
        self
    }

    /// Sets the vertical spacing between prose blocks.
    #[must_use]
    pub fn gap(mut self, gap: StackGap) -> Self {
        self.gap = gap;
        self
    }

    /// Sets the default text tone inside the prose region.
    #[must_use]
    pub fn tone(mut self, tone: TextTone) -> Self {
        self.tone = tone;
        self
    }
}

impl Default for Prose {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Prose {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Prose {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Prose {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let surface = active_surface(cx, theme);
        let measure_token = if self.wide {
            Token::SizeContentMax
        } else {
            Token::SizeMeasure
        };
        let mut el = div().flex().flex_col().w_full().min_w(zero_length(theme));
        if let Some(max_measure) = ch_length(theme, measure_token, Token::FontSizeMd) {
            el = el.max_w(max_measure);
        }
        if let Some(gap) = theme.length(self.gap.token()) {
            el = el.gap(gap);
        }
        el = TextRole::Body.apply(el, theme);
        el = self.tone.apply_in_surface(el, surface);
        el = text_start(el, direction);
        el.style().refine(&self.refinement);
        el = el.children(self.children);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}
