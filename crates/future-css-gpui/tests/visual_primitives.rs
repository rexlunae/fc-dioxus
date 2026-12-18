//! Accessibility and rendering tests for Icon, Spinner, Badge, and Avatar primitives.
#![forbid(unsafe_code)]

use future_css_gpui::{
    AccessibleName, Alt, Contrast, Design, Direction, IconName, Palette, Scheme, Theme,
    components::{
        avatar::{Avatar, AvatarGroup, AvatarSize, AvatarStatus, initials},
        badge::{Badge, BadgeTone, Kbd},
        icon::{Icon, IconSize},
        spinner::{ShimmerText, Spinner, SpinnerKind, SpinnerSize, SpinnerTone},
    },
    testing::{A11yNode, a11y_snapshot},
};
use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*, px};

fn flatten_nodes(nodes: &[A11yNode]) -> Vec<&A11yNode> {
    let mut out = Vec::new();
    for node in nodes {
        out.push(node);
        out.extend(flatten_nodes(&node.children));
    }
    out
}

struct SpinnerFixture;

impl Render for SpinnerFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(loading) = AccessibleName::try_from("Loading workspace").ok() else {
            return div().into_any_element();
        };
        let Some(syncing) = AccessibleName::try_from("Syncing index").ok() else {
            return div().into_any_element();
        };
        let mut root = div()
            .flex()
            .flex_col()
            .child(Spinner::new("spinner-main", loading).size(SpinnerSize::Lg))
            .child(
                Spinner::new("spinner-orbit", syncing)
                    .kind(SpinnerKind::Orbit)
                    .size(SpinnerSize::Sm)
                    .tone(SpinnerTone::Muted),
            )
            .child(Spinner::decorative("spinner-deco").kind(SpinnerKind::Dots))
            .child(ShimmerText::new("Running tests").id("shimmer-status"));

        for (index, &kind) in SpinnerKind::ALL.iter().enumerate() {
            root = root.child(
                Spinner::decorative(("spinner-kind", index))
                    .kind(kind)
                    .tone(SpinnerTone::Current),
            );
        }
        for (index, &size) in SpinnerSize::ALL.iter().enumerate() {
            root = root.child(Spinner::decorative(("spinner-size", index)).size(size));
        }

        root.into_any_element()
    }
}

#[gpui::test]
fn spinner_exposes_progress_indicator_role_and_required_name(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, cx) = cx.add_window_view(|_, _| SpinnerFixture);
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    let indicators: Vec<_> = flat
        .iter()
        .filter(|node| node.role == "ProgressIndicator")
        .map(|node| node.name.as_deref())
        .collect();
    assert_eq!(
        indicators,
        vec![Some("Loading workspace"), Some("Syncing index")],
        "expected only named spinners to expose ProgressIndicator: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Label" && node.name.as_deref() == Some("Running tests")),
        "ShimmerText with id should expose its label: {tree:?}"
    );
}

struct IconFixture;

impl Render for IconFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(warning_label) = AccessibleName::try_from("Connection warning").ok() else {
            return div().into_any_element();
        };
        let Some(discarded_label) = AccessibleName::try_from("Should be cleared").ok() else {
            return div().into_any_element();
        };

        div()
            .flex()
            .flex_row()
            .child(
                Icon::new("icon-meaningful", IconName::Warning)
                    .size(IconSize::Lg)
                    .label(warning_label),
            )
            .child(Icon::new("icon-default-deco", IconName::Check).size(IconSize::Md))
            .child(
                Icon::new("icon-explicit-deco", IconName::ArrowEnd)
                    .size(IconSize::Sm)
                    .label(discarded_label)
                    .decorative(),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn icon_exposes_image_role_only_when_labelled(cx: &mut TestAppContext) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        cx.update(|cx| {
            Theme::install_with(
                cx,
                Theme::with_config(
                    Design::default(),
                    Palette::default(),
                    Scheme::Light,
                    Contrast::default(),
                    direction,
                ),
            );
        });
        let (_view, cx) = cx.add_window_view(|_, _| IconFixture);
        let tree = a11y_snapshot(cx).unwrap_or_default();
        let flat = flatten_nodes(&tree);

        let images: Vec<_> = flat
            .iter()
            .filter(|node| node.role == "Image")
            .map(|node| node.name.as_deref())
            .collect();
        assert_eq!(
            images,
            vec![Some("Connection warning")],
            "decorative icons must not announce unlabeled images in {direction:?}: {tree:?}"
        );
    }
}

struct AvatarFixture;

impl Render for AvatarFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(ada_name) = AccessibleName::try_from("Ada Lovelace").ok() else {
            return div().into_any_element();
        };
        let Some(grace_name) = AccessibleName::try_from("Grace Hopper").ok() else {
            return div().into_any_element();
        };
        let Some(reviewers_label) = AccessibleName::try_from("Reviewers").ok() else {
            return div().into_any_element();
        };

        let mut root = div()
            .flex()
            .flex_col()
            .child(
                Avatar::new("avatar-ada", Alt::Text(ada_name))
                    .initials("AL")
                    .size(AvatarSize::Lg)
                    .status(AvatarStatus::Online),
            )
            .child(
                Avatar::new("avatar-deco", Alt::Decorative)
                    .initials("BG")
                    .size(AvatarSize::Sm)
                    .status(AvatarStatus::Busy)
                    .square(true)
                    .neutral(true),
            )
            .child(
                AvatarGroup::new("avatar-group")
                    .label(reviewers_label)
                    .size(AvatarSize::Md)
                    .overflow(3)
                    .child(
                        Avatar::new("group-grace", Alt::Text(grace_name))
                            .status(AvatarStatus::Away),
                    )
                    .child(
                        Avatar::new("group-deco", Alt::Decorative)
                            .initials("KT")
                            .status(AvatarStatus::Offline),
                    ),
            );

        for (index, &size) in AvatarSize::ALL.iter().enumerate() {
            root = root.child(
                Avatar::new(("avatar-size", index), Alt::Decorative)
                    .initials("AB")
                    .size(size),
            );
        }

        root.into_any_element()
    }
}

#[gpui::test]
fn avatar_exposes_image_role_for_alt_text_and_omits_decorative(cx: &mut TestAppContext) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        cx.update(|cx| {
            Theme::install_with(
                cx,
                Theme::with_config(
                    Design::default(),
                    Palette::default(),
                    Scheme::Dark,
                    Contrast::default(),
                    direction,
                ),
            );
        });
        let (_view, cx) = cx.add_window_view(|_, _| AvatarFixture);
        let tree = a11y_snapshot(cx).unwrap_or_default();
        let flat = flatten_nodes(&tree);

        let images: Vec<_> = flat
            .iter()
            .filter(|node| node.role == "Image")
            .map(|node| node.name.as_deref())
            .collect();
        assert_eq!(
            images,
            vec![Some("Ada Lovelace"), Some("Grace Hopper")],
            "Alt::Decorative avatars and overflow count must omit image announcement in {direction:?}: {tree:?}"
        );

        let groups: Vec<_> = flat
            .iter()
            .filter(|node| node.role == "Group")
            .map(|node| node.name.as_deref())
            .collect();
        assert_eq!(
            groups,
            vec![Some("Reviewers")],
            "AvatarGroup with label should expose Group role in {direction:?}: {tree:?}"
        );
    }
}

struct AvatarGroupRtlBoundsFixture;

impl Render for AvatarGroupRtlBoundsFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(first_name) = AccessibleName::try_from("First Person").ok() else {
            return div().into_any_element();
        };
        let Some(second_name) = AccessibleName::try_from("Second Person").ok() else {
            return div().into_any_element();
        };
        AvatarGroup::new("rtl-group")
            .size(AvatarSize::Md)
            .child(Avatar::new("ag-first", Alt::Text(first_name)))
            .child(Avatar::new("ag-second", Alt::Text(second_name)))
            .into_any_element()
    }
}

#[gpui::test]
fn avatar_group_overlaps_in_reading_direction_for_ltr_and_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, ltr_cx) = cx.add_window_view(|_, _| AvatarGroupRtlBoundsFixture);
    ltr_cx.run_until_parked();
    let ltr_first = ltr_cx.debug_bounds("ag-first");
    let ltr_second = ltr_cx.debug_bounds("ag-second");
    assert!(
        ltr_first.map(|b| b.origin.x) < ltr_second.map(|b| b.origin.x),
        "LTR AvatarGroup places first avatar left of second: {ltr_first:?} vs {ltr_second:?}"
    );
    assert!(
        ltr_first
            .is_some_and(|a| ltr_second.is_some_and(|b| b.origin.x < a.origin.x + a.size.width)),
        "LTR AvatarGroup second avatar overlaps first: {ltr_first:?} vs {ltr_second:?}"
    );

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| AvatarGroupRtlBoundsFixture);
    rtl_cx.run_until_parked();
    let rtl_first = rtl_cx.debug_bounds("ag-first");
    let rtl_second = rtl_cx.debug_bounds("ag-second");
    assert!(
        rtl_first.map(|b| b.origin.x) > rtl_second.map(|b| b.origin.x),
        "RTL AvatarGroup places first avatar right of second: {rtl_first:?} vs {rtl_second:?}"
    );
    assert!(
        rtl_second
            .is_some_and(|b| rtl_first.is_some_and(|a| a.origin.x < b.origin.x + b.size.width)),
        "RTL AvatarGroup first avatar overlaps second: {rtl_first:?} vs {rtl_second:?}"
    );
}

#[test]
fn avatar_initials_handles_ascii_and_unicode_safely() {
    assert_eq!(initials("Ada Lovelace", 2), "AL");
    assert_eq!(initials("Ada Lovelace", 1), "A");
    assert_eq!(initials("Cher", 2), "C");
    assert_eq!(initials("  ", 2), "");
    assert_eq!(initials("Élodie Østergaard", 2), "ÉØ");
}

struct BadgeFixture;

impl Render for BadgeFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div().flex().flex_row();
        for (index, &tone) in BadgeTone::ALL.iter().enumerate() {
            let label = format!("Tone {index}");
            root = root.child(
                Badge::new(("badge-tone", index), label)
                    .tone(tone)
                    .dot(index % 2 == 0)
                    .subtle(index % 3 != 0),
            );
        }
        root.child(
            Badge::new("badge-outline-square", "Draft")
                .tone(BadgeTone::Info)
                .outline(true)
                .square(true),
        )
        .child(
            Badge::new("badge-count", "42")
                .tone(BadgeTone::Accent)
                .count(true),
        )
        .child(Badge::new("badge-clipped", "Long category name").clipped(true))
        .child(Kbd::new("kbd-enter", "Enter"))
    }
}

#[gpui::test]
fn badge_renders_all_tones_with_accessible_labels(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, cx) = cx.add_window_view(|_, _| BadgeFixture);
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    let labels: Vec<&str> = flat
        .iter()
        .filter(|node| node.role == "Label")
        .filter_map(|node| node.name.as_deref())
        .collect();

    for index in 0..BadgeTone::ALL.len() {
        let expected = format!("Tone {index}");
        assert!(
            labels.contains(&expected.as_str()),
            "missing badge label {expected:?} in {labels:?}"
        );
    }
    assert!(labels.contains(&"Draft"));
    assert!(labels.contains(&"42"));
    assert!(labels.contains(&"Long category name"));
    assert!(labels.contains(&"Enter"));
}

#[test]
fn badge_solid_outline_uses_readable_accent_text_token() {
    let theme = Theme::new(Scheme::Light);
    assert_eq!(
        BadgeTone::Solid.outline_color(theme),
        theme.color(future_css_gpui::Token::ColorAccentText)
    );
}

#[test]
fn badge_tone_subtle_solid_and_outline_are_order_independent() {
    let theme = Theme::new(Scheme::Light);

    // `.tone(Danger).solid(true)` and `.solid(true).tone(Danger)` both yield solid Danger.
    let tone_then_solid = Badge::new("b1", "Err")
        .tone(BadgeTone::Danger)
        .solid(true)
        .resolved_colors(theme);
    let solid_then_tone = Badge::new("b2", "Err")
        .solid(true)
        .tone(BadgeTone::Danger)
        .resolved_colors(theme);
    let subtle_false = Badge::new("b3", "Err")
        .tone(BadgeTone::Danger)
        .subtle(false)
        .resolved_colors(theme);
    assert_eq!(tone_then_solid, solid_then_tone);
    assert_eq!(tone_then_solid, subtle_false);
    assert_eq!(
        tone_then_solid.0,
        theme.color(future_css_gpui::Token::ColorDangerBg)
    );
    assert_eq!(
        tone_then_solid.1,
        theme.color(future_css_gpui::Token::ColorTextOnDanger)
    );

    // `.solid(false)` restores subtle tint without clobbering `tone`.
    let subtle_danger = Badge::new("b4", "Err")
        .tone(BadgeTone::Danger)
        .subtle(false)
        .solid(false)
        .resolved_colors(theme);
    assert_eq!(
        subtle_danger.0,
        theme.color(future_css_gpui::Token::ColorDangerBgSubtle)
    );
    assert_eq!(
        subtle_danger.1,
        theme.color(future_css_gpui::Token::ColorDangerText)
    );

    // `.tone(Solid)` uses the checked solid accent pair regardless of `.subtle(...)`,
    // and `.outline(true)` stays order-independent with `.tone(Solid)`.
    let tone_solid = Badge::new("b5", "New")
        .tone(BadgeTone::Solid)
        .resolved_colors(theme);
    assert_eq!(
        tone_solid.0,
        theme.color(future_css_gpui::Token::ColorAccentBg)
    );
    assert_eq!(
        tone_solid.1,
        theme.color(future_css_gpui::Token::ColorTextOnAccent)
    );
    assert_eq!(
        Badge::new("b6", "New")
            .tone(BadgeTone::Solid)
            .outline(true)
            .resolved_colors(theme),
        Badge::new("b7", "New")
            .outline(true)
            .tone(BadgeTone::Solid)
            .resolved_colors(theme),
    );
}

#[gpui::test]
fn spinner_slows_to_triple_duration_and_continues_animating_under_reduced_motion(
    cx: &mut TestAppContext,
) {
    let theme = Theme::new(Scheme::Light);
    for &kind in SpinnerKind::ALL {
        let normal = kind.cycle_duration(theme, false);
        let reduced = kind.cycle_duration(theme, true);
        assert_eq!(
            reduced,
            normal * 3,
            "reduced-motion duration for {kind:?} must be 3x normal ({normal:?})"
        );
    }

    cx.update(|cx| {
        Theme::install(cx, Scheme::Light);
        cx.set_reduce_motion(true);
    });
    let (_view, cx) = cx.add_window_view(|_, _| SpinnerFixture);
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);
    let indicators: Vec<_> = flat
        .iter()
        .filter(|node| node.role == "ProgressIndicator")
        .map(|node| node.name.as_deref())
        .collect();
    assert_eq!(
        indicators,
        vec![Some("Loading workspace"), Some("Syncing index")]
    );

    // Spinner stays alive (schedules animation frames) under reduced motion rather than freezing.
    cx.background_executor
        .advance_clock(std::time::Duration::from_millis(500));
    let scheduled = cx.update(Window::simulate_next_frame);
    assert!(
        scheduled > 0,
        "spinner must keep requesting frames under reduced motion instead of freezing"
    );
    cx.run_until_parked();
}

struct AvatarStatusRtlFixture;

impl Render for AvatarStatusRtlFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Avatar::new("status-av", Alt::Decorative)
            .initials("AL")
            .size(AvatarSize::Lg)
            .status(AvatarStatus::Online)
    }
}

#[gpui::test]
fn avatar_status_dot_mirrors_inline_end_between_ltr_and_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, ltr_cx) = cx.add_window_view(|_, _| AvatarStatusRtlFixture);
    ltr_cx.run_until_parked();
    let ltr_av = ltr_cx.debug_bounds("status-av");
    let ltr_dot = ltr_cx.debug_bounds("status-av-status");

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| AvatarStatusRtlFixture);
    rtl_cx.run_until_parked();
    let rtl_av = rtl_cx.debug_bounds("status-av");
    let rtl_dot = rtl_cx.debug_bounds("status-av-status");

    assert!(
        ltr_av.is_some_and(|av| ltr_dot.is_some_and(|dot| dot.origin.x > av.origin.x)),
        "LTR status dot sits at right (inline-end) edge: {ltr_av:?} vs {ltr_dot:?}"
    );
    assert!(
        rtl_av.is_some_and(|av| rtl_dot.is_some_and(|dot| dot.origin.x == av.origin.x)),
        "RTL status dot sits at left (inline-end) edge: {rtl_av:?} vs {rtl_dot:?}"
    );
}

// ---- Finding 6: AvatarGroup border ring does not inflate layout or cancel Xs overlap ----

struct AvatarGroupSizesOverlapFixture;

impl Render for AvatarGroupSizesOverlapFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(p1) = AccessibleName::try_from("Alice").ok() else {
            return div().into_any_element();
        };
        let Some(p2) = AccessibleName::try_from("Bob").ok() else {
            return div().into_any_element();
        };
        let Some(p3) = AccessibleName::try_from("Carol").ok() else {
            return div().into_any_element();
        };
        let Some(p4) = AccessibleName::try_from("Dave").ok() else {
            return div().into_any_element();
        };

        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                AvatarGroup::new("xs-group")
                    .size(AvatarSize::Xs)
                    .child(Avatar::new("xs-first", Alt::Text(p1)).size(AvatarSize::Xs))
                    .child(Avatar::new("xs-second", Alt::Text(p2)).size(AvatarSize::Xs)),
            )
            .child(
                AvatarGroup::new("md-group")
                    .size(AvatarSize::Md)
                    .child(Avatar::new("md-first", Alt::Text(p3)).size(AvatarSize::Md))
                    .child(Avatar::new("md-second", Alt::Text(p4)).size(AvatarSize::Md)),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn avatar_group_preserves_slot_dimensions_and_twenty_percent_overlap_across_sizes_ltr_and_rtl(
    cx: &mut TestAppContext,
) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        cx.update(|cx| Theme::install(cx, Scheme::Light));
        cx.update(|cx| Theme::set_direction(cx, direction));
        let (_view, view_cx) = cx.add_window_view(|_, _| AvatarGroupSizesOverlapFixture);
        view_cx.run_until_parked();

        // Xs is 1.25rem = 20px, 20% overlap = 4px (group height remains 20px, no border inflation).
        let xs_group = view_cx.debug_bounds("xs-group");
        let xs_first = view_cx.debug_bounds("xs-first");
        let xs_second = view_cx.debug_bounds("xs-second");
        assert!(xs_group.is_some() && xs_first.is_some() && xs_second.is_some());
        if let (Some(group), Some(first), Some(second)) = (xs_group, xs_first, xs_second) {
            assert_eq!(
                first.size.width,
                px(20.0),
                "Xs first width must stay 20px in {direction:?}"
            );
            assert_eq!(
                group.size.height,
                px(20.0),
                "Xs group height must stay 20px without border expansion in {direction:?}: {group:?}"
            );
            let overlap = if direction == Direction::Ltr {
                first.origin.x + first.size.width - second.origin.x
            } else {
                second.origin.x + second.size.width - first.origin.x
            };
            assert!(
                (overlap - px(4.0)).abs() < px(0.25),
                "Xs overlap must remain 20% (4px) in {direction:?}, got {overlap:?}"
            );
        }

        // Md is 2rem = 32px, 20% overlap = 6.4px.
        let md_first = view_cx.debug_bounds("md-first");
        let md_second = view_cx.debug_bounds("md-second");
        assert!(md_first.is_some() && md_second.is_some());
        if let (Some(first), Some(second)) = (md_first, md_second) {
            let overlap = if direction == Direction::Ltr {
                first.origin.x + first.size.width - second.origin.x
            } else {
                second.origin.x + second.size.width - first.origin.x
            };
            assert!(
                (overlap - px(6.4)).abs() < px(0.25),
                "Md overlap must remain 20% (6.4px) in {direction:?}, got {overlap:?}"
            );
        }
    }
}
