//! Accessibility, interaction, RTL, highlighting, and clipboard tests for
//! `DescriptionList`, `Citation`, `CitationList`, `Code`, and `CodeBlock`.
#![forbid(unsafe_code)]

use future_css_gpui::{
    AccessibleName, Direction, IconName, Scheme, Theme, Token,
    components::{
        citation::{Citation, CitationList},
        code::{Code, CodeBlock, SyntaxRole, highlight_runs},
        description_list::{DescriptionItem, DescriptionLayout, DescriptionList},
    },
    testing::{A11yNode, a11y_snapshot},
};
use gpui::{
    Context, FocusHandle, FontStyle, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    Render, ScrollHandle, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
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

struct DescriptionListFixture {
    layout: DescriptionLayout,
}

impl Render for DescriptionListFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = DescriptionList::new("run-meta")
            .layout(self.layout)
            .divided(true)
            .item(DescriptionItem::new("Model", "Large, extended thinking"))
            .item(DescriptionItem::new("Duration", "14.2 s").numeric(true))
            .item(DescriptionItem::new("Owner", "Runtime team"));
        if let Ok(label) = AccessibleName::try_from("Run metadata") {
            list = list.accessible_label(label);
        }

        div().w(px(520.0)).child(list)
    }
}

#[gpui::test]
fn description_list_exposes_terms_and_details_in_a11y_and_all_layouts(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));

    for &layout in DescriptionLayout::ALL {
        let (_view, cx) = cx.add_window_view(|_, _| DescriptionListFixture { layout });
        let tree = a11y_snapshot(cx).unwrap_or_default();
        let flat = flatten_nodes(&tree);

        assert!(
            flat.iter().any(|node| {
                node.role == "DescriptionList" && node.name.as_deref() == Some("Run metadata")
            }),
            "DescriptionList role/name missing for {layout:?}: {tree:?}"
        );

        for (term, detail) in [
            ("Model", "Large, extended thinking"),
            ("Duration", "14.2 s"),
            ("Owner", "Runtime team"),
        ] {
            assert!(
                flat.iter()
                    .any(|node| node.role == "Term" && node.name.as_deref() == Some(term)),
                "missing Term {term:?} for {layout:?}: {tree:?}"
            );
            assert!(
                flat.iter()
                    .any(|node| node.role == "Definition" && node.name.as_deref() == Some(detail)),
                "missing Definition {detail:?} for {layout:?}: {tree:?}"
            );
        }
    }
}

#[gpui::test]
fn description_list_mirrors_columns_under_rtl(cx: &mut TestAppContext) {
    cx.update(|cx| {
        Theme::install(cx, Scheme::Light);
        Theme::set_direction(cx, Direction::Ltr);
    });
    let (_view, ltr_cx) = cx.add_window_view(|_, _| DescriptionListFixture {
        layout: DescriptionLayout::Columns,
    });
    ltr_cx.run_until_parked();
    let ltr_term = ltr_cx.debug_bounds("run-meta-term-0");
    let ltr_detail = ltr_cx.debug_bounds("run-meta-detail-0");
    assert!(
        ltr_term.is_some() && ltr_detail.is_some(),
        "expected LTR bounds for term ({ltr_term:?}) and detail ({ltr_detail:?})"
    );
    if let (Some(term), Some(detail)) = (ltr_term, ltr_detail) {
        assert!(
            term.origin.x < detail.origin.x,
            "in LTR, term ({term:?}) must sit left of detail ({detail:?})"
        );
    }

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| DescriptionListFixture {
        layout: DescriptionLayout::Columns,
    });
    rtl_cx.run_until_parked();
    let rtl_term = rtl_cx.debug_bounds("run-meta-term-0");
    let rtl_detail = rtl_cx.debug_bounds("run-meta-detail-0");
    assert!(
        rtl_term.is_some() && rtl_detail.is_some(),
        "expected RTL bounds for term ({rtl_term:?}) and detail ({rtl_detail:?})"
    );
    if let (Some(term), Some(detail)) = (rtl_term, rtl_detail) {
        assert!(
            term.origin.x > detail.origin.x,
            "in RTL, term ({term:?}) must sit right of detail ({detail:?})"
        );
    }
}

struct CitationFixture {
    inline_clicks: Rc<Cell<usize>>,
    source_clicks: Rc<Cell<usize>>,
    inline_focus: FocusHandle,
}

impl Render for CitationFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let inline_clicks = Rc::clone(&self.inline_clicks);
        let source_clicks = Rc::clone(&self.source_clicks);

        div()
            .flex()
            .flex_col()
            .w(px(520.0))
            .child(
                Citation::new("cite-inline", 1, "PLAN.md")
                    .source("github.com")
                    .focus_handle(self.inline_focus.clone())
                    .on_click(move |_, _, _| inline_clicks.set(inline_clicks.get() + 1)),
            )
            .child(
                CitationList::new("sources-list")
                    .item(
                        Citation::new("src-1", 1, "PLAN.md")
                            .source("github.com")
                            .icon(IconName::File)
                            .highlighted(true)
                            .on_click(move |_, _, _| source_clicks.set(source_clicks.get() + 1)),
                    )
                    .item(Citation::new("src-2", 2, "DESIGN.md").source("docs.rs")),
            )
    }
}

#[gpui::test]
fn citation_exposes_index_label_and_triggers_on_click_and_keyboard(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let inline_clicks = Rc::new(Cell::new(0_usize));
    let source_clicks = Rc::new(Cell::new(0_usize));
    let inline_focus = cx.update(|cx| cx.focus_handle());

    let (_view, cx) = cx.add_window_view(|_, _| CitationFixture {
        inline_clicks: Rc::clone(&inline_clicks),
        source_clicks: Rc::clone(&source_clicks),
        inline_focus: inline_focus.clone(),
    });
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    let link_names: Vec<&str> = flat
        .iter()
        .filter(|node| node.role == "Link")
        .filter_map(|node| node.name.as_deref())
        .collect();
    assert!(
        link_names.contains(&"Source 1: PLAN.md"),
        "Citation must expose index and label as Link name: {link_names:?}"
    );
    assert!(
        link_names.contains(&"Source 2: DESIGN.md"),
        "Second citation must expose index and label as Link name: {link_names:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "List" && node.name.as_deref() == Some("Sources")),
        "CitationList must expose Role::List named Sources: {tree:?}"
    );

    let inline_bounds = cx.debug_bounds("cite-inline");
    assert!(inline_bounds.is_some(), "expected bounds for cite-inline");
    if let Some(bounds) = inline_bounds {
        cx.simulate_click(bounds.center(), Modifiers::none());
        cx.run_until_parked();
    }
    assert_eq!(inline_clicks.get(), 1, "pointer click must fire on_click");

    cx.update(|window, cx| inline_focus.focus(window, cx));
    cx.run_until_parked();
    press_and_release_key(cx, "enter");
    assert_eq!(inline_clicks.get(), 2, "Enter must fire on_click");
    press_and_release_key(cx, "space");
    assert_eq!(inline_clicks.get(), 3, "Space must fire on_click");

    let source_bounds = cx.debug_bounds("src-1");
    assert!(source_bounds.is_some(), "expected bounds for src-1");
    if let Some(bounds) = source_bounds {
        cx.simulate_click(bounds.center(), Modifiers::none());
        cx.run_until_parked();
    }
    assert_eq!(
        source_clicks.get(),
        1,
        "clicking source card in CitationList must fire on_click"
    );
}

#[gpui::test]
fn citation_list_source_card_mirrors_under_rtl(cx: &mut TestAppContext) {
    let dummy_focus = cx.update(|cx| cx.focus_handle());
    cx.update(|cx| {
        Theme::install(cx, Scheme::Light);
        Theme::set_direction(cx, Direction::Ltr);
    });
    let (_view, ltr_cx) = cx.add_window_view(|_, _| CitationFixture {
        inline_clicks: Rc::new(Cell::new(0)),
        source_clicks: Rc::new(Cell::new(0)),
        inline_focus: dummy_focus.clone(),
    });
    ltr_cx.run_until_parked();
    let ltr_idx = ltr_cx.debug_bounds("src-2-index");
    let ltr_title = ltr_cx.debug_bounds("src-2-title");
    assert!(ltr_idx.is_some() && ltr_title.is_some());
    if let (Some(idx), Some(title)) = (ltr_idx, ltr_title) {
        assert!(
            idx.origin.x < title.origin.x,
            "in LTR, index badge ({idx:?}) must precede title ({title:?})"
        );
    }

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| CitationFixture {
        inline_clicks: Rc::new(Cell::new(0)),
        source_clicks: Rc::new(Cell::new(0)),
        inline_focus: dummy_focus,
    });
    rtl_cx.run_until_parked();
    let rtl_idx = rtl_cx.debug_bounds("src-2-index");
    let rtl_title = rtl_cx.debug_bounds("src-2-title");
    assert!(rtl_idx.is_some() && rtl_title.is_some());
    if let (Some(idx), Some(title)) = (rtl_idx, rtl_title) {
        assert!(
            idx.origin.x > title.origin.x,
            "in RTL, index badge ({idx:?}) must sit right of title ({title:?})"
        );
    }
}

const RUST_SAMPLE: &str =
    "fn main() {\n    let count = 42;\n    // greet\n    println!(\"hi\");\n}";
const UTF8_SAMPLE: &str = "let s = \"日本語 🚀\";";
const CRLF_SAMPLE: &str = "let a = 1;\r\nlet b = \"日本語\";\r\n";

struct CodeFixture {
    utf8_copy_focus: FocusHandle,
}

impl Render for CodeFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w(px(640.0))
            .child(Code::new("inline-code", "cargo xtask gpui"))
            .child(
                CodeBlock::new("cb-rust", RUST_SAMPLE)
                    .language(Some("rust"))
                    .show_line_numbers(true)
                    .copyable(true),
            )
            .child(
                CodeBlock::new("cb-empty", "")
                    .language(Some("rust"))
                    .show_line_numbers(true)
                    .copyable(true),
            )
            .child(
                CodeBlock::new("cb-unknown", "plain fallback text")
                    .language(Some("nonexistent-lang")),
            )
            .child(
                CodeBlock::new("cb-utf8", UTF8_SAMPLE)
                    .language(Some("rust"))
                    .copyable(true)
                    .copy_focus_handle(self.utf8_copy_focus.clone()),
            )
            .child(
                CodeBlock::new("cb-crlf", CRLF_SAMPLE)
                    .language(Some("rust"))
                    .show_line_numbers(true)
                    .copyable(true),
            )
    }
}

#[gpui::test]
fn code_and_code_block_render_edge_cases_and_copy_exact_text_to_clipboard(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let utf8_copy_focus = cx.update(|cx| cx.focus_handle());

    let (_view, cx) = cx.add_window_view(|_, _| CodeFixture {
        utf8_copy_focus: utf8_copy_focus.clone(),
    });
    let tree = a11y_snapshot(cx).unwrap_or_default();
    let flat = flatten_nodes(&tree);

    assert!(
        flat.iter()
            .any(|node| node.role == "Code" && node.name.as_deref() == Some("cargo xtask gpui")),
        "inline Code must expose Role::Code and its text: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Code" && node.name.as_deref() == Some(RUST_SAMPLE)),
        "CodeBlock must expose Role::Code with source text: {tree:?}"
    );
    assert!(
        flat.iter()
            .any(|node| node.role == "Button" && node.name.as_deref() == Some("Copy code")),
        "copyable CodeBlock must expose a Copy code button: {tree:?}"
    );

    assert!(CodeBlock::supports_language("rust"));
    assert!(CodeBlock::supports_language("rs"));
    assert!(!CodeBlock::supports_language("nonexistent-lang"));

    // Click copy on the Rust sample and verify exact clipboard contents.
    let rust_copy_bounds = cx.debug_bounds("cb-rust-copy");
    assert!(
        rust_copy_bounds.is_some(),
        "expected bounds for cb-rust-copy"
    );
    if let Some(bounds) = rust_copy_bounds {
        cx.simulate_click(bounds.center(), Modifiers::none());
        cx.run_until_parked();
    }
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(
        copied.as_deref(),
        Some(RUST_SAMPLE),
        "copy button must write exact Rust source to clipboard"
    );

    // Keyboard activation on the multi-byte UTF-8 block copies exact UTF-8 string.
    cx.update(|window, cx| utf8_copy_focus.focus(window, cx));
    cx.run_until_parked();
    press_and_release_key(cx, "enter");
    let copied_utf8 = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(
        copied_utf8.as_deref(),
        Some(UTF8_SAMPLE),
        "keyboard Enter on copy button must write exact UTF-8 source to clipboard"
    );

    // Click copy on CRLF sample and confirm CRLF line endings survive verbatim.
    let crlf_copy_bounds = cx.debug_bounds("cb-crlf-copy");
    assert!(
        crlf_copy_bounds.is_some(),
        "expected bounds for cb-crlf-copy"
    );
    if let Some(bounds) = crlf_copy_bounds {
        cx.simulate_click(bounds.center(), Modifiers::none());
        cx.run_until_parked();
    }
    let copied_crlf = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(
        copied_crlf.as_deref(),
        Some(CRLF_SAMPLE),
        "copy button must preserve CRLF verbatim"
    );
}

struct RtlCodeBlockFixture;

impl Render for RtlCodeBlockFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(520.0)).child(
            CodeBlock::new("rtl-cb", RUST_SAMPLE)
                .language(Some("rust"))
                .show_line_numbers(true)
                .copyable(true),
        )
    }
}

#[gpui::test]
fn code_block_rtl_mirrors_header_bar_while_keeping_code_and_gutter_ltr(cx: &mut TestAppContext) {
    cx.update(|cx| {
        Theme::install(cx, Scheme::Light);
        Theme::set_direction(cx, Direction::Ltr);
    });
    let (_view, ltr_cx) = cx.add_window_view(|_, _| RtlCodeBlockFixture);
    ltr_cx.run_until_parked();
    let ltr_lang = ltr_cx.debug_bounds("rtl-cb-lang");
    let ltr_copy = ltr_cx.debug_bounds("rtl-cb-copy");
    let ltr_gutter = ltr_cx.debug_bounds("rtl-cb-gutter");
    let ltr_source = ltr_cx.debug_bounds("rtl-cb-source");
    assert!(
        ltr_lang.is_some() && ltr_copy.is_some() && ltr_gutter.is_some() && ltr_source.is_some()
    );
    if let (Some(lang), Some(copy), Some(gutter), Some(source)) =
        (ltr_lang, ltr_copy, ltr_gutter, ltr_source)
    {
        assert!(
            lang.origin.x < copy.origin.x,
            "in LTR, language ({lang:?}) must sit left of copy ({copy:?})"
        );
        assert!(
            gutter.origin.x < source.origin.x,
            "in LTR, gutter ({gutter:?}) must sit left of source ({source:?})"
        );
    }

    cx.update(|cx| Theme::set_direction(cx, Direction::Rtl));
    let (_view, rtl_cx) = cx.add_window_view(|_, _| RtlCodeBlockFixture);
    rtl_cx.run_until_parked();
    let rtl_lang = rtl_cx.debug_bounds("rtl-cb-lang");
    let rtl_copy = rtl_cx.debug_bounds("rtl-cb-copy");
    let rtl_gutter = rtl_cx.debug_bounds("rtl-cb-gutter");
    let rtl_source = rtl_cx.debug_bounds("rtl-cb-source");
    assert!(
        rtl_lang.is_some() && rtl_copy.is_some() && rtl_gutter.is_some() && rtl_source.is_some()
    );
    if let (Some(lang), Some(copy), Some(gutter), Some(source)) =
        (rtl_lang, rtl_copy, rtl_gutter, rtl_source)
    {
        assert!(
            lang.origin.x > copy.origin.x,
            "in RTL, language ({lang:?}) must sit right of copy ({copy:?})"
        );
        assert!(
            gutter.origin.x < source.origin.x,
            "even in RTL, code gutter ({gutter:?}) must stay left of LTR source ({source:?})"
        );
    }
}

#[test]
fn highlight_runs_produce_valid_sorted_utf8_boundaries_and_theme_tokens() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let theme = Theme::new(scheme);

        // Every syntax role resolves to a non-transparent token color.
        for &role in SyntaxRole::ALL {
            let style = role.highlight_style(theme);
            let color = style.color;
            assert!(
                color.is_some_and(|c| !c.is_transparent()),
                "SyntaxRole::{role:?} must resolve non-transparent color in {scheme:?}"
            );
        }
        assert_eq!(
            SyntaxRole::Comment.highlight_style(theme).font_style,
            Some(FontStyle::Italic)
        );
        assert_eq!(
            SyntaxRole::Keyword.highlight_style(theme).font_weight,
            Some(theme.font_weight(Token::FontWeightSemibold))
        );
        assert_eq!(
            SyntaxRole::Heading.highlight_style(theme).font_weight,
            Some(theme.font_weight(Token::FontWeightSemibold))
        );
        assert!(SyntaxRole::Link.highlight_style(theme).underline.is_some());

        // Highlight runs on multi-byte UTF-8 and CRLF stay strictly sorted,
        // non-overlapping, and on UTF-8 char boundaries.
        for sample in [RUST_SAMPLE, UTF8_SAMPLE, CRLF_SAMPLE] {
            let runs = highlight_runs(sample, "rust", theme);
            assert!(
                !runs.is_empty(),
                "expected syntax highlights for Rust sample {sample:?}"
            );
            let mut prev_end = 0;
            for (range, _style) in &runs {
                assert!(
                    range.start >= prev_end,
                    "runs must be sorted & non-overlapping"
                );
                assert!(range.start < range.end, "runs must be non-empty");
                assert!(range.end <= sample.len());
                assert!(sample.is_char_boundary(range.start));
                assert!(sample.is_char_boundary(range.end));
                prev_end = range.end;
            }
        }

        // Empty string and unknown language produce no highlight runs and never panic.
        assert_eq!(highlight_runs("", "rust", theme), Vec::new());
        assert_eq!(
            highlight_runs("anything", "nonexistent-lang", theme),
            Vec::new()
        );
    }
}

const LONG_SINGLE_LINE: &str = "let long_identifier_value = \"one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen\";";

struct ScrollableCodeBlockFixture {
    scroll: bool,
    scroll_handle: Option<ScrollHandle>,
}

impl Render for ScrollableCodeBlockFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut block = CodeBlock::new("scroll-cb", LONG_SINGLE_LINE)
            .language(Some("rust"))
            .scroll(self.scroll);
        if let Some(handle) = self.scroll_handle.clone() {
            block = block.scroll_handle(handle);
        }
        div().w(px(200.0)).child(block)
    }
}

#[gpui::test]
fn code_block_scroll_keeps_single_line_height_and_focusable_scroll_region(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));

    let (_wrap_view, wrap_cx) = cx.add_window_view(|_, _| ScrollableCodeBlockFixture {
        scroll: false,
        scroll_handle: None,
    });
    wrap_cx.run_until_parked();
    let wrap_bounds = wrap_cx.debug_bounds("scroll-cb-source");
    let wrap_focus = wrap_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });

    let scroll_handle = ScrollHandle::new();
    let (_scroll_view, scroll_cx) = cx.add_window_view(|_, _| ScrollableCodeBlockFixture {
        scroll: true,
        scroll_handle: Some(scroll_handle.clone()),
    });
    let scroll_tree = a11y_snapshot(scroll_cx).unwrap_or_default();
    let scroll_flat = flatten_nodes(&scroll_tree);
    let scroll_bounds = scroll_cx.debug_bounds("scroll-cb-source");
    let scroll_focus = scroll_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });

    assert!(
        scroll_flat
            .iter()
            .any(|node| node.role == "Code" && node.name.as_deref() == Some(LONG_SINGLE_LINE)),
        "scrollable CodeBlock must expose Role::Code with full source text: {scroll_tree:?}"
    );
    assert!(
        wrap_bounds.is_some() && scroll_bounds.is_some(),
        "expected bounds for wrapped ({wrap_bounds:?}) and scrollable ({scroll_bounds:?}) code"
    );
    if let (Some(wrapped), Some(scrolled)) = (wrap_bounds, scroll_bounds) {
        assert!(
            scrolled.size.height < wrapped.size.height,
            "scroll(true) single line ({scrolled:?}) must stay shorter than wrapped block ({wrapped:?})"
        );
        assert!(
            scrolled.size.width <= px(200.0),
            "scroll(true) viewport ({scrolled:?}) must stay constrained to container width"
        );
    }
    assert!(
        wrap_focus.is_none(),
        "wrapped CodeBlock without controls should not be a tab stop"
    );
    assert!(
        scroll_focus.is_some(),
        "scroll(true) CodeBlock source region must be keyboard focusable for horizontal scrolling"
    );

    let max_x = scroll_handle.max_offset().x;
    assert!(
        max_x > px(0.0),
        "expected overflowing CodeBlock to have positive max_offset.x, got {max_x:?}"
    );
    assert_eq!(scroll_handle.offset().x, px(0.0));

    press_and_release_key(scroll_cx, "right");
    let after_right = scroll_handle.offset().x;
    assert!(
        after_right < px(0.0) && after_right >= -max_x,
        "ArrowRight must scroll CodeBlock horizontally: {after_right:?} (max {max_x:?})"
    );

    press_and_release_key(scroll_cx, "end");
    assert_eq!(scroll_handle.offset().x, -max_x);

    press_and_release_key(scroll_cx, "left");
    assert!(
        scroll_handle.offset().x > -max_x && scroll_handle.offset().x <= px(0.0),
        "ArrowLeft must scroll back toward 0"
    );

    press_and_release_key(scroll_cx, "home");
    assert_eq!(scroll_handle.offset().x, px(0.0));

    press_and_release_key(scroll_cx, "pagedown");
    assert!(scroll_handle.offset().x < px(0.0));
    press_and_release_key(scroll_cx, "pageup");
    assert_eq!(scroll_handle.offset().x, px(0.0));
}

// ---- Finding 7: CitationList shrinks < 12rem and equalizes wrapped row heights ----

struct CitationResponsiveFixture;

impl Render for CitationResponsiveFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                // Narrow (< 12rem = 192px) container: 140px must not overflow horizontally.
                div()
                    .debug_selector(|| "narrow-cit-wrap".to_owned())
                    .w(px(140.0))
                    .child(
                        CitationList::new("narrow-sources")
                            .item(
                                Citation::new(
                                    "nc-1",
                                    1,
                                    "Very Long Architectural Specification Title",
                                )
                                .source("architecture.example.com"),
                            )
                            .item(
                                Citation::new("nc-2", 2, "Second Long Reference Title")
                                    .source("docs.example.com"),
                            ),
                    ),
            )
            .child(
                // Medium container (460px): row 1 holds 2 cards (>= 192px each) with unequal
                // line counts, while card 3 wraps onto row 2.
                div().w(px(460.0)).child(
                    CitationList::new("wrapped-sources")
                        .item(
                            Citation::new("row1-tall", 1, "With Domain Subtitle")
                                .source("docs.example.com"),
                        )
                        .item(Citation::new("row1-short", 2, "Title Only"))
                        .item(
                            Citation::new("row2-card", 3, "Wrapped Second Row Card")
                                .source("other.example.com"),
                        ),
                ),
            )
    }
}

#[gpui::test]
fn citation_list_shrinks_below_twelve_rems_and_equalizes_wrapped_row_heights(
    cx: &mut TestAppContext,
) {
    for direction in [Direction::Ltr, Direction::Rtl] {
        cx.update(|cx| Theme::install(cx, Scheme::Light));
        cx.update(|cx| Theme::set_direction(cx, direction));
        let (_view, view_cx) = cx.add_window_view(|_, _| CitationResponsiveFixture);
        view_cx.run_until_parked();

        for card_id in ["nc-1-item", "nc-2-item", "nc-1", "nc-2"] {
            let bounds = view_cx.debug_bounds(card_id);
            assert!(bounds.is_some(), "missing bounds for {card_id}");
            if let Some(b) = bounds {
                assert!(
                    b.size.width <= px(140.0),
                    "CitationList card {card_id} must shrink inside 140px container in {direction:?}: {b:?}"
                );
            }
        }

        let tall = view_cx.debug_bounds("row1-tall");
        let short = view_cx.debug_bounds("row1-short");
        let row2 = view_cx.debug_bounds("row2-card");
        assert!(tall.is_some() && short.is_some() && row2.is_some());
        if let (Some(t), Some(s), Some(r2)) = (tall, short, row2) {
            assert_eq!(
                t.origin.y, s.origin.y,
                "first two cards must sit on row 1 in {direction:?}: {t:?} vs {s:?}"
            );
            assert_eq!(
                t.size.height, s.size.height,
                "wrapped row cards must stretch to equal height in {direction:?}: {t:?} vs {s:?}"
            );
            assert!(
                r2.origin.y > t.origin.y,
                "third card must wrap onto row 2 in {direction:?}: {r2:?} vs {t:?}"
            );
        }
    }
}

// ---- Finding 2 (part): Custom FocusHandle tab stops on Citation & CodeBlock ----

struct CustomHandlesContentFixture {
    inline_cite: FocusHandle,
    source_cite: FocusHandle,
    copy_btn: FocusHandle,
}

impl Render for CustomHandlesContentFixture {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                Citation::new("tab-inline-cite", 1, "Inline citation")
                    .focus_handle(self.inline_cite.clone()),
            )
            .child(
                CitationList::new("tab-sources").item(
                    Citation::new("tab-source-cite", 2, "Source card")
                        .focus_handle(self.source_cite.clone()),
                ),
            )
            .child(
                CodeBlock::new("tab-cb", "fn ok() {}")
                    .copyable(true)
                    .copy_focus_handle(self.copy_btn.clone()),
            )
    }
}

#[gpui::test]
fn citation_and_code_block_custom_focus_handles_stay_in_tab_order(cx: &mut TestAppContext) {
    cx.update(|cx| Theme::install(cx, Scheme::Light));
    let (inline_cite, source_cite, copy_btn) =
        cx.update(|cx| (cx.focus_handle(), cx.focus_handle(), cx.focus_handle()));

    let (_view, view_cx) = cx.add_window_view(|_, _| CustomHandlesContentFixture {
        inline_cite: inline_cite.clone(),
        source_cite: source_cite.clone(),
        copy_btn: copy_btn.clone(),
    });
    view_cx.run_until_parked();

    let t1 = view_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    let t2 = view_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    let t3 = view_cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx)
    });
    assert_eq!(t1, Some(inline_cite));
    assert_eq!(t2, Some(source_cite));
    assert_eq!(t3, Some(copy_btn));
}
