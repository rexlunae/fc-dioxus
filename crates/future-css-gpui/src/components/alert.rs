//! Inline callouts and status alerts from `alert.css`.

use crate::{
    AccessibleName, ActiveTheme, IconName, Theme, Token,
    components::icon::{Icon, IconSize},
    core::{
        a11y::{NodeExtras, with_node_extras},
        icons::icon_svg_colored,
        keys::activation_button,
        styling::{
            ALERT_BORDER_MIX, ALERT_DISMISS_HOVER_MIX, focus_ring_shadows, inset_start,
            line_height, mix, pad_start, row_direction, scaled_length, text_start,
            transparent_color, zero_length,
        },
    },
};
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, FocusHandle, Hsla, IntoElement,
    KeyboardClickEvent, Refineable, RenderOnce, Role, SharedString, Stateful, StyleRefinement,
    Styled, Window, div, prelude::*,
};
use std::rc::Rc;

type DismissHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Semantic tone for [`Alert`], matching `.fc-alert` and `.fc-alert--*` in `alert.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum AlertTone {
    /// Neutral callout (`--fc-color-text-default` / `--fc-color-bg-subtle`).
    Neutral,
    /// Informational callout (`--fc-color-info-*`).
    #[default]
    Info,
    /// Positive outcome (`--fc-color-success-*`).
    Success,
    /// Attention needed (`--fc-color-warning-*`).
    Warning,
    /// Error or destructive consequence (`--fc-color-danger-*`).
    Danger,
}

/// Resolved background, foreground, edge accent, and border colours for an [`AlertTone`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlertPalette {
    /// Alert surface background (`--fc-alert-bg`).
    pub bg: Hsla,
    /// Alert text and icon colour (`--fc-alert-fg`).
    pub fg: Hsla,
    /// Solid inline-start accent stripe colour (`--fc-alert-edge`).
    pub edge: Hsla,
    /// Perimeter hairline border (`color-mix(var(--fc-alert-edge) 35%, transparent)`).
    pub border: Hsla,
}

impl AlertTone {
    /// Every alert tone variant.
    pub const ALL: &'static [Self] = &[
        Self::Neutral,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
    ];

    /// Resolves background, foreground, accent stripe, and border colours in `theme`.
    #[must_use]
    pub fn palette(self, theme: Theme) -> AlertPalette {
        let (fg_tok, bg_tok, edge_tok) = match self {
            Self::Neutral => (
                Token::ColorTextDefault,
                Token::ColorBgSubtle,
                Token::ColorBorderStrong,
            ),
            Self::Info => (
                Token::ColorInfoText,
                Token::ColorInfoBgSubtle,
                Token::ColorInfoBorder,
            ),
            Self::Success => (
                Token::ColorSuccessText,
                Token::ColorSuccessBgSubtle,
                Token::ColorSuccessBorder,
            ),
            Self::Warning => (
                Token::ColorWarningText,
                Token::ColorWarningBgSubtle,
                Token::ColorWarningBorder,
            ),
            Self::Danger => (
                Token::ColorDangerText,
                Token::ColorDangerBgSubtle,
                Token::ColorDangerBorder,
            ),
        };
        let fg = theme.color(fg_tok);
        let bg = theme.color(bg_tok);
        let edge = theme.color(edge_tok);
        let border = mix(transparent_color(), edge, ALERT_BORDER_MIX);
        AlertPalette {
            bg,
            fg,
            edge,
            border,
        }
    }

    /// Accessibility role exposed for this tone: [`Role::Alert`] for urgent
    /// tones (`Warning`, `Danger`) and [`Role::Status`] for polite tones.
    #[must_use]
    pub const fn role(self) -> Role {
        match self {
            Self::Warning | Self::Danger => Role::Alert,
            Self::Neutral | Self::Info | Self::Success => Role::Status,
        }
    }

    /// AccessKit live-region politeness matching [`AlertTone::role`].
    #[must_use]
    pub const fn live(self) -> accesskit::Live {
        match self {
            Self::Warning | Self::Danger => accesskit::Live::Assertive,
            Self::Neutral | Self::Info | Self::Success => accesskit::Live::Polite,
        }
    }

    /// Default decorative [`IconName`] for this tone.
    #[must_use]
    pub const fn default_icon(self) -> IconName {
        match self {
            Self::Neutral | Self::Info => IconName::Info,
            Self::Success => IconName::Success,
            Self::Warning => IconName::Warning,
            Self::Danger => IconName::Error,
        }
    }
}

/// Decorative icon choice for [`Alert`]. The text always carries the meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum AlertIcon {
    /// Tone-matched built-in icon (`Info`, `Success`, `Warning`, `Error`).
    #[default]
    Default,
    /// Omit the leading icon column.
    None,
    /// Render a specific built-in [`IconName`], omitted from the accessibility tree.
    Custom(IconName),
}

/// An inline feedback callout or status banner matching `alert.css`.
///
/// Exposes [`Role::Alert`] with [`accesskit::Live::Assertive`] for
/// [`AlertTone::Danger`] and [`AlertTone::Warning`], and [`Role::Status`] with
/// [`accesskit::Live::Polite`] for [`AlertTone::Info`], [`AlertTone::Success`],
/// and [`AlertTone::Neutral`].
#[derive(IntoElement)]
pub struct Alert {
    id: ElementId,
    title: SharedString,
    tone: AlertTone,
    body: Option<SharedString>,
    icon: AlertIcon,
    banner: bool,
    actions: Option<AnyElement>,
    dismiss_label: Option<AccessibleName>,
    dismiss_focus_handle: Option<FocusHandle>,
    on_dismiss: Option<DismissHandler>,
    refinement: StyleRefinement,
}

impl Alert {
    /// Creates an [`AlertTone::Info`] alert with `title`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            tone: AlertTone::Info,
            body: None,
            icon: AlertIcon::Default,
            banner: false,
            actions: None,
            dismiss_label: None,
            dismiss_focus_handle: None,
            on_dismiss: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the semantic tone, updating colours, default icon, role, and live politeness.
    #[must_use]
    pub fn tone(mut self, tone: AlertTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets supporting body text below the title (`.fc-alert__body`).
    #[must_use]
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Controls the decorative leading icon.
    #[must_use]
    pub fn icon(mut self, icon: AlertIcon) -> Self {
        self.icon = icon;
        self
    }

    /// Renders as an edge-to-edge banner with a bottom edge rule (`.fc-alert--banner`).
    #[must_use]
    pub fn banner(mut self, banner: bool) -> Self {
        self.banner = banner;
        self
    }

    /// Adds an action row below the alert body (`.fc-alert__actions`).
    #[must_use]
    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    /// Sets a custom accessible name for the dismiss button when [`Alert::on_dismiss`] is set.
    #[must_use]
    pub fn dismiss_label(mut self, label: AccessibleName) -> Self {
        self.dismiss_label = Some(label);
        self
    }

    /// Tracks an explicit [`FocusHandle`] on the dismiss button.
    #[must_use]
    pub fn dismiss_focus_handle(mut self, handle: FocusHandle) -> Self {
        self.dismiss_focus_handle = Some(handle);
        self
    }

    /// Renders a keyboard- and pointer-accessible dismiss button (`.fc-alert__dismiss`)
    /// that invokes `handler`.
    #[must_use]
    pub fn on_dismiss(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    pub(crate) const fn node_extras(&self) -> NodeExtras {
        NodeExtras {
            disabled: false,
            invalid: false,
            read_only: false,
            busy: false,
            live: Some(self.tone.live()),
            modal: false,
        }
    }
}

impl Styled for Alert {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

fn build_dismiss_button(
    id: ElementId,
    label: SharedString,
    fg: Hsla,
    focus_handle: Option<&FocusHandle>,
    handler: DismissHandler,
    theme: Theme,
) -> Stateful<Div> {
    let direction = theme.direction();
    let clear = transparent_color();
    let hover_bg = mix(clear, fg, ALERT_DISMISS_HOVER_MIX);
    let focus_ring = focus_ring_shadows(theme);
    let icon_size = IconSize::Sm
        .length(theme)
        .unwrap_or_else(|| zero_length(theme));

    let mut btn = div()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .bg(clear)
        .text_color(fg)
        .cursor_pointer()
        .p(zero_length(theme));
    if let Some(target) = theme.length(Token::SizeTargetMin) {
        btn = btn.w(target).h(target);
    }
    if let Some(neg_top) = scaled_length(theme, Token::Space05, -1.0) {
        btn = btn.mt(neg_top);
    }
    if let Some(radius) = theme.length(Token::RadiusMd) {
        btn = btn.rounded(radius);
    }

    let id_for_debug = id.clone();
    let mut interactive = btn
        .id(id)
        .debug_selector(move || id_for_debug.to_string())
        .role(Role::Button)
        .aria_label(label)
        .child(icon_svg_colored(
            IconName::Close,
            icon_size,
            Some(fg),
            direction,
        ))
        .hover(move |s| s.bg(hover_bg))
        .focus_visible(move |s| s.shadow(focus_ring));

    if let Some(handle) = focus_handle {
        interactive = interactive.track_focus(handle);
    } else {
        interactive = interactive.focusable().tab_stop(true);
    }

    let click_handler = Rc::clone(&handler);
    let key_handler = handler;
    interactive
        .on_click(move |event, window, cx| {
            if matches!(event, ClickEvent::Keyboard(_)) {
                return;
            }
            cx.stop_propagation();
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
        })
}

fn build_alert_shell(id: &ElementId, banner: bool, palette: AlertPalette, theme: Theme) -> Div {
    let direction = theme.direction();
    let zero = zero_length(theme);
    let mut shell = div()
        .relative()
        .overflow_hidden()
        .w_full()
        .min_w(zero)
        .bg(palette.bg)
        .text_color(palette.fg);

    if banner {
        shell = shell.rounded(zero).border_color(palette.edge);
        if let Some(thin) = theme.length(Token::BorderWidthThin) {
            shell = shell.border_b(thin);
        }
        return shell;
    }

    shell = shell.border_color(palette.border);
    if let Some(thin) = theme.length(Token::BorderWidthThin) {
        shell = shell.border(thin);
    }
    if let Some(radius) = theme.length(Token::RadiusLg) {
        shell = shell.rounded(radius);
    }
    let edge_id: ElementId = (id.clone(), "edge").into();
    let edge_debug = edge_id.clone();
    let mut stripe = inset_start(
        div().absolute().top(zero).bottom(zero).bg(palette.edge),
        direction,
        zero,
    );
    if let Some(stripe_w) = theme.length(Token::Space1) {
        stripe = stripe.w(stripe_w);
    }
    shell.child(
        stripe
            .id(edge_id)
            .debug_selector(move || edge_debug.to_string()),
    )
}

fn build_alert_content(
    id: &ElementId,
    title: SharedString,
    body: Option<SharedString>,
    actions: Option<AnyElement>,
    theme: Theme,
) -> Div {
    let direction = theme.direction();
    let mut content = div().flex().flex_col().flex_1().min_w(zero_length(theme));
    if let Some(gap) = theme.length(Token::Space1) {
        content = content.gap(gap);
    }

    let title_id: ElementId = (id.clone(), "title").into();
    let title_debug = title_id.clone();
    let mut title_el =
        text_start(div(), direction).font_weight(theme.font_weight(Token::FontWeightSemibold));
    if let Some(size) = theme.length(Token::FontSizeSm) {
        title_el = title_el.text_size(size);
    }
    if let Some(lh) = line_height(theme, Token::LineHeightSnug) {
        title_el = title_el.line_height(lh);
    }
    content = content.child(
        title_el
            .id(title_id)
            .debug_selector(move || title_debug.to_string())
            .child(title),
    );

    if let Some(body) = body {
        let body_id: ElementId = (id.clone(), "body").into();
        let body_debug = body_id.clone();
        let body_label = body.clone();
        let mut body_el = text_start(div(), direction);
        if let Some(size) = theme.length(Token::FontSizeSm) {
            body_el = body_el.text_size(size);
        }
        if let Some(lh) = line_height(theme, Token::LineHeightNormal) {
            body_el = body_el.line_height(lh);
        }
        content = content.child(
            body_el
                .id(body_id)
                .debug_selector(move || body_debug.to_string())
                .role(Role::Label)
                .aria_label(body_label)
                .child(body),
        );
    }

    if let Some(actions) = actions {
        let mut actions_row = row_direction(div().flex().flex_wrap(), direction);
        if let Some(gap) = theme.length(Token::Space2) {
            actions_row = actions_row.gap(gap);
        }
        if let Some(mt) = theme.length(Token::Space2) {
            actions_row = actions_row.mt(mt);
        }
        content = content.child(actions_row.child(actions));
    }

    content
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let palette = self.tone.palette(theme);
        let extras = self.node_extras();
        let title_a11y = self.title.clone();

        let mut shell = build_alert_shell(&self.id, self.banner, palette, theme);
        let mut row = row_direction(
            div()
                .flex()
                .items_start()
                .w_full()
                .min_w(zero_length(theme)),
            direction,
        );
        if let Some(gap) = theme.length(Token::Space3) {
            row = row.gap(gap);
        }
        if let Some(pad) = theme.length(Token::Space4) {
            row = row.p(pad);
        }
        if !self.banner
            && let Some(stripe_pad) = theme.length(Token::Space5)
        {
            row = pad_start(row, direction, stripe_pad);
        }

        let resolved_icon = match self.icon {
            AlertIcon::Default => Some(self.tone.default_icon()),
            AlertIcon::None => None,
            AlertIcon::Custom(name) => Some(name),
        };
        if let Some(icon_name) = resolved_icon {
            let mut icon_slot = div().flex().items_center().justify_center().flex_shrink_0();
            if let Some(icon_w) = theme.length(Token::Space5) {
                icon_slot = icon_slot.w(icon_w);
            }
            row = row.child(
                icon_slot.child(
                    Icon::new((self.id.clone(), "icon"), icon_name)
                        .size(IconSize::Md)
                        .color(palette.fg),
                ),
            );
        }

        row = row.child(build_alert_content(
            &self.id,
            self.title,
            self.body,
            self.actions,
            theme,
        ));

        if let Some(handler) = self.on_dismiss {
            let dismiss_label: SharedString = self.dismiss_label.map_or_else(
                || SharedString::new_static("Dismiss"),
                |name| name.to_string().into(),
            );
            row = row.child(build_dismiss_button(
                (self.id.clone(), "dismiss").into(),
                dismiss_label,
                palette.fg,
                self.dismiss_focus_handle.as_ref(),
                handler,
                theme,
            ));
        }

        shell = shell.child(row);
        shell.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        with_node_extras(
            shell
                .id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .role(self.tone.role())
                .aria_label(title_a11y),
            extras,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::a11y::apply_node_extras;

    #[test]
    fn alert_node_extras_match_assertive_and_polite_live_regions() {
        for tone in [AlertTone::Danger, AlertTone::Warning] {
            let alert = Alert::new("a-urgent", "Urgent").tone(tone);
            let mut node = accesskit::Node::new(tone.role());
            apply_node_extras(&mut node, &alert.node_extras());
            assert_eq!(tone.role(), Role::Alert);
            assert_eq!(node.live(), Some(accesskit::Live::Assertive));
        }

        for tone in [AlertTone::Info, AlertTone::Success, AlertTone::Neutral] {
            let alert = Alert::new("a-polite", "Notice").tone(tone);
            let mut node = accesskit::Node::new(tone.role());
            apply_node_extras(&mut node, &alert.node_extras());
            assert_eq!(tone.role(), Role::Status);
            assert_eq!(node.live(), Some(accesskit::Live::Polite));
        }
    }
}
