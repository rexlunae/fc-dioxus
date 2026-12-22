//! Empty and failed region placeholders from `empty-state.css`.

use crate::{
    ActiveTheme, HeadingLevel, IconName, Token,
    components::{
        icon::{Icon, IconSize},
        typography::{Heading, Text, TextAlign, TextRole, TextTone},
    },
    core::{
        a11y::{NodeExtras, with_node_extras},
        styling::{
            EMPTY_STATE_MAX_WIDTH_REMS, layout_rems, pad_block, pad_inline, row_direction,
            zero_length,
        },
    },
};
use gpui::{
    AnyElement, App, ElementId, IntoElement, Refineable, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*,
};

/// A centred placeholder for an empty or failed region matching `empty-state.css`.
///
/// Renders an optional decorative icon badge, a semantic [`Heading`], optional
/// supporting description copy, and one or more action controls. Exposes
/// [`Role::Alert`] with [`accesskit::Live::Assertive`] when both `.error(true)`
/// and `.announce(true)` are set, and [`Role::Region`] otherwise so an empty
/// page on initial load does not interrupt assistive technology.
#[derive(IntoElement)]
pub struct EmptyState {
    id: ElementId,
    heading: SharedString,
    heading_level: HeadingLevel,
    description: Option<SharedString>,
    icon: Option<IconName>,
    actions: Vec<AnyElement>,
    compact: bool,
    error: bool,
    announce: bool,
    refinement: StyleRefinement,
}

impl EmptyState {
    /// Creates an empty-state placeholder with `heading` at [`HeadingLevel::H2`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>, heading: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            heading: heading.into(),
            heading_level: HeadingLevel::H2,
            description: None,
            icon: None,
            actions: Vec::new(),
            compact: false,
            error: false,
            announce: false,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the semantic outline level of the heading (defaults to [`HeadingLevel::H2`]).
    #[must_use]
    pub fn heading_level(mut self, level: HeadingLevel) -> Self {
        self.heading_level = level;
        self
    }

    /// Sets supporting copy below the heading (`.fc-empty__body`).
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a decorative leading icon tile (`.fc-empty__icon`), omitted from the
    /// accessibility tree.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Appends a follow-up action control to `.fc-empty__actions`.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Uses compact vertical padding (`--fc-space-6`, `.fc-empty--compact`).
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Styles the icon badge with danger tokens (`.fc-empty--error`).
    #[must_use]
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// Announces an error state as [`Role::Alert`] when [`EmptyState::error`] is
    /// also `true`.
    #[must_use]
    pub fn announce(mut self, announce: bool) -> Self {
        self.announce = announce;
        self
    }

    pub(crate) const fn is_announced_error(&self) -> bool {
        self.error && self.announce
    }

    pub(crate) const fn node_extras(&self) -> NodeExtras {
        NodeExtras {
            disabled: false,
            invalid: false,
            read_only: false,
            busy: false,
            live: if self.is_announced_error() {
                Some(accesskit::Live::Assertive)
            } else {
                None
            },
            modal: false,
        }
    }
}

impl Styled for EmptyState {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

fn build_icon_tile(
    id: &ElementId,
    icon_name: IconName,
    error: bool,
    theme: crate::Theme,
) -> gpui::Div {
    let (tile_surface, icon_color) = if error {
        (
            theme.color(Token::ColorDangerBgSubtle),
            theme.color(Token::ColorDangerText),
        )
    } else {
        (
            theme.color(Token::ColorBgSubtle),
            theme.color(Token::ColorTextMuted),
        )
    };
    let mut tile = div()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .bg(tile_surface)
        .text_color(icon_color);
    if let Some(side) = theme.length(Token::Space12) {
        tile = tile.w(side).h(side);
    }
    if let Some(mb) = theme.length(Token::Space2) {
        tile = tile.mb(mb);
    }
    if let Some(radius) = theme.length(Token::RadiusXl) {
        tile = tile.rounded(radius);
    }
    tile.child(
        Icon::new((id.clone(), "icon"), icon_name)
            .size(IconSize::Lg)
            .color(icon_color),
    )
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let announced_error = self.is_announced_error();
        let extras = self.node_extras();
        let zero = zero_length(theme);

        let mut el = div()
            .flex()
            .flex_col()
            .items_center()
            .w_full()
            .min_w(zero)
            .mx_auto()
            .text_center();

        if let Some(max_w) = layout_rems(theme, EMPTY_STATE_MAX_WIDTH_REMS) {
            el = el.max_w(max_w);
        }
        if let Some(gap) = theme.length(Token::Space2) {
            el = el.gap(gap);
        }
        let pad_y_token = if self.compact {
            Token::Space6
        } else {
            Token::Space12
        };
        if let Some(pad_y) = theme.length(pad_y_token) {
            el = pad_block(el, pad_y);
        }
        if let Some(pad_x) = theme.length(Token::Space4) {
            el = pad_inline(el, pad_x);
        }
        if let Some(icon_name) = self.icon {
            el = el.child(build_icon_tile(&self.id, icon_name, self.error, theme));
        }

        let a11y_label = self.heading.clone();
        let mut heading_el = Heading::new(
            (self.id.clone(), "heading"),
            self.heading_level,
            self.heading,
        )
        .tone(TextTone::Default)
        .align(TextAlign::Center)
        .font_weight(theme.font_weight(Token::FontWeightSemibold));
        if let Some(size) = theme.length(Token::FontSizeLg) {
            heading_el = heading_el.text_size(size);
        }
        el = el.child(heading_el);

        if let Some(description) = self.description {
            el = el.child(
                Text::new(description)
                    .id((self.id.clone(), "description"))
                    .role(TextRole::BodySmall)
                    .tone(TextTone::Muted)
                    .align(TextAlign::Center),
            );
        }

        if !self.actions.is_empty() {
            let mut actions_row =
                row_direction(div().flex().flex_wrap().justify_center(), direction);
            if let Some(gap) = theme.length(Token::Space2) {
                actions_row = actions_row.gap(gap);
            }
            if let Some(mt) = theme.length(Token::Space3) {
                actions_row = actions_row.mt(mt);
            }
            el = el.child(actions_row.children(self.actions));
        }

        el.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        let role = if announced_error {
            Role::Alert
        } else {
            Role::Region
        };
        with_node_extras(
            el.id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .role(role)
                .aria_label(a11y_label),
            extras,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::a11y::apply_node_extras;

    #[test]
    fn empty_state_sets_assertive_live_only_when_error_and_announced() {
        let plain = EmptyState::new("e-plain", "Nothing here");
        let quiet_err = EmptyState::new("e-err", "Failed").error(true);
        let live_err = EmptyState::new("e-live", "Failed")
            .error(true)
            .announce(true);

        let mut node = accesskit::Node::new(accesskit::Role::Region);
        apply_node_extras(&mut node, &plain.node_extras());
        assert_eq!(node.live(), None);

        apply_node_extras(&mut node, &quiet_err.node_extras());
        assert_eq!(node.live(), None);

        apply_node_extras(&mut node, &live_err.node_extras());
        assert_eq!(node.live(), Some(accesskit::Live::Assertive));
    }
}
