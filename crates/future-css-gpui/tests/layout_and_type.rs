//! Layout, typography, utilities, and RTL divider tests.
#![forbid(unsafe_code)]

use future_css_gpui::{
    AccessibleName, ActiveTheme, Clipped, Contrast, Design, Direction, HeadingLevel, Orientation,
    Palette, Scheme, Theme,
    components::{
        Divider, DividerInset,
        layout::{
            Center, Clamp, ClampLines, Cluster, ClusterAlign, ClusterGap, ClusterJustify,
            Container, ContainerWidth, Cover, Frame, FrameRatio, GridAuto, GridAutoGap,
            GridAutoMin, Inline, ScrollX, SidebarLayout, Stack, StackGap, SurfaceBox,
        },
        typography::{Heading, Prose, Text, TextAlign, TextRole, TextTone},
        utilities::{Surface, Truncate, Utility, VisuallyHidden, apply_utilities},
    },
    testing::a11y_snapshot,
};
use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*, px};

struct HeadingFixture;

impl Render for HeadingFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(Heading::new("h1", HeadingLevel::H1, "Workspace"))
            .child(
                Heading::new("h2", HeadingLevel::H2, "Settings")
                    .role(TextRole::Title)
                    .tone(TextTone::Muted),
            )
            .child(Heading::new("h3", HeadingLevel::H3, "Section"))
            .child(Heading::new("h4", HeadingLevel::H4, "Subsection"))
            .child(Heading::new("h5", HeadingLevel::H5, "Group"))
            .child(Heading::new("h6", HeadingLevel::H6, "Footnote"))
    }
}

#[gpui::test]
fn heading_exposes_heading_role_level_and_name(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, cx) = cx.add_window_view(|_, _| HeadingFixture);
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let summary: Vec<_> = tree
        .iter()
        .map(|node| {
            (
                node.role.as_str(),
                node.name.as_deref(),
                node.properties.clone(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("Heading", Some("Workspace"), vec!["level=1".to_owned()]),
            ("Heading", Some("Settings"), vec!["level=2".to_owned()]),
            ("Heading", Some("Section"), vec!["level=3".to_owned()]),
            ("Heading", Some("Subsection"), vec!["level=4".to_owned()]),
            ("Heading", Some("Group"), vec!["level=5".to_owned()]),
            ("Heading", Some("Footnote"), vec!["level=6".to_owned()]),
        ]
    );
}

fn build_typography_prose() -> Prose {
    let mut prose = Prose::new();
    for &role in TextRole::ALL {
        prose = prose.child(Text::new("Role sample").role(role));
    }
    for &tone in TextTone::ALL {
        prose = prose.child(Text::new("Tone sample").tone(tone));
    }
    prose.child(
        Text::new("Aligned end")
            .align(TextAlign::End)
            .italic(true)
            .underline(true)
            .mono(true),
    )
}

fn build_grid_surfaces() -> GridAuto {
    let mut grid = GridAuto::new().gap(GridAutoGap::S4).min(GridAutoMin::Dense);
    for &surface in Surface::ALL {
        grid = grid.child(SurfaceBox::new().surface(surface).child("Surface"));
    }
    grid
}

struct FullSurfaceFixture;

impl Render for FullSurfaceFixture {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.fc_theme();
        let scroll_label = AccessibleName::try_from("Quick filters").ok();
        let mut root = Stack::new().gap(StackGap::S4).w(px(640.0));

        root = root
            .child(
                Cluster::new()
                    .gap(ClusterGap::S2)
                    .justify(ClusterJustify::Start)
                    .align(ClusterAlign::Center)
                    .child(
                        div()
                            .debug_selector(|| "cluster-first".to_owned())
                            .w(px(40.0))
                            .h(px(20.0))
                            .child("First"),
                    )
                    .child(
                        div()
                            .debug_selector(|| "cluster-second".to_owned())
                            .w(px(40.0))
                            .h(px(20.0))
                            .child("Second"),
                    ),
            )
            .child(
                Inline::new()
                    .gap(ClusterGap::S2)
                    .child(Text::new("Inline A").role(TextRole::Body))
                    .child(Text::new("Inline B").role(TextRole::Code)),
            )
            .child(build_grid_surfaces())
            .child(
                SidebarLayout::new()
                    .sidebar(
                        div()
                            .debug_selector(|| "sidebar-col".to_owned())
                            .child(Text::new("Sidebar").role(TextRole::Overline)),
                    )
                    .main(
                        div()
                            .debug_selector(|| "main-col".to_owned())
                            .child(build_typography_prose()),
                    ),
            )
            .child(
                Container::new()
                    .width(ContainerWidth::Narrow)
                    .child(Center::new().child(Text::new("Centered"))),
            )
            .child(
                Cover::new()
                    .top(Text::new("Top"))
                    .center(Text::new("Center"))
                    .bottom(Text::new("Bottom"))
                    .h(px(120.0)),
            )
            .child(
                Frame::new()
                    .ratio(FrameRatio::Landscape)
                    .w(px(160.0))
                    .child(Text::new("Media")),
            )
            .child(VisuallyHidden::new("Screen reader hint").id("sr-hint"))
            .child(
                Truncate::clipped(Clipped::chars("0123456789abcdef", 8))
                    .id("trunc-id")
                    .w(px(120.0)),
            )
            .child(
                Clamp::new("Multi-line summary text")
                    .lines(ClampLines::Three)
                    .w(px(120.0)),
            )
            .child(apply_utilities(
                div().child("Utility surface"),
                &[Utility::P4, Utility::BgSubtle, Utility::TextStart],
                theme,
            ));

        if let Some(label) = scroll_label {
            root = root.child(
                ScrollX::new("filter-strip", label)
                    .hide_scrollbar(true)
                    .child(
                        div()
                            .debug_selector(|| "scroll-chip-1".to_owned())
                            .w(px(60.0))
                            .h(px(24.0))
                            .child(Text::new("Chip 1")),
                    )
                    .child(
                        div()
                            .debug_selector(|| "scroll-chip-2".to_owned())
                            .w(px(60.0))
                            .h(px(24.0))
                            .child(Text::new("Chip 2")),
                    ),
            );
        }

        root
    }
}

#[gpui::test]
fn layout_typography_and_utilities_render_in_ltr_and_rtl(cx: &mut TestAppContext) {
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
        let (_view, cx) = cx.add_window_view(|_, _| FullSurfaceFixture);
        let tree = a11y_snapshot(cx).unwrap_or_default();

        assert!(
            tree.iter()
                .any(|n| n.role == "Label" && n.name.as_deref() == Some("Screen reader hint")),
            "VisuallyHidden should expose its accessible label in {direction:?}: {tree:?}"
        );
        assert!(
            tree.iter()
                .any(|n| n.role == "Label" && n.name.as_deref() == Some("0123456789abcdef")),
            "Truncate should expose the full unclipped value in {direction:?}: {tree:?}"
        );
        assert!(
            tree.iter()
                .any(|n| n.role == "Region" && n.name.as_deref() == Some("Quick filters")),
            "ScrollX should expose a named Region in {direction:?}: {tree:?}"
        );

        let first_x = cx.debug_bounds("cluster-first").map(|b| b.origin.x);
        let second_x = cx.debug_bounds("cluster-second").map(|b| b.origin.x);
        let side_x = cx.debug_bounds("sidebar-col").map(|b| b.origin.x);
        let main_x = cx.debug_bounds("main-col").map(|b| b.origin.x);
        let chip_1 = cx.debug_bounds("scroll-chip-1");
        let chip_2 = cx.debug_bounds("scroll-chip-2");
        assert_eq!(
            chip_1.map(|b| b.origin.y),
            chip_2.map(|b| b.origin.y),
            "ScrollX children must sit on the same row in {direction:?}"
        );
        if direction == Direction::Ltr {
            assert!(first_x < second_x, "LTR cluster puts first left of second");
            assert!(side_x < main_x, "LTR sidebar sits left of main");
            assert!(
                chip_1.map(|b| b.origin.x) < chip_2.map(|b| b.origin.x),
                "LTR ScrollX places first chip left of second"
            );
        } else {
            assert!(first_x > second_x, "RTL cluster puts first right of second");
            assert!(side_x > main_x, "RTL sidebar sits right of main");
            assert!(
                chip_1.map(|b| b.origin.x) > chip_2.map(|b| b.origin.x),
                "RTL ScrollX places first chip right of second"
            );
            assert!(
                chip_2.is_some_and(|b| b.origin.x > px(300.0)),
                "RTL ScrollX packs non-overflowing chips toward the right edge: {chip_2:?}"
            );
        }
    }
}

struct RtlDividerFixture;

impl Render for RtlDividerFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(200.0))
            .flex()
            .flex_col()
            .child(Divider::new("rtl-inset").inset(DividerInset::Inset))
            .child(Divider::new("rtl-middle").inset(DividerInset::Middle))
            .child(Divider::new("rtl-vertical").orientation(Orientation::Vertical))
    }
}

#[gpui::test]
fn divider_inset_mirrors_margin_between_ltr_and_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, ltr_cx) = cx.add_window_view(|_, _| RtlDividerFixture);
    ltr_cx.run_until_parked();
    let ltr_bounds = ltr_cx.debug_bounds("rtl-inset");
    let ltr_middle = ltr_cx.debug_bounds("rtl-middle");

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| RtlDividerFixture);
    rtl_cx.run_until_parked();
    let rtl_bounds = rtl_cx.debug_bounds("rtl-inset");
    let rtl_middle = rtl_cx.debug_bounds("rtl-middle");

    assert_eq!(ltr_bounds.map(|b| b.origin.x), Some(px(48.0)));
    assert_eq!(ltr_bounds.map(|b| b.size.width), Some(px(152.0)));
    assert_eq!(rtl_bounds.map(|b| b.origin.x), Some(px(0.0)));
    assert_eq!(rtl_bounds.map(|b| b.size.width), Some(px(152.0)));
    assert_eq!(ltr_middle.map(|b| b.origin.x), Some(px(16.0)));
    assert_eq!(rtl_middle.map(|b| b.origin.x), Some(px(16.0)));
}

struct GridColsRtlFixture;

impl Render for GridColsRtlFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        GridAuto::new()
            .columns(3)
            .w(px(300.0))
            .child(
                div()
                    .debug_selector(|| "g-0".to_owned())
                    .h(px(20.0))
                    .child("0"),
            )
            .child(
                div()
                    .debug_selector(|| "g-1".to_owned())
                    .h(px(20.0))
                    .child("1"),
            )
            .child(
                div()
                    .debug_selector(|| "g-2".to_owned())
                    .h(px(20.0))
                    .child("2"),
            )
            .child(
                div()
                    .debug_selector(|| "g-3".to_owned())
                    .h(px(20.0))
                    .child("3"),
            )
    }
}

#[gpui::test]
fn grid_auto_columns_mirrors_rows_right_to_left_without_swapping_rows(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, ltr_cx) = cx.add_window_view(|_, _| GridColsRtlFixture);
    ltr_cx.run_until_parked();
    let ltr_0 = ltr_cx.debug_bounds("g-0");
    let ltr_2 = ltr_cx.debug_bounds("g-2");
    let ltr_3 = ltr_cx.debug_bounds("g-3");
    assert!(ltr_0.map(|b| b.origin.x) < ltr_2.map(|b| b.origin.x));
    assert!(ltr_0.map(|b| b.origin.y) < ltr_3.map(|b| b.origin.y));

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| GridColsRtlFixture);
    rtl_cx.run_until_parked();
    let rtl_0 = rtl_cx.debug_bounds("g-0");
    let rtl_2 = rtl_cx.debug_bounds("g-2");
    let rtl_3 = rtl_cx.debug_bounds("g-3");
    // Item 0 sits top-right, item 2 sits top-left, item 3 sits on row 2 (below item 0).
    assert!(rtl_0.map(|b| b.origin.x) > rtl_2.map(|b| b.origin.x));
    assert!(rtl_0.map(|b| b.origin.y) < rtl_3.map(|b| b.origin.y));
    assert_eq!(rtl_0.map(|b| b.origin.x), rtl_3.map(|b| b.origin.x));
}

struct ScrollXOverflowFixture;

impl Render for ScrollXOverflowFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(label) = AccessibleName::try_from("Overflow strip").ok() else {
            return div().into_any_element();
        };
        ScrollX::new("overflow-strip", label)
            .w(px(200.0))
            .child(
                div()
                    .debug_selector(|| "ox-1".to_owned())
                    .w(px(100.0))
                    .h(px(24.0))
                    .child("One"),
            )
            .child(
                div()
                    .debug_selector(|| "ox-2".to_owned())
                    .w(px(100.0))
                    .h(px(24.0))
                    .child("Two"),
            )
            .child(
                div()
                    .debug_selector(|| "ox-3".to_owned())
                    .w(px(100.0))
                    .h(px(24.0))
                    .child("Three"),
            )
            .into_any_element()
    }
}

#[gpui::test]
fn scroll_x_overflow_stays_on_single_row_and_keeps_rtl_bounds_non_negative(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, ltr_cx) = cx.add_window_view(|_, _| ScrollXOverflowFixture);
    ltr_cx.run_until_parked();
    let ltr_1 = ltr_cx.debug_bounds("ox-1");
    let ltr_2 = ltr_cx.debug_bounds("ox-2");
    let ltr_3 = ltr_cx.debug_bounds("ox-3");
    assert_eq!(ltr_1.map(|b| b.origin.y), ltr_2.map(|b| b.origin.y));
    assert_eq!(ltr_2.map(|b| b.origin.y), ltr_3.map(|b| b.origin.y));
    assert_eq!(ltr_1.map(|b| b.origin.x), Some(px(0.0)));
    assert_eq!(ltr_2.map(|b| b.origin.x), Some(px(100.0)));
    assert_eq!(ltr_3.map(|b| b.origin.x), Some(px(200.0)));

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| ScrollXOverflowFixture);
    rtl_cx.run_until_parked();
    let rtl_1 = rtl_cx.debug_bounds("ox-1");
    let rtl_2 = rtl_cx.debug_bounds("ox-2");
    let rtl_3 = rtl_cx.debug_bounds("ox-3");
    assert_eq!(rtl_1.map(|b| b.origin.y), rtl_2.map(|b| b.origin.y));
    assert_eq!(rtl_2.map(|b| b.origin.y), rtl_3.map(|b| b.origin.y));
    assert_eq!(rtl_3.map(|b| b.origin.x), Some(px(0.0)));
    assert_eq!(rtl_2.map(|b| b.origin.x), Some(px(100.0)));
    assert_eq!(rtl_1.map(|b| b.origin.x), Some(px(200.0)));
}

struct TruncatedFlexRowFixture;

impl Render for TruncatedFlexRowFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .w(px(120.0))
                    .flex()
                    .flex_row()
                    .child(
                        Text::new("VeryLongUnbreakableTextLabelThatMustShrinkInsideAFlexRow")
                            .id("trunc-text")
                            .truncate(true),
                    )
                    .child(
                        div()
                            .debug_selector(|| "trunc-text-sibling".to_owned())
                            .w(px(40.0))
                            .h(px(16.0))
                            .flex_shrink_0(),
                    ),
            )
            .child(
                div()
                    .w(px(120.0))
                    .flex()
                    .flex_row()
                    .child(
                        Text::new("VeryLongUnbreakableClampedTextThatMustShrinkInsideAFlexRow")
                            .id("clamp-text")
                            .line_clamp(2),
                    )
                    .child(
                        div()
                            .debug_selector(|| "clamp-text-sibling".to_owned())
                            .w(px(40.0))
                            .h(px(16.0))
                            .flex_shrink_0(),
                    ),
            )
            .child(
                div()
                    .w(px(120.0))
                    .flex()
                    .flex_row()
                    .child(
                        Heading::new(
                            "trunc-heading",
                            HeadingLevel::H3,
                            "VeryLongUnbreakableHeadingTitleThatMustShrinkInsideAFlexRow",
                        )
                        .truncate(true),
                    )
                    .child(
                        div()
                            .debug_selector(|| "trunc-heading-sibling".to_owned())
                            .w(px(40.0))
                            .h(px(16.0))
                            .flex_shrink_0(),
                    ),
            )
    }
}

#[gpui::test]
fn truncated_text_and_heading_shrink_inside_constrained_flex_row(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (_view, cx) = cx.add_window_view(|_, _| TruncatedFlexRowFixture);
    cx.run_until_parked();

    let trunc_text_w = cx.debug_bounds("trunc-text").map(|b| b.size.width);
    let clamp_text_w = cx.debug_bounds("clamp-text").map(|b| b.size.width);
    let trunc_heading_w = cx.debug_bounds("trunc-heading").map(|b| b.size.width);
    let trunc_text_sib_x = cx.debug_bounds("trunc-text-sibling").map(|b| b.origin.x);
    let clamp_text_sib_x = cx.debug_bounds("clamp-text-sibling").map(|b| b.origin.x);
    let trunc_heading_sib_x = cx.debug_bounds("trunc-heading-sibling").map(|b| b.origin.x);

    assert!(
        trunc_text_w.is_some_and(|w| w <= px(80.0)),
        "truncated Text width {trunc_text_w:?} exceeded 80px remaining in 120px flex row"
    );
    assert!(
        clamp_text_w.is_some_and(|w| w <= px(80.0)),
        "clamped Text width {clamp_text_w:?} exceeded 80px remaining in 120px flex row"
    );
    assert!(
        trunc_heading_w.is_some_and(|w| w <= px(80.0)),
        "truncated Heading width {trunc_heading_w:?} exceeded 80px remaining in 120px flex row"
    );
    assert_eq!(trunc_text_sib_x, Some(px(80.0)));
    assert_eq!(clamp_text_sib_x, Some(px(80.0)));
    assert_eq!(trunc_heading_sib_x, Some(px(80.0)));
}

// ---- Finding 4: SidebarLayout::sidebar_end narrow wrap and wide LTR/RTL ----

struct SidebarEndFixture {
    width: gpui::Pixels,
    sidebar_end: bool,
}

impl Render for SidebarEndFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(self.width).child(
            SidebarLayout::new()
                .sidebar_end(self.sidebar_end)
                .sidebar_basis(gpui::AbsoluteLength::Pixels(px(240.0)))
                .sidebar(
                    div()
                        .debug_selector(|| "sb-side".to_owned())
                        .h(px(30.0))
                        .child("Sidebar"),
                )
                .main(
                    div()
                        .debug_selector(|| "sb-main".to_owned())
                        .h(px(40.0))
                        .child("Main content area"),
                ),
        )
    }
}

#[gpui::test]
fn sidebar_layout_sidebar_end_places_main_first_on_narrow_wrap_and_mirrors_wide(
    cx: &mut TestAppContext,
) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        cx.update(|cx| Theme::install(cx, Scheme::Light));
        cx.update(|cx| Theme::set_direction(cx, direction));

        // Wide viewport (640px > 240px sidebar basis): both columns share row 1.
        let (_wide_end_v, wide_end) = cx.add_window_view(|_, _| SidebarEndFixture {
            width: px(640.0),
            sidebar_end: true,
        });
        wide_end.run_until_parked();
        let side = wide_end.debug_bounds("sb-side");
        let main = wide_end.debug_bounds("sb-main");
        assert!(side.is_some() && main.is_some());
        if let (Some(side), Some(main)) = (side, main) {
            assert_eq!(
                side.origin.y, main.origin.y,
                "wide sidebar_end(true) should sit side-by-side in {direction:?}: {side:?} vs {main:?}"
            );
            if direction == Direction::Ltr {
                assert!(
                    main.origin.x < side.origin.x,
                    "LTR wide sidebar_end(true) places main left of sidebar: {main:?} vs {side:?}"
                );
            } else {
                assert!(
                    main.origin.x > side.origin.x,
                    "RTL wide sidebar_end(true) places main right of sidebar: {main:?} vs {side:?}"
                );
            }
        }

        // Narrow viewport (180px < 240px sidebar basis): sidebar_end(true) must keep main on top.
        let (_narrow_end_v, narrow_end) = cx.add_window_view(|_, _| SidebarEndFixture {
            width: px(180.0),
            sidebar_end: true,
        });
        narrow_end.run_until_parked();
        let side = narrow_end.debug_bounds("sb-side");
        let main = narrow_end.debug_bounds("sb-main");
        assert!(side.is_some() && main.is_some());
        if let (Some(side), Some(main)) = (side, main) {
            assert!(
                main.origin.y < side.origin.y,
                "narrow wrap with sidebar_end(true) must keep main above sidebar in {direction:?}: {main:?} vs {side:?}"
            );
        }

        // Control: narrow wrap with sidebar_end(false) places sidebar on top.
        let (_narrow_start_v, narrow_start) = cx.add_window_view(|_, _| SidebarEndFixture {
            width: px(180.0),
            sidebar_end: false,
        });
        narrow_start.run_until_parked();
        let side = narrow_start.debug_bounds("sb-side");
        let main = narrow_start.debug_bounds("sb-main");
        assert!(side.is_some() && main.is_some());
        if let (Some(side), Some(main)) = (side, main) {
            assert!(
                side.origin.y < main.origin.y,
                "narrow wrap with sidebar_end(false) places sidebar above main in {direction:?}: {side:?} vs {main:?}"
            );
        }
    }
}

// ---- Finding 5: Clamp and RTL GridAuto::columns min_w(0) shrinking ----

struct ClampAndGridShrinkFixture;

impl Render for ClampAndGridShrinkFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .w(px(120.0))
                    .flex()
                    .flex_row()
                    .child(
                        Clamp::new(
                            "VeryLongUnbreakableStringInsideClampComponentThatMustShrinkInFlexRow",
                        )
                        .id("clamp-comp")
                        .lines(ClampLines::Two),
                    )
                    .child(
                        div()
                            .debug_selector(|| "clamp-comp-sibling".to_owned())
                            .w(px(40.0))
                            .h(px(16.0))
                            .flex_shrink_0(),
                    ),
            )
            .child(
                GridAuto::new()
                    .columns(2)
                    .gap(GridAutoGap::S0)
                    .w(px(200.0))
                    .child(
                        Text::new(
                            "VeryLongUnbreakableTokenInsideGridCellThatShouldNotExpandColumnWidth",
                        )
                        .id("grid-shrink-0")
                        .truncate(true),
                    )
                    .child(
                        div()
                            .debug_selector(|| "grid-shrink-1".to_owned())
                            .h(px(20.0))
                            .child("Col 2"),
                    ),
            )
    }
}

#[gpui::test]
fn clamp_and_grid_auto_columns_shrink_without_overflow_in_ltr_and_rtl(cx: &mut TestAppContext) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        cx.update(|cx| Theme::install(cx, Scheme::Light));
        cx.update(|cx| Theme::set_direction(cx, direction));
        let (_view, view_cx) = cx.add_window_view(|_, _| ClampAndGridShrinkFixture);
        view_cx.run_until_parked();

        let clamp_sibling = view_cx.debug_bounds("clamp-comp-sibling");
        assert!(clamp_sibling.is_some());
        if let Some(sib) = clamp_sibling {
            assert_eq!(
                sib.origin.x,
                px(80.0),
                "Clamp sibling must sit at x=80 inside 120px row in {direction:?}: {sib:?}"
            );
        }

        let col0 = view_cx.debug_bounds("grid-shrink-0");
        let col1 = view_cx.debug_bounds("grid-shrink-1");
        assert!(col0.is_some() && col1.is_some());
        if let (Some(c0), Some(c1)) = (col0, col1) {
            assert!(
                c0.size.width <= px(100.0),
                "GridAuto::columns(2) cell 0 must shrink to <= 100px in {direction:?}: {c0:?}"
            );
            assert!(
                c1.size.width <= px(100.0),
                "GridAuto::columns(2) cell 1 must stay <= 100px in {direction:?}: {c1:?}"
            );
        }
    }
}
