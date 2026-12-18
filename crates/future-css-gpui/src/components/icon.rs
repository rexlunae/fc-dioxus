//! Built-in SVG icons from `icon.css`, rendered over `gpui::canvas` with RTL mirroring.

use crate::{
    AccessibleName, ActiveTheme, IconName, Theme, Token,
    components::typography::TextTone,
    core::{
        icons::icon_svg_colored,
        styling::{ICON_SIZE_LG_EM, ICON_SIZE_MD_EM, ICON_SIZE_SM_EM, scaled_length},
        surface::active_surface,
    },
};
use gpui::{
    AbsoluteLength, App, ElementId, Hsla, IntoElement, Refineable, RenderOnce, Role,
    StyleRefinement, Styled, Window, div, prelude::*,
};

/// Icon size relative to the base body font size (`--fc-font-size-md`), matching
/// `.fc-icon--sm` and `.fc-icon--lg` in `icon.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum IconSize {
    /// Equal to the surrounding text size (`1em`).
    Sm,
    /// Slightly enlarged for inline optical balance (`1.25em`, upstream's default).
    #[default]
    Md,
    /// Larger than body text (`1.5em`).
    Lg,
}

impl IconSize {
    /// Every icon size step.
    pub const ALL: &'static [Self] = &[Self::Sm, Self::Md, Self::Lg];

    /// Resolves the square glyph dimension against `--fc-font-size-md` in `theme`.
    #[must_use]
    pub fn length(self, theme: Theme) -> Option<AbsoluteLength> {
        let scale = match self {
            Self::Sm => ICON_SIZE_SM_EM,
            Self::Md => ICON_SIZE_MD_EM,
            Self::Lg => ICON_SIZE_LG_EM,
        };
        scaled_length(theme, Token::FontSizeMd, scale)
    }
}

/// An icon from upstream's built-in set, matching `.fc-icon` in `icon.css`.
///
/// Decorative by default: it sits beside visible text or inside a named control
/// without announcing an unlabeled image. Call [`Icon::label`] only when the
/// icon stands alone and carries meaning; it then exposes [`Role::Image`] with
/// that [`AccessibleName`]. Call [`Icon::decorative`] to clear any label.
///
/// Directional icons (`IconName::mirrored()`) flip horizontally when the active
/// [`Theme`] uses [`crate::Direction::Rtl`].
#[derive(IntoElement)]
pub struct Icon {
    id: ElementId,
    name: IconName,
    size: IconSize,
    label: Option<AccessibleName>,
    tone: Option<TextTone>,
    color: Option<Hsla>,
    refinement: StyleRefinement,
}

impl Icon {
    /// Creates a decorative icon at [`IconSize::Md`] that inherits the surrounding
    /// text colour (`currentColor`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, name: IconName) -> Self {
        Self {
            id: id.into(),
            name,
            size: IconSize::Md,
            label: None,
            tone: None,
            color: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the icon size.
    #[must_use]
    pub fn size(mut self, size: IconSize) -> Self {
        self.size = size;
        self
    }

    /// Marks the icon as decorative so it is omitted from the accessibility tree.
    #[must_use]
    pub fn decorative(mut self) -> Self {
        self.label = None;
        self
    }

    /// Gives the icon an accessible name, exposing it as [`Role::Image`].
    #[must_use]
    pub fn label(mut self, label: AccessibleName) -> Self {
        self.label = Some(label);
        self
    }

    /// Sets a semantic foreground [`TextTone`] from the active theme.
    #[must_use]
    pub fn tone(mut self, tone: TextTone) -> Self {
        self.tone = Some(tone);
        self.color = None;
        self
    }

    /// Sets an explicit stroke colour (overrides [`Icon::tone`] and inherited text colour).
    #[must_use]
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let surface = active_surface(cx, theme);
        let resolved_color = self
            .color
            .or_else(|| self.tone.and_then(|tone| tone.color_in_surface(surface)));

        let mut el = div().flex().items_center().justify_center().flex_shrink_0();
        if let Some(size) = self.size.length(theme) {
            el = el.w(size).h(size).child(icon_svg_colored(
                self.name,
                size,
                resolved_color,
                direction,
            ));
        }
        el.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        if let Some(label) = self.label {
            el.id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .role(Role::Image)
                .aria_label(label.to_string())
                .into_any_element()
        } else {
            // Omitting `.role(...)` keeps decorative icons out of the AccessKit tree.
            el.id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .into_any_element()
        }
    }
}
