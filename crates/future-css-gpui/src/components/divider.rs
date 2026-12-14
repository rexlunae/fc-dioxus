//! A thematic break or a vertical separator, matching upstream's divider.css.

use crate::{ActiveTheme, Token};
use gpui::{App, ElementId, IntoElement, RenderOnce, Role, Window, div, prelude::*};

/// Which way a divider runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Orientation {
    /// A horizontal rule between blocks.
    #[default]
    Horizontal,
    /// A vertical rule between items in a row.
    Vertical,
}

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
        let space = theme.length(Token::Space2);
        let rule = theme.length(Token::BorderWidthThin);
        let mut el = div()
            .id(self.id)
            .role(Role::Splitter)
            .flex_shrink_0()
            .self_stretch()
            .border_color(theme.color(Token::ColorBorderSubtle));
        // gpui has no logical properties or layout direction yet, so inline-start is
        // the left edge. Mirroring for right-to-left is tracked in the coverage manifest.
        match self.orientation {
            Orientation::Horizontal => {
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
                            el = el.ml(inset);
                        }
                    }
                    DividerInset::Middle => {
                        if let Some(inset) = theme.length(Token::Space4) {
                            el = el.mx(inset);
                        }
                    }
                }
            }
            Orientation::Vertical => {
                el = el.aria_orientation(gpui::Orientation::Vertical);
                if let Some(rule) = rule {
                    el = el.border_l(rule);
                }
                if let Some(space) = space {
                    el = el.mx(space);
                }
                // The CSS keeps a vertical rule at least 1em tall; the body size is
                // what 1em is for a divider in a row of body text.
                if let Some(min) = theme.length(Token::FontSizeMd) {
                    el = el.min_h(min);
                }
            }
        }
        el
    }
}
