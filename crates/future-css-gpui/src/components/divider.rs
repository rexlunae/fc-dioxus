//! A thematic break or a vertical separator, matching upstream's divider.css.

use crate::{
    ActiveTheme, Orientation, Token,
    core::styling::{border_start, margin_start},
};
use gpui::{App, ElementId, IntoElement, RenderOnce, Role, Window, div, prelude::*};

/// Inset of a horizontal divider (`fc-divider--inset`, `fc-divider--middle`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum DividerInset {
    /// Full width.
    #[default]
    None,
    /// Starts where a list item's text does.
    Inset,
    /// Inset from both edges.
    Middle,
}

/// A thin rule between groups of content, announced as a separator.
///
/// Unlike fc-dioxus, it takes an element id: gpui only exposes elements that have
/// one to assistive technology.
#[derive(IntoElement)]
pub struct Divider {
    id: ElementId,
    orientation: Orientation,
    inset: DividerInset,
}

impl Divider {
    /// A horizontal divider.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            orientation: Orientation::Horizontal,
            inset: DividerInset::None,
        }
    }

    /// Sets which way the divider runs.
    #[must_use]
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the inset of a horizontal divider. Ignored when vertical, as in the CSS.
    #[must_use]
    pub fn inset(mut self, inset: DividerInset) -> Self {
        self.inset = inset;
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let space = theme.length(Token::Space2);
        let rule = theme.length(Token::BorderWidthThin);
        let id_for_debug = self.id.clone();
        let mut el = div()
            .id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::Splitter)
            .flex_shrink_0()
            .self_stretch()
            .border_color(theme.color(Token::ColorBorderSubtle));
        // Logical inline edges (`margin_start` / `border_start`) mirror left/right
        // automatically when `Theme::direction()` is `Direction::Rtl`.
        if self.orientation == Orientation::Vertical {
            el = el.aria_orientation(gpui::Orientation::Vertical);
            if let Some(rule) = rule {
                el = border_start(el, direction, rule);
            }
            if let Some(space) = space {
                el = el.mx(space);
            }
            // The CSS keeps a vertical rule at least 1em tall; the body size is
            // what 1em is for a divider in a row of body text.
            if let Some(min) = theme.length(Token::FontSizeMd) {
                el = el.min_h(min);
            }
        } else {
            // Horizontal, and the default for any orientation fc-spec adds later.
            el = el.aria_orientation(gpui::Orientation::Horizontal);
            if let Some(rule) = rule {
                el = el.border_t(rule);
            }
            if let Some(space) = space {
                el = el.my(space);
            }
            match self.inset {
                DividerInset::None => {}
                DividerInset::Inset => {
                    if let Some(inset) = theme.length(Token::Space12) {
                        el = margin_start(el, direction, inset);
                    }
                }
                DividerInset::Middle => {
                    if let Some(inset) = theme.length(Token::Space4) {
                        el = el.mx(inset);
                    }
                }
            }
        }
        el
    }
}
