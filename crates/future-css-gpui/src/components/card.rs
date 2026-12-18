//! Composable card surfaces with header, body, and footer slots matching `card.css`.

use crate::{
    AccessibleName, ActiveTheme, Theme, ThemeToken, Token,
    core::{
        a11y::{NodeExtras, with_node_extras},
        keys::activation_button,
        styling::{
            focus_ring_shadows, pad_block, pad_inline, row_direction, transparent_color,
            zero_length,
        },
    },
};
use fc_tokens::BorderStyle;
use gpui::{
    AnyElement, App, Background, Bounds, BoxShadow, ClickEvent, Div, ElementId, FocusHandle, Hsla,
    IntoElement, KeyboardClickEvent, ParentElement, Refineable, RenderOnce, Role, Stateful,
    StyleRefinement, Styled, Window, div, prelude::*,
};
use std::rc::Rc;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Visual surface treatments for [`Card`], matching `.fc-card` and `.fc-card--*`
/// in `card.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum CardSurface {
    /// Standard bordered card surface (`--fc-card-bg`, `--fc-card-border`, `--fc-card-shadow`).
    #[default]
    Default,
    /// Raised card surface with transparent border and `--fc-shadow-raised`.
    Elevated,
    /// Theme-specific feature surface (`--fc-theme-feature-bg`, `--fc-theme-feature-fg`,
    /// `--fc-theme-feature-image`).
    Feature,
    /// Muted card surface (`--fc-color-bg-subtle`) with transparent border.
    Subtle,
    /// Interactive clickable card surface with hover, press, and focus-visible states.
    Interactive,
}

/// Resolved token colours, shadows, gradient, and border style for a [`CardSurface`].
#[derive(Debug, Clone, PartialEq)]
pub struct CardSurfaceStyle {
    /// Background fill colour.
    pub bg: Hsla,
    /// Optional theme gradient background (used by [`CardSurface::Feature`]).
    pub gradient: Option<Background>,
    /// Primary foreground text colour.
    pub fg: Hsla,
    /// Secondary muted text colour for card body copy.
    pub muted_fg: Hsla,
    /// Border colour (`transparent` for elevated and subtle surfaces).
    pub border: Hsla,
    /// Border line style (`--fc-card-border-style`, e.g. dashed in Blueprint).
    pub border_style: BorderStyle,
    /// Resting drop shadows (`--fc-card-shadow` or `--fc-shadow-raised`).
    pub shadows: Vec<BoxShadow>,
}

impl CardSurface {
    /// Every card surface variant.
    pub const ALL: &'static [Self] = &[
        Self::Default,
        Self::Elevated,
        Self::Feature,
        Self::Subtle,
        Self::Interactive,
    ];

    /// Resolves all surface colours, borders, shadows, and gradients in `theme`.
    #[must_use]
    pub fn resolved(self, theme: Theme) -> CardSurfaceStyle {
        let base_bg = theme
            .theme_color(ThemeToken::CardBg)
            .unwrap_or_else(|| theme.color(Token::ColorBgSurface));
        let base_border = theme
            .theme_color(ThemeToken::CardBorder)
            .unwrap_or_else(|| theme.color(Token::ColorBorderSubtle));
        let border_style = theme
            .theme_border_style(ThemeToken::CardBorderStyle)
            .unwrap_or(BorderStyle::Solid);
        let base_shadows = theme.theme_shadows(ThemeToken::CardShadow);
        let default_fg = theme.color(Token::ColorTextDefault);
        let default_muted = theme.color(Token::ColorTextMuted);
        let clear = transparent_color();

        match self {
            Self::Default | Self::Interactive => CardSurfaceStyle {
                bg: base_bg,
                gradient: None,
                fg: default_fg,
                muted_fg: default_muted,
                border: base_border,
                border_style,
                shadows: base_shadows,
            },
            Self::Elevated => CardSurfaceStyle {
                bg: base_bg,
                gradient: None,
                fg: default_fg,
                muted_fg: default_muted,
                border: clear,
                border_style,
                shadows: theme.shadows(Token::ShadowRaised),
            },
            Self::Feature => {
                let feature_surface = theme
                    .theme_color(ThemeToken::ThemeFeatureBg)
                    .unwrap_or(base_bg);
                let feature_ink = theme
                    .theme_color(ThemeToken::ThemeFeatureFg)
                    .unwrap_or(default_fg);
                let feature_muted = theme
                    .theme_color(ThemeToken::ThemeFeatureFg)
                    .unwrap_or(default_muted);
                CardSurfaceStyle {
                    bg: feature_surface,
                    gradient: theme.gradient(ThemeToken::ThemeFeatureImage),
                    fg: feature_ink,
                    muted_fg: feature_muted,
                    border: base_border,
                    border_style,
                    shadows: base_shadows,
                }
            }
            Self::Subtle => CardSurfaceStyle {
                bg: theme.color(Token::ColorBgSubtle),
                gradient: None,
                fg: default_fg,
                muted_fg: default_muted,
                border: clear,
                border_style,
                shadows: base_shadows,
            },
        }
    }
}

/// A grouped surface container with optional header, body, and footer slots
/// matching `card.css`.
///
/// Static cards expose [`Role::Region`] when given an [`AccessibleName`] via
/// [`Card::label`]. Cards using [`CardSurface::Interactive`] or [`Card::on_click`]
/// expose [`Role::Button`] and respond to both pointer clicks and keyboard
/// activation (`Enter` / `Space`), unless `.disabled(true)` is set.
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    surface: CardSurface,
    header: Option<AnyElement>,
    body: Option<AnyElement>,
    footer: Option<AnyElement>,
    footer_divided: bool,
    children: Vec<AnyElement>,
    label: Option<AccessibleName>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
    refinement: StyleRefinement,
}

impl Card {
    /// Creates a [`CardSurface::Default`] card container.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            surface: CardSurface::Default,
            header: None,
            body: None,
            footer: None,
            footer_divided: false,
            children: Vec::new(),
            label: None,
            disabled: false,
            focus_handle: None,
            on_click: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the card surface variant.
    #[must_use]
    pub fn surface(mut self, surface: CardSurface) -> Self {
        self.surface = surface;
        self
    }

    /// Sets the card header slot (`.fc-card__header`).
    #[must_use]
    pub fn header(mut self, content: impl IntoElement) -> Self {
        self.header = Some(content.into_any_element());
        self
    }

    /// Sets the card body slot (`.fc-card__body`).
    #[must_use]
    pub fn body(mut self, content: impl IntoElement) -> Self {
        self.body = Some(content.into_any_element());
        self
    }

    /// Sets the card footer slot (`.fc-card__footer`).
    #[must_use]
    pub fn footer(mut self, content: impl IntoElement) -> Self {
        self.footer = Some(content.into_any_element());
        self
    }

    /// Adds a top hairline divider to the footer slot (`.fc-card__footer--divided`).
    #[must_use]
    pub fn footer_divided(mut self, divided: bool) -> Self {
        self.footer_divided = divided;
        self
    }

    /// Sets an accessible name for the card region or interactive card button.
    #[must_use]
    pub fn label(mut self, label: AccessibleName) -> Self {
        self.label = Some(label);
        self
    }

    /// Disables activation and interactive affordances on an interactive card.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Tracks an explicit [`FocusHandle`] for programmatic focus control.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// Registers a pointer click and keyboard (`Enter`/`Space`) activation handler,
    /// making the card interactive unless `.disabled(true)` is set.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    fn is_interactive(&self) -> bool {
        self.surface == CardSurface::Interactive || self.on_click.is_some()
    }

    pub(crate) fn node_extras(&self) -> NodeExtras {
        NodeExtras {
            disabled: self.is_interactive() && self.disabled,
            busy: false,
            invalid: false,
            read_only: false,
            live: None,
            modal: false,
        }
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn build_card_shell(
    surface: CardSurface,
    surface_style: &CardSurfaceStyle,
    theme: Theme,
    is_interactive_surface: bool,
    disabled: bool,
) -> Div {
    let mut el = div()
        .relative()
        .flex()
        .flex_col()
        .min_w(zero_length(theme))
        .text_color(surface_style.fg)
        .border_color(surface_style.border)
        .overflow_hidden();

    if let Some(gradient) = surface_style.gradient {
        el = el.bg(gradient);
    } else {
        el = el.bg(surface_style.bg);
    }
    if let Some(border_w) = theme
        .theme_length(ThemeToken::BorderWidthSurface)
        .or_else(|| theme.length(Token::BorderWidthThin))
    {
        el = el.border(border_w);
    }
    if surface_style.border_style == BorderStyle::Dashed && !surface_style.border.is_transparent() {
        el = el.border_dashed();
    }
    if let Some(radius) = theme.length(Token::RadiusXl) {
        el = el.rounded(radius);
    }
    if !surface_style.shadows.is_empty() {
        el = el.shadow(surface_style.shadows.clone());
    }
    if surface == CardSurface::Feature
        && let Some(pad) = theme.length(Token::Space6)
    {
        el = el.p(pad);
    }
    if is_interactive_surface {
        el = if disabled {
            el.cursor_not_allowed()
        } else {
            el.cursor_pointer()
        };
    }
    el
}

fn build_header_slot(id: ElementId, content: AnyElement, theme: Theme) -> Stateful<Div> {
    let header_debug = id.clone();
    let mut slot = row_direction(div().flex().items_start(), theme.direction());
    if let Some(gap) = theme.length(Token::Space3) {
        slot = slot.gap(gap);
    }
    if let Some(pad_x) = theme.length(Token::Space5) {
        slot = pad_inline(slot, pad_x);
    }
    if let Some(pad_top) = theme.length(Token::Space5) {
        slot = slot.pt(pad_top);
    }
    slot.id(id)
        .debug_selector(move || header_debug.to_string())
        .child(content)
}

fn build_body_slot(
    id: ElementId,
    content: AnyElement,
    muted_fg: Hsla,
    theme: Theme,
) -> Stateful<Div> {
    let body_debug = id.clone();
    let mut slot = div().flex().flex_col().flex_1().text_color(muted_fg);
    if let Some(gap) = theme.length(Token::Space4) {
        slot = slot.gap(gap);
    }
    if let Some(pad_x) = theme.length(Token::Space5) {
        slot = pad_inline(slot, pad_x);
    }
    if let Some(pad_y) = theme.length(Token::Space5) {
        slot = pad_block(slot, pad_y);
    }
    if let Some(font_size) = theme.length(Token::FontSizeSm) {
        slot = slot.text_size(font_size);
    }
    slot.id(id)
        .debug_selector(move || body_debug.to_string())
        .child(content)
}

fn build_footer_slot(
    id: ElementId,
    content: AnyElement,
    divided: bool,
    theme: Theme,
) -> Stateful<Div> {
    let footer_debug = id.clone();
    let mut slot = row_direction(div().flex().flex_wrap().items_center(), theme.direction());
    if let Some(gap) = theme.length(Token::Space2) {
        slot = slot.gap(gap);
    }
    if let Some(pad_x) = theme.length(Token::Space5) {
        slot = pad_inline(slot, pad_x);
    }
    if let Some(pad_bottom) = theme.length(Token::Space5) {
        slot = slot.pb(pad_bottom);
    }
    if divided {
        if let Some(rule) = theme.length(Token::BorderWidthThin) {
            slot = slot.border_t(rule);
        }
        slot = slot.border_color(theme.color(Token::ColorBorderSubtle));
        if let Some(pad_top) = theme.length(Token::Space4) {
            slot = slot.pt(pad_top);
        }
    } else if let Some(pad_top) = theme.length(Token::Space3) {
        slot = slot.pt(pad_top);
    }
    slot.id(id)
        .debug_selector(move || footer_debug.to_string())
        .child(content)
}

fn attach_card_interactions(
    mut card_el: Stateful<Div>,
    theme: Theme,
    on_click: Option<ClickHandler>,
) -> Stateful<Div> {
    let hover_border = theme.color(Token::ColorBorderDefault);
    let hover_shadows = theme.shadows(Token::ShadowOverlay);
    let active_shadows = theme.shadows(Token::ShadowRaised);
    let focus_border = theme.color(Token::ColorAccentBorder);
    let focus_ring = focus_ring_shadows(theme);

    card_el = card_el
        .hover(move |s| {
            let s = s.border_color(hover_border);
            if hover_shadows.is_empty() {
                s
            } else {
                s.shadow(hover_shadows)
            }
        })
        .active(move |s| {
            if active_shadows.is_empty() {
                s.shadow_none()
            } else {
                s.shadow(active_shadows)
            }
        })
        .focus_visible(move |s| s.border_color(focus_border).shadow(focus_ring));

    if let Some(handler) = on_click {
        let click_handler = Rc::clone(&handler);
        let key_handler = handler;
        card_el = card_el
            .on_click(move |event, window, cx| {
                // Keyboard activation is handled via `on_key_down` + `core::keys`
                // so key-down + key-up never double-fires.
                if matches!(event, ClickEvent::Keyboard(_)) {
                    return;
                }
                click_handler(event, window, cx);
            })
            .on_key_down(move |event, window, cx| {
                if let Some(button) = activation_button(event) {
                    window.prevent_default();
                    cx.stop_propagation();
                    let click = ClickEvent::Keyboard(KeyboardClickEvent {
                        button,
                        bounds: Bounds::default(),
                    });
                    key_handler(&click, window, cx);
                }
            });
    }
    card_el
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let surface_style = self.surface.resolved(theme);
        let is_interactive_surface = self.is_interactive();
        let can_activate = is_interactive_surface && !self.disabled;
        let extras = self.node_extras();

        let mut el = build_card_shell(
            self.surface,
            &surface_style,
            theme,
            is_interactive_surface,
            self.disabled,
        );

        if let Some(header) = self.header {
            el = el.child(build_header_slot(
                (self.id.clone(), "header").into(),
                header,
                theme,
            ));
        }
        if let Some(body) = self.body {
            el = el.child(build_body_slot(
                (self.id.clone(), "body").into(),
                body,
                surface_style.muted_fg,
                theme,
            ));
        }
        if !self.children.is_empty() {
            el = el.children(self.children);
        }
        if let Some(footer) = self.footer {
            el = el.child(build_footer_slot(
                (self.id.clone(), "footer").into(),
                footer,
                self.footer_divided,
                theme,
            ));
        }

        el.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        let mut card_el = el
            .id(self.id)
            .debug_selector(move || id_for_debug.to_string());

        if is_interactive_surface {
            card_el = card_el.role(Role::Button);
        } else if self.label.is_some() {
            card_el = card_el.role(Role::Region);
        }
        if let Some(label) = self.label {
            card_el = card_el.aria_label(label.to_string());
        }
        if let Some(handle) = self.focus_handle.as_ref() {
            card_el = card_el.track_focus(handle);
        } else if can_activate {
            card_el = card_el.focusable().tab_stop(true);
        }
        if can_activate {
            card_el = attach_card_interactions(card_el, theme, self.on_click);
        }

        with_node_extras(card_el, extras)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::a11y::apply_node_extras;

    #[test]
    fn disabled_card_sets_accesskit_disabled_extra() {
        let enabled = Card::new("c-enabled").surface(CardSurface::Interactive);
        let disabled = Card::new("c-disabled")
            .surface(CardSurface::Interactive)
            .disabled(true);

        let mut node = accesskit::Node::new(accesskit::Role::Button);
        apply_node_extras(&mut node, &enabled.node_extras());
        assert!(!node.is_disabled());

        apply_node_extras(&mut node, &disabled.node_extras());
        assert!(node.is_disabled());
    }
}
