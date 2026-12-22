//! Accessibility, interaction, RTL, and token tests for `Alert`, `EmptyState`,
//! `Loading`, `Skeleton`, `Progress`, `ProgressRing`, and `Metric`.
#![forbid(unsafe_code)]

use future_css_gpui::{
    AccessibleName, Direction, HeadingLevel, IconName, Lifecycle, Scheme, Theme, Token,
    components::{
        alert::{Alert, AlertIcon, AlertTone},
        button::{Button, ButtonVariant},
        empty_state::EmptyState,
        loading::{Loading, Progress, ProgressRing, RingSize, Skeleton, SkeletonShape},
        metric::{Metric, MetricTrend},
    },
    testing::{A11yNode, a11y_snapshot, resolved_text_color},
};
use gpui::{
    Context, FocusHandle, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render,
    TestAppContext, VisualTestContext, Window, div, prelude::*, px,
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

struct AlertFixture {
    dismiss_clicks: Rc<Cell<usize>>,
    dismiss_focus: FocusHandle,
}

impl Render for AlertFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let dismiss_clicks = Rc::clone(&self.dismiss_clicks);
        let dismiss_label = AccessibleName::try_from("Dismiss save error").ok();

        let mut danger = Alert::new("alert-danger", "Save failed")
            .tone(AlertTone::Danger)
            .body("The server rejected the changes.")
            .dismiss_focus_handle(self.dismiss_focus.clone())
            .on_dismiss(move |_, _, _| dismiss_clicks.set(dismiss_clicks.get() + 1));
        if let Some(label) = dismiss_label {
            danger = danger.dismiss_label(label);
        }

        div()
            .flex()
            .flex_col()
            .w(px(520.0))
            .child(danger)
            .child(
                Alert::new("alert-warning", "Quota nearly used")
                    .tone(AlertTone::Warning)
                    .body("You have 3 requests remaining today."),
            )
            .child(
                Alert::new("alert-info", "Sync complete")
                    .tone(AlertTone::Info)
                    .body("All files are up to date."),
            )
            .child(
                Alert::new("alert-success", "Deployment live")
                    .tone(AlertTone::Success)
                    .icon(AlertIcon::Custom(IconName::Check)),
            )
            .child(
                Alert::new("alert-neutral", "Maintenance window")
                    .tone(AlertTone::Neutral)
                    .icon(AlertIcon::None)
                    .banner(true)
                    .actions(
                        Button::new("alert-learn-more", "Details").variant(ButtonVariant::Ghost),
                    ),
            )
    }
}

#[gpui::test]
fn alert_exposes_alert_vs_status_roles_and_dismiss_fires_on_click_and_key(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let dismiss_clicks = Rc::new(Cell::new(0_usize));
    let dismiss_focus = cx.update(|cx| cx.focus_handle());

    let (_view, cx) = cx.add_window_view(|_, _| AlertFixture {
        dismiss_clicks: Rc::clone(&dismiss_clicks),
        dismiss_focus: dismiss_focus.clone(),
    });
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    assert!(
        flat.iter()
            .any(|node| node.role == "Alert" && node.name.as_deref() == Some("Save failed")),
        "Danger alert must expose Role::Alert: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Alert" && node.name.as_deref() == Some("Quota nearly used")),
        "Warning alert must expose Role::Alert: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Status" && node.name.as_deref() == Some("Sync complete")),
        "Info alert must expose Role::Status: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Status" && node.name.as_deref() == Some("Deployment live")),
        "Success alert must expose Role::Status: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Status" && node.name.as_deref() == Some("Maintenance window")),
        "Neutral alert must expose Role::Status: {tree:?}"
    );
    assert!(
        flat.iter().any(
            |node| node.role == "Button" && node.name.as_deref() == Some("Dismiss save error")
        ),
        "Alert dismiss control must expose Role::Button with accessible label: {tree:?}"
    );

    let dismiss_bounds = cx.debug_bounds("alert-danger-dismiss");
    assert!(dismiss_bounds.is_some(), "missing dismiss button bounds");
    if let Some(bounds) = dismiss_bounds {
        cx.simulate_click(bounds.center(), Modifiers::none());
    }
    cx.run_until_parked();
    assert_eq!(dismiss_clicks.get(), 1);

    cx.update(|window, cx| window.focus(&dismiss_focus, cx));
    cx.run_until_parked();
    press_and_release_key(cx, "enter");
    assert_eq!(dismiss_clicks.get(), 2);
    press_and_release_key(cx, "space");
    assert_eq!(dismiss_clicks.get(), 3);
}

struct AlertRtlFixture;

impl Render for AlertRtlFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(480.0)).child(
            Alert::new("rtl-alert", "RTL check")
                .tone(AlertTone::Warning)
                .body("Logical edges mirror in RTL.")
                .on_dismiss(|_, _, _| {}),
        )
    }
}

#[gpui::test]
fn alert_mirrors_accent_stripe_and_dismiss_control_in_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, ltr_cx) = cx.add_window_view(|_, _| AlertRtlFixture);
    ltr_cx.run_until_parked();
    let ltr_edge = ltr_cx.debug_bounds("rtl-alert-edge");
    let ltr_dismiss = ltr_cx.debug_bounds("rtl-alert-dismiss");
    assert!(
        ltr_edge.is_some_and(|edge| ltr_dismiss.is_some_and(|btn| edge.origin.x < btn.origin.x)),
        "LTR accent stripe sits on the left of dismiss button: {ltr_edge:?} vs {ltr_dismiss:?}"
    );

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| AlertRtlFixture);
    rtl_cx.run_until_parked();
    let rtl_edge = rtl_cx.debug_bounds("rtl-alert-edge");
    let rtl_dismiss = rtl_cx.debug_bounds("rtl-alert-dismiss");
    assert!(
        rtl_edge.is_some_and(|edge| rtl_dismiss.is_some_and(|btn| edge.origin.x > btn.origin.x)),
        "RTL accent stripe sits on the right of dismiss button: {rtl_edge:?} vs {rtl_dismiss:?}"
    );
}

#[test]
fn alert_tone_palettes_resolve_from_theme_tokens() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let theme = Theme::new(scheme);
        let danger = AlertTone::Danger.palette(theme);
        assert_eq!(danger.fg, theme.color(Token::ColorDangerText));
        assert_eq!(danger.bg, theme.color(Token::ColorDangerBgSubtle));
        assert_eq!(danger.edge, theme.color(Token::ColorDangerBorder));

        let info = AlertTone::Info.palette(theme);
        assert_eq!(info.fg, theme.color(Token::ColorInfoText));
        assert_eq!(info.bg, theme.color(Token::ColorInfoBgSubtle));
        assert_eq!(info.edge, theme.color(Token::ColorInfoBorder));
    }
}

struct LoadingAndProgressFixture;

impl Render for LoadingAndProgressFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(loading_label) = AccessibleName::try_from("Loading messages").ok() else {
            return div().into_any_element();
        };
        let Some(det_label) = AccessibleName::try_from("Upload progress").ok() else {
            return div().into_any_element();
        };
        let Some(unit_label) = AccessibleName::try_from("Index ratio").ok() else {
            return div().into_any_element();
        };
        let Some(indet_label) = AccessibleName::try_from("Preparing build").ok() else {
            return div().into_any_element();
        };
        let Some(nan_label) = AccessibleName::try_from("Unknown progress").ok() else {
            return div().into_any_element();
        };
        let Some(ring_label) = AccessibleName::try_from("Context usage").ok() else {
            return div().into_any_element();
        };

        div()
            .flex()
            .flex_col()
            .w(px(400.0))
            .child(
                Loading::new("loading-region", loading_label)
                    .child(Skeleton::new("sk-default").shape(SkeletonShape::Default))
                    .child(Skeleton::new("sk-text").shape(SkeletonShape::Text))
                    .child(
                        Skeleton::new("sk-text-last")
                            .shape(SkeletonShape::Text)
                            .last_line(true),
                    )
                    .child(Skeleton::new("sk-circle").shape(SkeletonShape::Circle))
                    .child(Skeleton::new("sk-block").shape(SkeletonShape::Block)),
            )
            .child(Progress::new("progress-det", det_label).value(Some(42.0)))
            .child(
                Progress::new("progress-unit", unit_label)
                    .min(0.0)
                    .max(1.0)
                    .value(Some(0.75))
                    .small(true),
            )
            .child(Progress::new("progress-indet", indet_label).value(None))
            .child(Progress::new("progress-nan", nan_label).value(Some(f32::NAN)))
            .child(
                ProgressRing::new("progress-ring", ring_label, 65.0)
                    .size(RingSize::Lg)
                    .show_label(true),
            )
            .into_any_element()
    }
}

fn find_progress<'a>(flat: &'a [&'a A11yNode], name: &str) -> Option<&'a A11yNode> {
    flat.iter()
        .copied()
        .find(|node| node.role == "ProgressIndicator" && node.name.as_deref() == Some(name))
}

fn has_prop(node: &A11yNode, key: &str, expected: &[&str]) -> bool {
    expected.iter().any(|val| {
        node.properties
            .iter()
            .any(|prop| prop == &format!("{key}={val}"))
    })
}

#[gpui::test]
fn progress_exposes_numeric_value_when_determinate_and_omits_when_indeterminate(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, cx) = cx.add_window_view(|_, _| LoadingAndProgressFixture);
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    assert!(
        flat.iter()
            .any(|node| node.role == "Group" && node.name.as_deref() == Some("Loading messages")),
        "Loading container must expose Group role with accessible name: {tree:?}"
    );

    let det = find_progress(&flat, "Upload progress");
    assert!(det.is_some(), "missing determinate Progress: {tree:?}");
    if let Some(det) = det {
        assert!(has_prop(det, "numeric_value", &["42.0", "42"]), "{det:?}");
        assert!(has_prop(det, "min_numeric_value", &["0.0", "0"]), "{det:?}");
        assert!(
            has_prop(det, "max_numeric_value", &["100.0", "100"]),
            "{det:?}"
        );
    }

    let unit = find_progress(&flat, "Index ratio");
    assert!(unit.is_some(), "missing custom-range Progress: {tree:?}");
    if let Some(unit) = unit {
        assert!(has_prop(unit, "numeric_value", &["0.75"]), "{unit:?}");
        assert!(
            has_prop(unit, "max_numeric_value", &["1.0", "1"]),
            "{unit:?}"
        );
    }

    for indeterminate_name in ["Preparing build", "Unknown progress"] {
        let indet = find_progress(&flat, indeterminate_name);
        assert!(indet.is_some(), "missing {indeterminate_name}: {tree:?}");
        if let Some(indet) = indet {
            assert!(
                !indet
                    .properties
                    .iter()
                    .any(|p| p.starts_with("numeric_value=")),
                "indeterminate Progress {indeterminate_name} must not expose numeric_value: {indet:?}"
            );
        }
    }

    let ring = find_progress(&flat, "Context usage");
    assert!(ring.is_some(), "missing ProgressRing: {tree:?}");
    if let Some(ring) = ring {
        assert!(has_prop(ring, "numeric_value", &["65.0", "65"]), "{ring:?}");
    }

    for selector in [
        "sk-default",
        "sk-text",
        "sk-text-last",
        "sk-circle",
        "sk-block",
    ] {
        assert!(
            cx.debug_bounds(selector).is_some(),
            "missing layout bounds for skeleton {selector}"
        );
    }
}

struct EmptyStateAndMetricFixture {
    empty_action_clicks: Rc<Cell<usize>>,
    metric_action_clicks: Rc<Cell<usize>>,
}

impl Render for EmptyStateAndMetricFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let empty_clicks = Rc::clone(&self.empty_action_clicks);
        let metric_clicks = Rc::clone(&self.metric_action_clicks);

        div()
            .flex()
            .flex_col()
            .w(px(560.0))
            .child(
                EmptyState::new("empty-search", "No results found")
                    .heading_level(HeadingLevel::H2)
                    .description("Try a shorter search term or clear filters.")
                    .icon(IconName::Search)
                    .action(
                        Button::new("empty-clear-btn", "Clear search")
                            .variant(ButtonVariant::Primary)
                            .on_click(move |_, _, _| empty_clicks.set(empty_clicks.get() + 1)),
                    ),
            )
            .child(
                EmptyState::new("empty-error", "Could not load conversations")
                    .description("Check your connection and retry.")
                    .icon(IconName::Error)
                    .compact(true)
                    .error(true)
                    .announce(true),
            )
            .child(
                Metric::new("metric-latency", "Median latency", "142 ms")
                    .delta("-12%", MetricTrend::Up)
                    .meta("Last 24 hours")
                    .state(Lifecycle::Running)
                    .action(
                        Button::new("metric-inspect-btn", "Inspect")
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_, _, _| metric_clicks.set(metric_clicks.get() + 1)),
                    ),
            )
            .child(
                Metric::new("metric-errors", "Failed jobs", "7")
                    .delta("+3", MetricTrend::Down)
                    .meta("Since midnight")
                    .state(Lifecycle::Error)
                    .region(true),
            )
            .child(
                Metric::new("metric-steady", "Queue depth", "0")
                    .delta("0%", MetricTrend::Neutral)
                    .state(Lifecycle::Complete),
            )
            .child(Metric::new("metric-aborted", "Cancelled runs", "2").state(Lifecycle::Aborted))
    }
}

#[gpui::test]
fn empty_state_and_metric_render_titles_descriptions_values_and_actions(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let empty_clicks = Rc::new(Cell::new(0_usize));
    let metric_clicks = Rc::new(Cell::new(0_usize));

    let (_view, cx) = cx.add_window_view(|_, _| EmptyStateAndMetricFixture {
        empty_action_clicks: Rc::clone(&empty_clicks),
        metric_action_clicks: Rc::clone(&metric_clicks),
    });
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    assert!(
        flat.iter()
            .any(|node| node.role == "Heading" && node.name.as_deref() == Some("No results found")),
        "EmptyState must expose its heading: {tree:?}"
    );
    assert!(
        flat.iter().any(|node| {
            node.role == "Label"
                && node.name.as_deref() == Some("Try a shorter search term or clear filters.")
        }),
        "EmptyState must expose its description: {tree:?}"
    );
    assert!(
        flat.iter().any(|node| node.role == "Alert"
            && node.name.as_deref() == Some("Could not load conversations")),
        "Announced error EmptyState must expose Alert role: {tree:?}"
    );
    assert!(
        !flat.iter().any(|node| node.role == "Image"),
        "EmptyState decorative icons must stay out of the a11y tree: {tree:?}"
    );

    assert!(
        flat.iter()
            .any(|node| node.role == "Article" && node.name.as_deref() == Some("Median latency")),
        "Default Metric must expose Article role with its label: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Region" && node.name.as_deref() == Some("Failed jobs")),
        "Region Metric must expose Region role with its label: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Label" && node.name.as_deref() == Some("142 ms")),
        "Metric must expose its value: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Label" && node.name.as_deref() == Some("-12%")),
        "Metric must expose its delta: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Label" && node.name.as_deref() == Some("Last 24 hours")),
        "Metric must expose its meta text: {tree:?}"
    );

    if let Some(bounds) = cx.debug_bounds("empty-clear-btn") {
        cx.simulate_click(bounds.center(), Modifiers::none());
    }
    if let Some(bounds) = cx.debug_bounds("metric-inspect-btn") {
        cx.simulate_click(bounds.center(), Modifiers::none());
    }
    cx.run_until_parked();
    assert_eq!(empty_clicks.get(), 1);
    assert_eq!(metric_clicks.get(), 1);
}

struct MetricRtlFixture;

impl Render for MetricRtlFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(360.0)).child(
            Metric::new("rtl-metric", "Error rate", "4.2%")
                .delta("+1.1%", MetricTrend::Down)
                .state(Lifecycle::Error),
        )
    }
}

#[gpui::test]
fn metric_mirrors_state_stripe_and_value_delta_row_in_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, ltr_cx) = cx.add_window_view(|_, _| MetricRtlFixture);
    ltr_cx.run_until_parked();
    let ltr_edge = ltr_cx.debug_bounds("rtl-metric-edge");
    let ltr_value = ltr_cx.debug_bounds("rtl-metric-value");
    let ltr_delta = ltr_cx.debug_bounds("rtl-metric-delta");
    assert!(
        ltr_edge.is_some_and(|edge| ltr_delta.is_some_and(|d| edge.origin.x < d.origin.x)),
        "LTR metric stripe sits left of delta: {ltr_edge:?} vs {ltr_delta:?}"
    );
    assert!(
        ltr_value.is_some_and(|val| ltr_delta.is_some_and(|d| val.origin.x < d.origin.x)),
        "LTR metric value sits left of delta: {ltr_value:?} vs {ltr_delta:?}"
    );

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| MetricRtlFixture);
    rtl_cx.run_until_parked();
    let rtl_edge = rtl_cx.debug_bounds("rtl-metric-edge");
    let rtl_value = rtl_cx.debug_bounds("rtl-metric-value");
    let rtl_delta = rtl_cx.debug_bounds("rtl-metric-delta");
    assert!(
        rtl_edge.is_some_and(|edge| rtl_delta.is_some_and(|d| edge.origin.x > d.origin.x)),
        "RTL metric stripe sits right of delta: {rtl_edge:?} vs {rtl_delta:?}"
    );
    assert!(
        rtl_value.is_some_and(|val| rtl_delta.is_some_and(|d| val.origin.x > d.origin.x)),
        "RTL metric value sits right of delta: {rtl_value:?} vs {rtl_delta:?}"
    );
}

#[gpui::test]
fn skeleton_and_indeterminate_progress_render_under_reduced_motion_and_rtl(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        Theme::install(cx, Scheme::Dark);
        Theme::set_direction(cx, Direction::Rtl);
        cx.set_reduce_motion(true);
    });
    let (_view, cx) = cx.add_window_view(|_, _| LoadingAndProgressFixture);
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    assert!(
        flat.iter().any(|node| node.role == "ProgressIndicator"
            && node.name.as_deref() == Some("Preparing build")),
        "reduced-motion indeterminate Progress should still expose ProgressIndicator: {tree:?}"
    );
    assert!(
        cx.debug_bounds("sk-block").is_some(),
        "reduced-motion Skeleton should render with layout bounds"
    );
}

// ---- Finding 8: Skeleton::last_line(true) aligns to inline-start in RTL ----

struct SkeletonRtlFixture;

impl Render for SkeletonRtlFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(loading_label) = AccessibleName::try_from("Loading summary").ok() else {
            return div().into_any_element();
        };
        div()
            .w(px(200.0))
            .child(
                Loading::new("rtl-loading", loading_label)
                    .child(Skeleton::new("sk-line-full").shape(SkeletonShape::Text))
                    .child(
                        Skeleton::new("sk-line-last")
                            .shape(SkeletonShape::Text)
                            .last_line(true),
                    ),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn skeleton_last_line_aligns_to_inline_start_in_ltr_and_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_ltr_v, ltr_cx) = cx.add_window_view(|_, _| SkeletonRtlFixture);
    ltr_cx.run_until_parked();
    let ltr_full = ltr_cx.debug_bounds("sk-line-full");
    let ltr_last = ltr_cx.debug_bounds("sk-line-last");
    assert!(ltr_full.is_some() && ltr_last.is_some());
    if let (Some(full), Some(last)) = (ltr_full, ltr_last) {
        assert_eq!(
            last.origin.x, full.origin.x,
            "LTR last line starts at left edge: {last:?} vs {full:?}"
        );
        assert!(last.size.width < full.size.width);
    }

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_rtl_v, rtl_cx) = cx.add_window_view(|_, _| SkeletonRtlFixture);
    rtl_cx.run_until_parked();
    let rtl_full = rtl_cx.debug_bounds("sk-line-full");
    let rtl_last = rtl_cx.debug_bounds("sk-line-last");
    assert!(rtl_full.is_some() && rtl_last.is_some());
    if let (Some(full), Some(last)) = (rtl_full, rtl_last) {
        assert!(
            last.origin.x > full.origin.x,
            "RTL last line must be inset from the left edge: {last:?} vs {full:?}"
        );
        let full_right = full.origin.x + full.size.width;
        let last_right = last.origin.x + last.size.width;
        assert!(
            (full_right - last_right).abs() < px(0.5),
            "RTL last line must align to right (inline-start) edge: full={full:?} last={last:?}"
        );
    }
}

// ---- Findings 1 & 2 (part): Alert Ghost ink propagation & dismiss FocusHandle tabbing ----

struct AlertFocusAndSurfaceFixture {
    dismiss_focus: FocusHandle,
}

impl Render for AlertFocusAndSurfaceFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Alert::new("alert-surface-test", "Save failed")
            .tone(AlertTone::Danger)
            .actions(Button::new("alert-action-ghost", "Retry").variant(ButtonVariant::Ghost))
            .dismiss_focus_handle(self.dismiss_focus.clone())
            .on_dismiss(|_, _, _| {})
    }
}

#[gpui::test]
fn alert_propagates_surface_ink_to_ghost_actions_and_keeps_custom_dismiss_tabbable(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let dismiss_focus = cx.update(|cx| cx.focus_handle());
    let (_view, view_cx) = cx.add_window_view(|_, _| AlertFocusAndSurfaceFixture {
        dismiss_focus: dismiss_focus.clone(),
    });
    view_cx.run_until_parked();

    let danger_fg = AlertTone::Danger.palette(Theme::new(Scheme::Light)).fg;
    view_cx.read(|cx| {
        assert_eq!(
            resolved_text_color(cx, "alert-action-ghost"),
            Some(danger_fg),
            "Ghost button inside Danger Alert must inherit alert palette fg"
        );
    });

    // Tab 1 hits Retry action button, Tab 2 reaches Alert dismiss button with raw FocusHandle.
    let first = view_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    let second = view_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    assert!(first.is_some());
    assert_eq!(second, Some(dismiss_focus));
}
