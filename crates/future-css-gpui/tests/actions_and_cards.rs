//! Interaction, accessibility, and theme-token tests for `Button`, `IconButton`, and `Card`.
#![forbid(unsafe_code)]

use fc_tokens::BorderStyle;
use future_css_gpui::{
    AccessibleName, Contrast, Design, Direction, IconName, Palette, Scheme, Theme, ThemeToken,
    Token,
    components::{
        button::{Button, ButtonSize, ButtonVariant, IconButton},
        card::{Card, CardSurface},
    },
    testing::{A11yNode, a11y_snapshot},
};
use gpui::{
    Context, FocusHandle, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render,
    TestAppContext, VisualTestContext, Window, div, prelude::*,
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
