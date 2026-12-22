//! Interaction, accessibility, and theme-token tests for `Button`, `IconButton`, and `Card`.
#![forbid(unsafe_code)]

use fc_tokens::BorderStyle;
use future_css_gpui::{
    AccessibleName, ActiveTheme, Contrast, Design, Direction, HeadingLevel, IconName, Palette,
    Scheme, Theme, ThemeToken, Token,
    components::{
        button::{Button, ButtonSize, ButtonVariant, IconButton},
        card::{Card, CardSurface},
        description_list::{DescriptionItem, DescriptionList},
        layout::{Cluster, Container, Inline, Stack},
        typography::{Heading, Text, TextTone},
    },
    testing::{A11yNode, a11y_snapshot, resolved_text_color, trigger_a11y_click},
};
use gpui::{
    Context, FocusHandle, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px, solid_background,
};
use std::{cell::Cell, rc::Rc};

fn flatten_nodes(nodes: &[A11yNode]) -> Vec<&A11yNode> {
    let mut out = Vec::new();
    for node in nodes {
        out.push(node);
        out.extend(flatten_nodes(&node.children));
    }
    out
}

fn press_and_release_key(cx: &mut VisualTestContext, raw: &'static str) {
    let Ok(keystroke) = Keystroke::parse(raw) else {
        return;
    };
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.run_until_parked();
}

struct ButtonA11yFixture;

impl Render for ButtonA11yFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(close_name) = AccessibleName::try_from("Close dialog").ok() else {
            return div().into_any_element();
        };
        let Some(refresh_name) = AccessibleName::try_from("Refresh workspace").ok() else {
            return div().into_any_element();
        };

        let mut root = div().flex().flex_col();
        for (index, &variant) in ButtonVariant::ALL.iter().enumerate() {
            let label = format!("Action {index}");
            root = root.child(
                Button::new(("btn-variant", index), label)
                    .variant(variant)
                    .leading_icon(IconName::Check)
                    .trailing_icon(IconName::ArrowEnd),
            );
        }
        for (index, &size) in ButtonSize::ALL.iter().enumerate() {
            let label = format!("Size {index}");
            root = root.child(Button::new(("btn-size", index), label).size(size));
        }

        root.child(
            Button::new("btn-disabled", "Disabled action")
                .variant(ButtonVariant::Primary)
                .disabled(true),
        )
        .child(
            Button::new("btn-busy", "Saving changes")
                .variant(ButtonVariant::Primary)
                .busy(true),
        )
        .child(
            Button::new("btn-block", "Full width")
                .variant(ButtonVariant::Outline)
                .block(true),
        )
        .child(IconButton::new(
            "icon-btn-close",
            IconName::Close,
            close_name,
        ))
        .child(
            IconButton::new("icon-btn-refresh", IconName::Refresh, refresh_name)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .busy(true),
        )
        .into_any_element()
    }
}

#[gpui::test]
fn button_and_icon_button_expose_button_role_and_accessible_names(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, cx) = cx.add_window_view(|_, _| ButtonA11yFixture);
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    let button_names: Vec<&str> = flat
        .iter()
        .filter(|node| node.role == "Button")
        .filter_map(|node| node.name.as_deref())
        .collect();

    for index in 0..ButtonVariant::ALL.len() {
        let expected = format!("Action {index}");
        assert!(
            button_names.contains(&expected.as_str()),
            "missing Button variant {expected:?} in {button_names:?}"
        );
    }
    for index in 0..ButtonSize::ALL.len() {
        let expected = format!("Size {index}");
        assert!(
            button_names.contains(&expected.as_str()),
            "missing Button size {expected:?} in {button_names:?}"
        );
    }
    assert!(button_names.contains(&"Disabled action"));
    assert!(button_names.contains(&"Saving changes"));
    assert!(button_names.contains(&"Full width"));
    assert!(button_names.contains(&"Close dialog"));
    assert!(button_names.contains(&"Refresh workspace"));
}

struct ClickableButtonsFixture {
    enabled_clicks: Rc<Cell<usize>>,
    disabled_clicks: Rc<Cell<usize>>,
    busy_clicks: Rc<Cell<usize>>,
    icon_enabled_clicks: Rc<Cell<usize>>,
    icon_disabled_clicks: Rc<Cell<usize>>,
    icon_busy_clicks: Rc<Cell<usize>>,
    enabled_focus: FocusHandle,
    disabled_focus: FocusHandle,
    busy_focus: FocusHandle,
}

impl Render for ClickableButtonsFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(icon_ok) = AccessibleName::try_from("Confirm").ok() else {
            return div().into_any_element();
        };
        let Some(icon_off) = AccessibleName::try_from("Unavailable").ok() else {
            return div().into_any_element();
        };
        let Some(icon_wait) = AccessibleName::try_from("Working").ok() else {
            return div().into_any_element();
        };

        let enabled_clicks = Rc::clone(&self.enabled_clicks);
        let disabled_clicks = Rc::clone(&self.disabled_clicks);
        let busy_clicks = Rc::clone(&self.busy_clicks);
        let icon_enabled_clicks = Rc::clone(&self.icon_enabled_clicks);
        let icon_disabled_clicks = Rc::clone(&self.icon_disabled_clicks);
        let icon_busy_clicks = Rc::clone(&self.icon_busy_clicks);

        div()
            .flex()
            .flex_col()
            .child(
                Button::new("btn-enabled", "Run")
                    .variant(ButtonVariant::Primary)
                    .focus_handle(self.enabled_focus.clone())
                    .on_click(move |_, _, _| enabled_clicks.set(enabled_clicks.get() + 1)),
            )
            .child(
                Button::new("btn-disabled-click", "Blocked")
                    .disabled(true)
                    .focus_handle(self.disabled_focus.clone())
                    .on_click(move |_, _, _| disabled_clicks.set(disabled_clicks.get() + 1)),
            )
            .child(
                Button::new("btn-busy-click", "Loading")
                    .busy(true)
                    .focus_handle(self.busy_focus.clone())
                    .on_click(move |_, _, _| busy_clicks.set(busy_clicks.get() + 1)),
            )
            .child(
                IconButton::new("icon-enabled", IconName::Check, icon_ok).on_click(
                    move |_, _, _| {
                        icon_enabled_clicks.set(icon_enabled_clicks.get() + 1);
                    },
                ),
            )
            .child(
                IconButton::new("icon-disabled", IconName::Close, icon_off)
                    .disabled(true)
                    .on_click(move |_, _, _| {
                        icon_disabled_clicks.set(icon_disabled_clicks.get() + 1);
                    }),
            )
            .child(
                IconButton::new("icon-busy", IconName::Refresh, icon_wait)
                    .busy(true)
                    .on_click(move |_, _, _| {
                        icon_busy_clicks.set(icon_busy_clicks.get() + 1);
                    }),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn clicking_and_keyboard_activating_buttons_obey_enabled_disabled_and_busy(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let enabled_clicks = Rc::new(Cell::new(0_usize));
    let disabled_clicks = Rc::new(Cell::new(0_usize));
    let busy_clicks = Rc::new(Cell::new(0_usize));
    let icon_enabled_clicks = Rc::new(Cell::new(0_usize));
    let icon_disabled_clicks = Rc::new(Cell::new(0_usize));
    let icon_busy_clicks = Rc::new(Cell::new(0_usize));

    let (enabled_focus, disabled_focus, busy_focus) =
        cx.update(|cx| (cx.focus_handle(), cx.focus_handle(), cx.focus_handle()));

    let (_view, cx) = cx.add_window_view(|_, _| ClickableButtonsFixture {
        enabled_clicks: Rc::clone(&enabled_clicks),
        disabled_clicks: Rc::clone(&disabled_clicks),
        busy_clicks: Rc::clone(&busy_clicks),
        icon_enabled_clicks: Rc::clone(&icon_enabled_clicks),
        icon_disabled_clicks: Rc::clone(&icon_disabled_clicks),
        icon_busy_clicks: Rc::clone(&icon_busy_clicks),
        enabled_focus: enabled_focus.clone(),
        disabled_focus: disabled_focus.clone(),
        busy_focus: busy_focus.clone(),
    });
    cx.run_until_parked();

    for selector in [
        "btn-enabled",
        "btn-disabled-click",
        "btn-busy-click",
        "icon-enabled",
        "icon-disabled",
        "icon-busy",
    ] {
        let bounds = cx.debug_bounds(selector);
        assert!(bounds.is_some(), "missing bounds for {selector}");
        if let Some(bounds) = bounds {
            cx.simulate_click(bounds.center(), Modifiers::none());
        }
    }
    cx.run_until_parked();

    assert_eq!(enabled_clicks.get(), 1);
    assert_eq!(disabled_clicks.get(), 0);
    assert_eq!(busy_clicks.get(), 0);
    assert_eq!(icon_enabled_clicks.get(), 1);
    assert_eq!(icon_disabled_clicks.get(), 0);
    assert_eq!(icon_busy_clicks.get(), 0);

    // Keyboard activation (Enter + Space) on focused enabled button fires once per press
    // and never double-fires on key-up.
    cx.update(|window, cx| window.focus(&enabled_focus, cx));
    cx.run_until_parked();
    press_and_release_key(cx, "enter");
    assert_eq!(enabled_clicks.get(), 2);
    press_and_release_key(cx, "space");
    assert_eq!(enabled_clicks.get(), 3);
    press_and_release_key(cx, "ctrl-enter");
    assert_eq!(enabled_clicks.get(), 3);

    // Keyboard activation on disabled and busy buttons must be blocked.
    cx.update(|window, cx| window.focus(&disabled_focus, cx));
    cx.run_until_parked();
    press_and_release_key(cx, "enter");
    press_and_release_key(cx, "space");
    assert_eq!(disabled_clicks.get(), 0);

    cx.update(|window, cx| window.focus(&busy_focus, cx));
    cx.run_until_parked();
    press_and_release_key(cx, "enter");
    press_and_release_key(cx, "space");
    assert_eq!(busy_clicks.get(), 0);
}

struct ButtonRtlFixture;

impl Render for ButtonRtlFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Button::new("rtl-btn", "Continue")
            .variant(ButtonVariant::Primary)
            .leading_icon(IconName::Check)
            .trailing_icon(IconName::ArrowEnd)
    }
}

#[gpui::test]
fn button_mirrors_leading_and_trailing_icons_between_ltr_and_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, ltr_cx) = cx.add_window_view(|_, _| ButtonRtlFixture);
    ltr_cx.run_until_parked();
    let ltr_lead = ltr_cx.debug_bounds("rtl-btn-leading-icon");
    let ltr_trail = ltr_cx.debug_bounds("rtl-btn-trailing-icon");
    assert!(
        ltr_lead.is_some_and(|lead| ltr_trail.is_some_and(|trail| lead.origin.x < trail.origin.x)),
        "LTR leading icon sits left of trailing icon: {ltr_lead:?} vs {ltr_trail:?}"
    );

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| ButtonRtlFixture);
    rtl_cx.run_until_parked();
    let rtl_lead = rtl_cx.debug_bounds("rtl-btn-leading-icon");
    let rtl_trail = rtl_cx.debug_bounds("rtl-btn-trailing-icon");
    assert!(
        rtl_lead.is_some_and(|lead| rtl_trail.is_some_and(|trail| lead.origin.x > trail.origin.x)),
        "RTL leading icon sits right of trailing icon: {rtl_lead:?} vs {rtl_trail:?}"
    );
}

#[test]
fn button_primary_and_card_surfaces_resolve_theme_cascade_tokens() {
    let helix_dark = Theme::with_config(
        Design::Helix,
        Palette::Helix,
        Scheme::Dark,
        Contrast::Standard,
        Direction::Ltr,
    );
    let primary = ButtonVariant::Primary.palette(helix_dark);
    assert_eq!(
        primary.bg,
        helix_dark
            .theme_color(ThemeToken::BtnPrimaryBg)
            .unwrap_or_else(|| helix_dark.color(Token::ColorAccentBg))
    );
    assert_eq!(
        primary.fg,
        helix_dark
            .theme_color(ThemeToken::BtnPrimaryFg)
            .unwrap_or_else(|| helix_dark.color(Token::ColorTextOnAccent))
    );
    assert_eq!(
        primary.hover_bg,
        helix_dark
            .theme_color(ThemeToken::BtnPrimaryBgHover)
            .unwrap_or_else(|| helix_dark.color(Token::ColorAccentBgHover))
    );
    assert_eq!(
        primary.active_bg,
        helix_dark
            .theme_color(ThemeToken::BtnPrimaryBgActive)
            .unwrap_or_else(|| helix_dark.color(Token::ColorAccentBgActive))
    );

    let default_card = CardSurface::Default.resolved(helix_dark);
    assert_eq!(
        default_card.bg,
        helix_dark
            .theme_color(ThemeToken::CardBg)
            .unwrap_or_else(|| helix_dark.color(Token::ColorBgSurface))
    );
    assert_eq!(
        default_card.border,
        helix_dark
            .theme_color(ThemeToken::CardBorder)
            .unwrap_or_else(|| helix_dark.color(Token::ColorBorderSubtle))
    );
    assert_eq!(
        default_card.shadows,
        helix_dark.theme_shadows(ThemeToken::CardShadow)
    );

    let elevated_card = CardSurface::Elevated.resolved(helix_dark);
    assert_eq!(
        elevated_card.shadows,
        helix_dark.shadows(Token::ShadowRaised)
    );
    assert!(elevated_card.border.is_transparent());

    let subtle_card = CardSurface::Subtle.resolved(helix_dark);
    assert_eq!(subtle_card.bg, helix_dark.color(Token::ColorBgSubtle));
    assert!(subtle_card.border.is_transparent());

    let feature_card = CardSurface::Feature.resolved(helix_dark);
    assert_eq!(
        feature_card.fg,
        helix_dark
            .theme_color(ThemeToken::ThemeFeatureFg)
            .unwrap_or_else(|| helix_dark.color(Token::ColorTextDefault))
    );
    assert!(feature_card.gradient.is_some());

    let blueprint = Theme::with_config(
        Design::Blueprint,
        Palette::Blue,
        Scheme::Light,
        Contrast::Standard,
        Direction::Ltr,
    );
    assert_eq!(
        CardSurface::Default.resolved(blueprint).border_style,
        BorderStyle::Dashed
    );
}

struct CardsFixture {
    card_clicks: Rc<Cell<usize>>,
    disabled_card_clicks: Rc<Cell<usize>>,
    nested_btn_clicks: Rc<Cell<usize>>,
    card_focus: FocusHandle,
    disabled_card_focus: FocusHandle,
    nested_btn_focus: FocusHandle,
}

impl Render for CardsFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(interactive_label) = AccessibleName::try_from("Project summary").ok() else {
            return div().into_any_element();
        };
        let Some(disabled_label) = AccessibleName::try_from("Archived project").ok() else {
            return div().into_any_element();
        };
        let Some(static_label) = AccessibleName::try_from("Release notes").ok() else {
            return div().into_any_element();
        };

        let card_clicks = Rc::clone(&self.card_clicks);
        let disabled_card_clicks = Rc::clone(&self.disabled_card_clicks);
        let nested_btn_clicks = Rc::clone(&self.nested_btn_clicks);

        let mut root = div().flex().flex_col();
        for (index, &surface) in CardSurface::ALL.iter().enumerate() {
            root = root.child(
                Card::new(("card-surface", index))
                    .surface(surface)
                    .header(format!("Header {index}"))
                    .body(format!("Body content {index}"))
                    .footer(format!("Footer {index}"))
                    .footer_divided(index % 2 == 1),
            );
        }

        root.child(
            Card::new("card-static-labelled")
                .surface(CardSurface::Elevated)
                .label(static_label)
                .header("v1.0")
                .body("Stable tokens"),
        )
        .child(
            Card::new("card-interactive")
                .surface(CardSurface::Interactive)
                .label(interactive_label)
                .focus_handle(self.card_focus.clone())
                .header("Interactive title")
                .body("Click or activate via keyboard")
                .footer(
                    Button::new("card-footer-btn", "Inspect")
                        .variant(ButtonVariant::Ghost)
                        .focus_handle(self.nested_btn_focus.clone())
                        .on_click(move |_, _, _| {
                            nested_btn_clicks.set(nested_btn_clicks.get() + 1);
                        }),
                )
                .footer_divided(true)
                .on_click(move |_, _, _| card_clicks.set(card_clicks.get() + 1)),
        )
        .child(
            Card::new("card-interactive-disabled")
                .surface(CardSurface::Interactive)
                .label(disabled_label)
                .disabled(true)
                .focus_handle(self.disabled_card_focus.clone())
                .header("Locked card")
                .body("Cannot be activated")
                .on_click(move |_, _, _| {
                    disabled_card_clicks.set(disabled_card_clicks.get() + 1);
                }),
        )
        .into_any_element()
    }
}

#[gpui::test]
fn card_renders_all_surfaces_slots_a11y_and_interactive_behavior(cx: &mut TestAppContext) {
    cx.update(|cx| {
        Theme::install_with(
            cx,
            Theme::with_config(
                Design::Helix,
                Palette::Helix,
                Scheme::Dark,
                Contrast::Standard,
                Direction::Ltr,
            ),
        );
    });

    let card_clicks = Rc::new(Cell::new(0_usize));
    let disabled_card_clicks = Rc::new(Cell::new(0_usize));
    let nested_btn_clicks = Rc::new(Cell::new(0_usize));
    let (card_focus, disabled_card_focus, nested_btn_focus) =
        cx.update(|cx| (cx.focus_handle(), cx.focus_handle(), cx.focus_handle()));

    let (_view, cx) = cx.add_window_view(|_, _| CardsFixture {
        card_clicks: Rc::clone(&card_clicks),
        disabled_card_clicks: Rc::clone(&disabled_card_clicks),
        nested_btn_clicks: Rc::clone(&nested_btn_clicks),
        card_focus: card_focus.clone(),
        disabled_card_focus: disabled_card_focus.clone(),
        nested_btn_focus: nested_btn_focus.clone(),
    });
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    assert!(
        flat.iter()
            .any(|node| node.role == "Region" && node.name.as_deref() == Some("Release notes")),
        "labelled static card should expose Region role: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Button" && node.name.as_deref() == Some("Project summary")),
        "interactive card should expose Button role: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Button" && node.name.as_deref() == Some("Archived project")),
        "disabled interactive card should retain Button role and name: {tree:?}"
    );

    // Every CardSurface slot container is laid out with bounds.
    let surface_selectors = [
        "card-surface-0",
        "card-surface-1",
        "card-surface-2",
        "card-surface-3",
        "card-surface-4",
    ];
    assert_eq!(surface_selectors.len(), CardSurface::ALL.len());
    for id in surface_selectors {
        assert!(cx.debug_bounds(id).is_some(), "missing bounds for {id}");
    }

    // Clicking interactive card header activates the card once.
    let card_header_bounds = cx.debug_bounds("card-interactive-header");
    assert!(card_header_bounds.is_some());
    if let Some(bounds) = card_header_bounds {
        cx.simulate_click(bounds.center(), Modifiers::none());
    }
    cx.run_until_parked();
    assert_eq!(card_clicks.get(), 1);
    assert_eq!(nested_btn_clicks.get(), 0);

    // Clicking nested footer button activates only the button, not the enclosing card.
    let btn_bounds = cx.debug_bounds("card-footer-btn");
    assert!(btn_bounds.is_some());
    if let Some(bounds) = btn_bounds {
        cx.simulate_click(bounds.center(), Modifiers::none());
    }
    cx.run_until_parked();
    assert_eq!(nested_btn_clicks.get(), 1);
    assert_eq!(card_clicks.get(), 1);

    // Pressing Enter on the focused nested footer button activates only the button.
    cx.update(|window, cx| window.focus(&nested_btn_focus, cx));
    cx.run_until_parked();
    press_and_release_key(cx, "enter");
    assert_eq!(nested_btn_clicks.get(), 2);
    assert_eq!(card_clicks.get(), 1);

    // Keyboard Enter & Space on focused interactive card fire once each.
    cx.update(|window, cx| window.focus(&card_focus, cx));
    cx.run_until_parked();
    press_and_release_key(cx, "enter");
    assert_eq!(card_clicks.get(), 2);
    press_and_release_key(cx, "space");
    assert_eq!(card_clicks.get(), 3);

    // Disabled interactive card blocks both click and keyboard activation.
    if let Some(bounds) = cx.debug_bounds("card-interactive-disabled") {
        cx.simulate_click(bounds.center(), Modifiers::none());
    }
    cx.update(|window, cx| window.focus(&disabled_card_focus, cx));
    cx.run_until_parked();
    press_and_release_key(cx, "enter");
    press_and_release_key(cx, "space");
    assert_eq!(disabled_card_clicks.get(), 0);
}

struct BlockedNestedButtonsInCardFixture {
    card_clicks: Rc<Cell<usize>>,
    blocked_clicks: Rc<Cell<usize>>,
    busy_btn_focus: FocusHandle,
    disabled_btn_focus: FocusHandle,
    busy_icon_focus: FocusHandle,
    noop_btn_focus: FocusHandle,
}

impl Render for BlockedNestedButtonsInCardFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(card_label) = AccessibleName::try_from("Deployment card").ok() else {
            return div().into_any_element();
        };
        let Some(disabled_icon_label) = AccessibleName::try_from("Disabled icon").ok() else {
            return div().into_any_element();
        };
        let Some(busy_icon_label) = AccessibleName::try_from("Busy icon").ok() else {
            return div().into_any_element();
        };

        let card_clicks = Rc::clone(&self.card_clicks);
        let b1 = Rc::clone(&self.blocked_clicks);
        let b2 = Rc::clone(&self.blocked_clicks);
        let b3 = Rc::clone(&self.blocked_clicks);
        let b4 = Rc::clone(&self.blocked_clicks);

        Card::new("nested-guard-card")
            .surface(CardSurface::Interactive)
            .label(card_label)
            .header("Deployment")
            .body("Card with disabled, busy, and handler-less footer buttons")
            .footer(
                div()
                    .flex()
                    .flex_row()
                    .child(
                        Button::new("nested-disabled-btn", "Disabled")
                            .disabled(true)
                            .focus_handle(self.disabled_btn_focus.clone())
                            .on_click(move |_, _, _| b1.set(b1.get() + 1)),
                    )
                    .child(
                        Button::new("nested-busy-btn", "Deploying")
                            .busy(true)
                            .focus_handle(self.busy_btn_focus.clone())
                            .on_click(move |_, _, _| b2.set(b2.get() + 1)),
                    )
                    .child(
                        IconButton::new(
                            "nested-disabled-icon",
                            IconName::Close,
                            disabled_icon_label,
                        )
                        .disabled(true)
                        .on_click(move |_, _, _| b3.set(b3.get() + 1)),
                    )
                    .child(
                        IconButton::new("nested-busy-icon", IconName::Refresh, busy_icon_label)
                            .busy(true)
                            .focus_handle(self.busy_icon_focus.clone())
                            .on_click(move |_, _, _| b4.set(b4.get() + 1)),
                    )
                    .child(
                        Button::new("nested-noop-btn", "No handler")
                            .focus_handle(self.noop_btn_focus.clone()),
                    ),
            )
            .on_click(move |_, _, _| card_clicks.set(card_clicks.get() + 1))
            .into_any_element()
    }
}

#[gpui::test]
fn disabled_busy_and_noop_buttons_do_not_leak_pointer_or_key_activation_to_parent_card(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let card_clicks = Rc::new(Cell::new(0_usize));
    let blocked_clicks = Rc::new(Cell::new(0_usize));
    let (busy_btn_focus, disabled_btn_focus, busy_icon_focus, noop_btn_focus) = cx.update(|cx| {
        (
            cx.focus_handle(),
            cx.focus_handle(),
            cx.focus_handle(),
            cx.focus_handle(),
        )
    });

    let (_view, cx) = cx.add_window_view(|_, _| BlockedNestedButtonsInCardFixture {
        card_clicks: Rc::clone(&card_clicks),
        blocked_clicks: Rc::clone(&blocked_clicks),
        busy_btn_focus: busy_btn_focus.clone(),
        disabled_btn_focus: disabled_btn_focus.clone(),
        busy_icon_focus: busy_icon_focus.clone(),
        noop_btn_focus: noop_btn_focus.clone(),
    });
    cx.run_until_parked();

    for selector in [
        "nested-disabled-btn",
        "nested-busy-btn",
        "nested-disabled-icon",
        "nested-busy-icon",
        "nested-noop-btn",
    ] {
        let bounds = cx.debug_bounds(selector);
        assert!(bounds.is_some(), "missing bounds for {selector}");
        if let Some(bounds) = bounds {
            cx.simulate_click(bounds.center(), Modifiers::none());
        }
        cx.run_until_parked();
        assert_eq!(
            card_clicks.get(),
            0,
            "clicking {selector} must not bubble to enclosing interactive Card"
        );
        assert_eq!(
            blocked_clicks.get(),
            0,
            "clicking blocked {selector} must not invoke its own handler"
        );
    }

    for (name, handle) in [
        ("nested-busy-btn", &busy_btn_focus),
        ("nested-disabled-btn", &disabled_btn_focus),
        ("nested-busy-icon", &busy_icon_focus),
        ("nested-noop-btn", &noop_btn_focus),
    ] {
        cx.update(|window, cx| window.focus(handle, cx));
        cx.run_until_parked();
        press_and_release_key(cx, "enter");
        press_and_release_key(cx, "space");
        assert_eq!(
            card_clicks.get(),
            0,
            "Enter/Space on focused {name} must not bubble to enclosing interactive Card"
        );
        assert_eq!(
            blocked_clicks.get(),
            0,
            "Enter/Space on focused {name} must not invoke its own handler"
        );
    }

    // Sanity check: clicking the card's own header still activates the card.
    let header_bounds = cx.debug_bounds("nested-guard-card-header");
    assert!(header_bounds.is_some());
    if let Some(bounds) = header_bounds {
        cx.simulate_click(bounds.center(), Modifiers::none());
    }
    cx.run_until_parked();
    assert_eq!(card_clicks.get(), 1);
}

struct BusyTabOrderFixture {
    clicks: Rc<Cell<usize>>,
}

impl Render for BusyTabOrderFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(icon_label) = AccessibleName::try_from("Syncing status").ok() else {
            return div().into_any_element();
        };
        let c1 = Rc::clone(&self.clicks);
        let c2 = Rc::clone(&self.clicks);
        let c3 = Rc::clone(&self.clicks);

        div()
            .flex()
            .flex_row()
            .child(
                Button::new("tab-busy-btn", "Saving")
                    .busy(true)
                    .on_click(move |_, _, _| c1.set(c1.get() + 1)),
            )
            .child(
                Button::new("tab-disabled-btn", "Unavailable")
                    .disabled(true)
                    .on_click(move |_, _, _| c2.set(c2.get() + 1)),
            )
            .child(
                IconButton::new("tab-busy-icon", IconName::Refresh, icon_label)
                    .busy(true)
                    .on_click(move |_, _, _| c3.set(c3.get() + 1)),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn busy_button_and_icon_button_remain_keyboard_focusable_while_blocking_activation(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let clicks = Rc::new(Cell::new(0_usize));
    let (_view, cx) = cx.add_window_view(|_, _| BusyTabOrderFixture {
        clicks: Rc::clone(&clicks),
    });
    cx.run_until_parked();

    let first_focus = cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    cx.run_until_parked();
    assert!(
        first_focus.is_some(),
        "busy Button without an explicit focus_handle must remain in keyboard tab order"
    );
    press_and_release_key(cx, "enter");
    press_and_release_key(cx, "space");
    assert_eq!(clicks.get(), 0);

    let second_focus = cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    cx.run_until_parked();
    assert!(
        second_focus.is_some() && second_focus != first_focus,
        "busy IconButton without an explicit focus_handle must be a distinct tab stop"
    );
    press_and_release_key(cx, "enter");
    press_and_release_key(cx, "space");
    assert_eq!(clicks.get(), 0);

    // Next tab wraps back to the first busy button because the disabled button is skipped.
    let wrapped_focus = cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    assert_eq!(
        wrapped_focus, first_focus,
        "disabled Button should remain out of tab order while busy controls cycle"
    );
}

// ---- Finding 1: Feature card foreground & Ghost/Subtle propagation ----

struct FeatureCardContrastFixture;

impl Render for FeatureCardContrastFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(icon_label) = AccessibleName::try_from("Card settings").ok() else {
            return div().into_any_element();
        };

        div()
            .flex()
            .flex_col()
            .w(px(480.0))
            .child(
                Text::new("Canvas default text")
                    .id("bare-outside-text")
                    .role(future_css_gpui::components::typography::TextRole::Body),
            )
            .child(Heading::new(
                "bare-outside-heading",
                HeadingLevel::H3,
                "Canvas heading",
            ))
            .child(
                Card::new("feature-contrast-card")
                    .surface(CardSurface::Feature)
                    .header(Heading::new(
                        "feat-heading",
                        HeadingLevel::H2,
                        "Featured plan",
                    ))
                    .body(
                        Container::new().child(
                            Stack::new()
                                .child(Text::new("Feature body").id("feat-body-text"))
                                .child(
                                    Inline::new().child(
                                        Text::new("Feature muted")
                                            .id("feat-muted-text")
                                            .tone(TextTone::Muted),
                                    ),
                                )
                                .child(Text::new("Feature underlined").underline(true))
                                .child(
                                    DescriptionList::new("feat-dl")
                                        .item(DescriptionItem::new("Tier", "Pro")),
                                )
                                .child(
                                    Card::new("nested-default-card")
                                        .surface(CardSurface::Default)
                                        .body(
                                            Text::new("Nested default body")
                                                .id("nested-default-text"),
                                        )
                                        .footer(
                                            Button::new("nested-default-ghost", "Reset")
                                                .variant(ButtonVariant::Ghost),
                                        ),
                                ),
                        ),
                    )
                    .footer(
                        Cluster::new()
                            .child(
                                Button::new("feat-ghost", "Learn more")
                                    .variant(ButtonVariant::Ghost),
                            )
                            .child(
                                Button::new("feat-subtle", "Select").variant(ButtonVariant::Subtle),
                            )
                            .child(
                                IconButton::new("feat-icon-ghost", IconName::Settings, icon_label)
                                    .variant(ButtonVariant::Ghost),
                            ),
                    ),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn feature_card_propagates_surface_ink_and_button_tokens_without_breaking_dark_bare_text(
    cx: &mut TestAppContext,
) {
    let mut tested_light_on_accent_designs = 0_usize;

    for scheme in [Scheme::Light, Scheme::Dark] {
        for &design in Design::ALL {
            let expected_theme = Theme::with_config(
                design,
                Palette::default(),
                scheme,
                Contrast::default(),
                Direction::Ltr,
            );
            let default_fg = expected_theme.color(Token::ColorTextDefault);
            let feature_fg = expected_theme
                .theme_color(ThemeToken::ThemeFeatureFg)
                .unwrap_or(default_fg);

            if scheme == Scheme::Light
                && feature_fg == expected_theme.color(Token::ColorTextOnAccent)
            {
                tested_light_on_accent_designs += 1;
            }

            // Verify every Design preset across both Light and Dark schemes.

            cx.update(|cx| Theme::install_with(cx, expected_theme));
            let (_view, view_cx) = cx.add_window_view(|_, _| FeatureCardContrastFixture);
            view_cx.run_until_parked();

            view_cx.read(|cx| {
                assert_eq!(
                    resolved_text_color(cx, "bare-outside-text"),
                    Some(default_fg),
                    "bare Text on canvas in {design:?} {scheme:?} must keep ColorTextDefault"
                );
                assert_eq!(
                    resolved_text_color(cx, "bare-outside-heading"),
                    Some(default_fg),
                    "bare Heading on canvas in {design:?} {scheme:?} must keep ColorTextDefault"
                );
                assert_eq!(
                    resolved_text_color(cx, "feat-heading"),
                    Some(feature_fg),
                    "Heading inside Feature card in {design:?} {scheme:?}"
                );
                assert_eq!(
                    resolved_text_color(cx, "feat-body-text"),
                    Some(feature_fg),
                    "default Text inside Feature card in {design:?} {scheme:?}"
                );
                assert_eq!(
                    resolved_text_color(cx, "feat-muted-text"),
                    Some(feature_fg),
                    "muted Text inside Feature card in {design:?} {scheme:?}"
                );
                assert_eq!(
                    resolved_text_color(cx, (gpui::ElementId::from("feat-dl"), "term-0")),
                    Some(feature_fg),
                    "DescriptionList term inside Feature card in {design:?} {scheme:?}"
                );
                assert_eq!(
                    resolved_text_color(cx, (gpui::ElementId::from("feat-dl"), "detail-0")),
                    Some(feature_fg),
                    "DescriptionList detail inside Feature card in {design:?} {scheme:?}"
                );
                assert_eq!(
                    resolved_text_color(cx, "feat-ghost"),
                    Some(feature_fg),
                    "Ghost Button inside Feature card in {design:?} {scheme:?}"
                );
                assert_eq!(
                    resolved_text_color(cx, "feat-icon-ghost"),
                    Some(feature_fg),
                    "Ghost IconButton inside Feature card in {design:?} {scheme:?}"
                );
                assert_eq!(
                    resolved_text_color(cx, "feat-subtle"),
                    Some(default_fg),
                    "Subtle Button inside Feature card uses --fc-btn-subtle-fg in {design:?} {scheme:?}"
                );
                assert_eq!(
                    resolved_text_color(cx, "nested-default-text"),
                    Some(default_fg),
                    "nested Default Card resets text ink in {design:?} {scheme:?}"
                );
                assert_eq!(
                    resolved_text_color(cx, "nested-default-ghost"),
                    Some(default_fg),
                    "Ghost Button inside nested Default Card resets ink in {design:?} {scheme:?}"
                );
            });
        }
    }
    assert!(
        tested_light_on_accent_designs >= 10,
        "expected most designs to use ColorTextOnAccent on Light Feature cards, saw {tested_light_on_accent_designs}"
    );
}

fn quad_painted_with_bg(
    view_cx: &mut VisualTestContext,
    bounds: gpui::Bounds<gpui::Pixels>,
    bg: gpui::Hsla,
) -> bool {
    view_cx.update(|window, _| {
        let scaled = bounds.scale(window.scale_factor());
        window
            .painted_quads()
            .iter()
            .any(|q| q.bounds == scaled && q.background == solid_background(bg))
    })
}

#[gpui::test]
fn feature_card_paints_underlines_and_hover_active_button_fills(cx: &mut TestAppContext) {
    let editorial = Theme::with_config(
        Design::Editorial,
        Palette::default(),
        Scheme::Light,
        Contrast::default(),
        Direction::Ltr,
    );
    cx.update(|cx| Theme::install_with(cx, editorial));
    let (_view, paint_cx) = cx.add_window_view(|_, _| FeatureCardContrastFixture);
    paint_cx.run_until_parked();

    let (feature_fg, bg_muted, bg_subtle, subtle_hover, bg_sunken) = paint_cx.read(|cx| {
        let theme = cx.fc_theme();
        (
            theme
                .theme_color(ThemeToken::ThemeFeatureFg)
                .unwrap_or_else(|| theme.color(Token::ColorTextDefault)),
            theme.color(Token::ColorBgMuted),
            theme.color(Token::ColorBgSubtle),
            theme.color(Token::ColorSubtleHoverBg),
            theme.color(Token::ColorBgSunken),
        )
    });

    // Underlined bare Text (constructed with no id before Card::render runs) paints ThemeFeatureFg.
    let underlines = paint_cx.update(|window, _| window.painted_underlines());
    assert!(
        underlines.iter().any(|u| u.color == feature_fg),
        "expected bare underlined Text inside Feature card to paint feature_fg ({feature_fg:?}), got {underlines:?}"
    );

    let subtle_bounds = paint_cx.debug_bounds("feat-subtle");
    let ghost_bounds = paint_cx.debug_bounds("feat-ghost");
    assert!(subtle_bounds.is_some() && ghost_bounds.is_some());

    if let Some(sb) = subtle_bounds {
        assert!(
            quad_painted_with_bg(paint_cx, sb, bg_muted),
            "Subtle button rest fill must match ColorBgMuted"
        );
        paint_cx.simulate_mouse_move(sb.center(), None, Modifiers::none());
        paint_cx.run_until_parked();
        assert!(
            quad_painted_with_bg(paint_cx, sb, subtle_hover),
            "Subtle button hover fill must match ColorSubtleHoverBg"
        );
        paint_cx.simulate_mouse_down(sb.center(), MouseButton::Left, Modifiers::none());
        paint_cx.run_until_parked();
        assert!(
            quad_painted_with_bg(paint_cx, sb, bg_sunken),
            "Subtle button active fill must match ColorBgSunken"
        );
        paint_cx.simulate_mouse_up(sb.center(), MouseButton::Left, Modifiers::none());
        paint_cx.run_until_parked();
    }

    if let Some(gb) = ghost_bounds {
        paint_cx.simulate_mouse_move(gb.center(), None, Modifiers::none());
        paint_cx.run_until_parked();
        assert!(
            quad_painted_with_bg(paint_cx, gb, bg_muted),
            "Ghost button hover fill on Feature card must match ColorBgMuted"
        );
        paint_cx.simulate_mouse_down(gb.center(), MouseButton::Left, Modifiers::none());
        paint_cx.run_until_parked();
        assert!(
            quad_painted_with_bg(paint_cx, gb, bg_subtle),
            "Ghost button active fill on Feature card must match ColorBgSubtle"
        );
        paint_cx.simulate_mouse_up(gb.center(), MouseButton::Left, Modifiers::none());
    }
}

// ---- Finding 2: Custom FocusHandle tab stops & disabled focus exclusion ----

struct CustomFocusTabOrderFixture {
    enabled_btn: FocusHandle,
    disabled_btn: FocusHandle,
    enabled_icon: FocusHandle,
    disabled_icon: FocusHandle,
    enabled_card: FocusHandle,
    disabled_card: FocusHandle,
    disabled_clicks: Rc<Cell<usize>>,
}

impl Render for CustomFocusTabOrderFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(en_icon_label) = AccessibleName::try_from("Enabled icon").ok() else {
            return div().into_any_element();
        };
        let Some(dis_icon_label) = AccessibleName::try_from("Disabled icon").ok() else {
            return div().into_any_element();
        };
        let c1 = Rc::clone(&self.disabled_clicks);
        let c2 = Rc::clone(&self.disabled_clicks);
        let c3 = Rc::clone(&self.disabled_clicks);

        div()
            .flex()
            .flex_col()
            .child(Button::new("cf-en-btn", "Enabled").focus_handle(self.enabled_btn.clone()))
            .child(
                Button::new("cf-dis-btn", "Disabled")
                    .disabled(true)
                    .focus_handle(self.disabled_btn.clone())
                    .on_click(move |_, _, _| c1.set(c1.get() + 1)),
            )
            .child(
                IconButton::new("cf-en-icon", IconName::Check, en_icon_label)
                    .focus_handle(self.enabled_icon.clone()),
            )
            .child(
                IconButton::new("cf-dis-icon", IconName::Close, dis_icon_label)
                    .disabled(true)
                    .focus_handle(self.disabled_icon.clone())
                    .on_click(move |_, _, _| c2.set(c2.get() + 1)),
            )
            .child(
                Card::new("cf-en-card")
                    .surface(CardSurface::Interactive)
                    .header("Enabled card")
                    .focus_handle(self.enabled_card.clone()),
            )
            .child(
                Card::new("cf-dis-card")
                    .surface(CardSurface::Interactive)
                    .header("Disabled card")
                    .disabled(true)
                    .focus_handle(self.disabled_card.clone())
                    .on_click(move |_, _, _| c3.set(c3.get() + 1)),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn custom_focus_handles_are_tabbable_when_enabled_and_unfocusable_when_disabled(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let disabled_clicks = Rc::new(Cell::new(0_usize));
    // Enabled controls receive fresh `cx.focus_handle()` (tab_stop: false by default);
    // disabled controls receive handles explicitly marked `.tab_stop(true)` to prove
    // disabled state suppresses track_focus even when the caller pre-enabled tab_stop.
    let (enabled_btn, disabled_btn, enabled_icon, disabled_icon, enabled_card, disabled_card) = cx
        .update(|cx| {
            (
                cx.focus_handle(),
                cx.focus_handle().tab_stop(true),
                cx.focus_handle(),
                cx.focus_handle().tab_stop(true),
                cx.focus_handle(),
                cx.focus_handle().tab_stop(true),
            )
        });

    let (_view, view_cx) = cx.add_window_view(|_, _| CustomFocusTabOrderFixture {
        enabled_btn: enabled_btn.clone(),
        disabled_btn: disabled_btn.clone(),
        enabled_icon: enabled_icon.clone(),
        disabled_icon: disabled_icon.clone(),
        enabled_card: enabled_card.clone(),
        disabled_card: disabled_card.clone(),
        disabled_clicks: Rc::clone(&disabled_clicks),
    });
    view_cx.run_until_parked();

    let tab1 = view_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    let tab2 = view_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    let tab3 = view_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    let tab4 = view_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });

    assert_eq!(tab1, Some(enabled_btn.clone()));
    assert_eq!(tab2, Some(enabled_icon.clone()));
    assert_eq!(tab3, Some(enabled_card.clone()));
    assert_eq!(
        tab4,
        Some(enabled_btn),
        "disabled controls must be excluded from Tab order even with custom FocusHandles"
    );

    // Clicking a disabled interactive Card with a custom FocusHandle must neither focus nor fire it.
    view_cx.update(Window::blur);
    view_cx.run_until_parked();
    let dis_card_bounds = view_cx.debug_bounds("cf-dis-card");
    assert!(dis_card_bounds.is_some());
    if let Some(bounds) = dis_card_bounds {
        view_cx.simulate_click(bounds.center(), Modifiers::none());
    }
    view_cx.run_until_parked();
    let focused_after_click = view_cx.update(|window, cx| window.focused(cx));
    assert_ne!(focused_after_click, Some(disabled_card));
    assert_eq!(disabled_clicks.get(), 0);

    // Verify AccessKit nodes for disabled controls do not advertise `Focus` action.
    let tree = a11y_snapshot(view_cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);
    for (name, expect_focus) in [
        ("Enabled", true),
        ("Disabled", false),
        ("Enabled icon", true),
        ("Disabled icon", false),
    ] {
        let node = flat
            .iter()
            .find(|n| n.role == "Button" && n.name.as_deref() == Some(name));
        assert!(node.is_some(), "missing Button {name:?} in {tree:?}");
        if let Some(node) = node {
            let has_focus_action = node
                .properties
                .iter()
                .any(|p| p.starts_with("on_action=") && p.contains("Focus"));
            assert_eq!(
                has_focus_action, expect_focus,
                "Button {name:?} AccessKit Focus action mismatch: {node:?}"
            );
        }
    }
}

// ---- Finding 3: Card stop_propagation & disabled interactive Card guards ----

struct NestedCardsFixture {
    wrapper_clicks: Rc<Cell<usize>>,
    outer_clicks: Rc<Cell<usize>>,
    inner_enabled_clicks: Rc<Cell<usize>>,
    inner_disabled_clicks: Rc<Cell<usize>>,
    outer_focus: FocusHandle,
    inner_enabled_focus: FocusHandle,
}

impl Render for NestedCardsFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let wrapper_clicks = Rc::clone(&self.wrapper_clicks);
        let outer_clicks = Rc::clone(&self.outer_clicks);
        let inner_enabled_clicks = Rc::clone(&self.inner_enabled_clicks);
        let inner_disabled_clicks = Rc::clone(&self.inner_disabled_clicks);

        div()
            .id("outer-clickable-div")
            .on_click(move |_, _, _| wrapper_clicks.set(wrapper_clicks.get() + 1))
            .child(
                Card::new("outer-interactive-card")
                    .surface(CardSurface::Interactive)
                    .header("Outer card")
                    .focus_handle(self.outer_focus.clone())
                    .on_click(move |_, _, _| outer_clicks.set(outer_clicks.get() + 1))
                    .body(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                Card::new("inner-enabled-card")
                                    .surface(CardSurface::Interactive)
                                    .header("Inner enabled")
                                    .focus_handle(self.inner_enabled_focus.clone())
                                    .on_click(move |_, _, _| {
                                        inner_enabled_clicks.set(inner_enabled_clicks.get() + 1);
                                    }),
                            )
                            .child(
                                Card::new("inner-disabled-card")
                                    .surface(CardSurface::Interactive)
                                    .header("Inner disabled")
                                    .disabled(true)
                                    .on_click(move |_, _, _| {
                                        inner_disabled_clicks.set(inner_disabled_clicks.get() + 1);
                                    }),
                            ),
                    ),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn nested_interactive_cards_stop_propagation_and_disabled_card_blocks_parent_activation(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let wrapper_clicks = Rc::new(Cell::new(0_usize));
    let outer_clicks = Rc::new(Cell::new(0_usize));
    let inner_enabled_clicks = Rc::new(Cell::new(0_usize));
    let inner_disabled_clicks = Rc::new(Cell::new(0_usize));
    let (outer_focus, inner_enabled_focus) = cx.update(|cx| (cx.focus_handle(), cx.focus_handle()));

    let (_view, view_cx) = cx.add_window_view(|_, _| NestedCardsFixture {
        wrapper_clicks: Rc::clone(&wrapper_clicks),
        outer_clicks: Rc::clone(&outer_clicks),
        inner_enabled_clicks: Rc::clone(&inner_enabled_clicks),
        inner_disabled_clicks: Rc::clone(&inner_disabled_clicks),
        outer_focus: outer_focus.clone(),
        inner_enabled_focus: inner_enabled_focus.clone(),
    });
    view_cx.run_until_parked();

    // Clicking inner enabled card triggers only inner card, stopping before outer card & outer div.
    if let Some(bounds) = view_cx.debug_bounds("inner-enabled-card") {
        view_cx.simulate_click(bounds.center(), Modifiers::none());
    }
    view_cx.run_until_parked();
    assert_eq!(inner_enabled_clicks.get(), 1);
    assert_eq!(outer_clicks.get(), 0);
    assert_eq!(wrapper_clicks.get(), 0);

    // Keyboard activation on inner enabled card also stops before outer card & outer div.
    view_cx.update(|window, cx| window.focus(&inner_enabled_focus, cx));
    view_cx.run_until_parked();
    press_and_release_key(view_cx, "enter");
    press_and_release_key(view_cx, "space");
    assert_eq!(inner_enabled_clicks.get(), 3);
    assert_eq!(outer_clicks.get(), 0);
    assert_eq!(wrapper_clicks.get(), 0);

    // Clicking inner disabled card neither fires itself, bubbles to outer card/div, nor focuses outer card.
    view_cx.update(Window::blur);
    view_cx.run_until_parked();
    if let Some(bounds) = view_cx.debug_bounds("inner-disabled-card") {
        view_cx.simulate_click(bounds.center(), Modifiers::none());
    }
    view_cx.run_until_parked();
    assert_eq!(inner_disabled_clicks.get(), 0);
    assert_eq!(outer_clicks.get(), 0);
    assert_eq!(wrapper_clicks.get(), 0);
    assert_ne!(
        view_cx.update(|window, cx| window.focused(cx)),
        Some(outer_focus),
        "clicking disabled nested card must not focus enclosing interactive card"
    );

    // Clicking the outer card directly triggers outer_clicks once and stops before outer clickable div.
    if let Some(bounds) = view_cx.debug_bounds("outer-interactive-card-header") {
        view_cx.simulate_click(bounds.center(), Modifiers::none());
    }
    view_cx.run_until_parked();
    assert_eq!(outer_clicks.get(), 1);
    assert_eq!(wrapper_clicks.get(), 0);
}

struct CenteredChildCardFixture {
    card: Rc<Cell<usize>>,
    child: Rc<Cell<usize>>,
    disabled_card: Rc<Cell<usize>>,
}

impl Render for CenteredChildCardFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(card_label) = AccessibleName::try_from("Action card").ok() else {
            return div().into_any_element();
        };
        let Some(disabled_label) = AccessibleName::try_from("Disabled action card").ok() else {
            return div().into_any_element();
        };
        let card_clicks = Rc::clone(&self.card);
        let child_clicks = Rc::clone(&self.child);
        let disabled_card_clicks = Rc::clone(&self.disabled_card);

        div()
            .flex()
            .flex_col()
            .w(px(320.0))
            .child(
                Card::new("a11y-card")
                    .surface(CardSurface::Interactive)
                    .label(card_label)
                    .h(px(160.0))
                    .justify_center()
                    .items_center()
                    .on_click(move |_, _, _| card_clicks.set(card_clicks.get() + 1))
                    .child(
                        Button::new("a11y-center-btn", "Inner action")
                            .on_click(move |_, _, _| child_clicks.set(child_clicks.get() + 1)),
                    ),
            )
            .child(
                Card::new("a11y-disabled-card")
                    .surface(CardSurface::Interactive)
                    .label(disabled_label)
                    .disabled(true)
                    .on_click(move |_, _, _| {
                        disabled_card_clicks.set(disabled_card_clicks.get() + 1);
                    }),
            )
            .child(
                Card::new("a11y-noop-card")
                    .surface(CardSurface::Interactive)
                    .header("No handler"),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn interactive_card_a11y_click_routes_directly_without_hitting_centered_child(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let card_clicks = Rc::new(Cell::new(0_usize));
    let child_clicks = Rc::new(Cell::new(0_usize));
    let disabled_card_clicks = Rc::new(Cell::new(0_usize));

    let (_view, view_cx) = cx.add_window_view(|_, _| CenteredChildCardFixture {
        card: Rc::clone(&card_clicks),
        child: Rc::clone(&child_clicks),
        disabled_card: Rc::clone(&disabled_card_clicks),
    });
    let tree = a11y_snapshot(view_cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    let card_bounds = view_cx.debug_bounds("a11y-card");
    let child_bounds = view_cx.debug_bounds("a11y-center-btn");
    assert!(card_bounds.is_some() && child_bounds.is_some());
    let (Some(card_bounds), Some(child_bounds)) = (card_bounds, child_bounds) else {
        return;
    };
    assert!(
        child_bounds.contains(&card_bounds.center()),
        "centered child ({child_bounds:?}) must cover card center ({:?})",
        card_bounds.center()
    );

    // Clicking the card center activates only the child, demonstrating why GPUI's
    // fallback center-point click would hit the wrong control.
    view_cx.simulate_click(card_bounds.center(), Modifiers::none());
    view_cx.run_until_parked();
    assert_eq!(child_clicks.get(), 1);
    assert_eq!(card_clicks.get(), 0);

    // Triggering the card's registered Action::Click invokes ONLY the card.
    let card_fired = view_cx.update(|window, cx| trigger_a11y_click(window, cx, "a11y-card"));
    assert!(card_fired);
    assert_eq!(card_clicks.get(), 1);
    assert_eq!(child_clicks.get(), 1);

    // Triggering the child's registered Action::Click invokes ONLY the child.
    let child_fired =
        view_cx.update(|window, cx| trigger_a11y_click(window, cx, "a11y-center-btn"));
    assert!(child_fired);
    assert_eq!(card_clicks.get(), 1);
    assert_eq!(child_clicks.get(), 2);

    // Disabled and handler-less interactive cards register no Action::Click listener.
    let disabled_fired =
        view_cx.update(|window, cx| trigger_a11y_click(window, cx, "a11y-disabled-card"));
    let noop_fired = view_cx.update(|window, cx| trigger_a11y_click(window, cx, "a11y-noop-card"));
    assert!(!disabled_fired);
    assert!(!noop_fired);
    assert_eq!(disabled_card_clicks.get(), 0);

    let disabled_node = flat
        .iter()
        .find(|n| n.role == "Button" && n.name.as_deref() == Some("Disabled action card"));
    assert!(disabled_node.is_some(), "missing disabled card in {tree:?}");
    if let Some(node) = disabled_node {
        let has_click_action = node
            .properties
            .iter()
            .any(|p| p.starts_with("on_action=") && p.contains("Click"));
        assert!(
            !has_click_action,
            "disabled interactive Card must not advertise AccessKit Click: {node:?}"
        );
    }
}
