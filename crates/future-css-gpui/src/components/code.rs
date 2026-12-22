//! Inline code and syntax-highlighted code blocks from `code.css` and `base.css`.

use crate::{
    AccessibleName, ActiveTheme, Direction, IconName, Theme, ThemeToken, Token,
    components::icon::IconSize,
    core::{
        icons::icon_svg_colored,
        keys::{
            HorizontalScrollConfig, activation_button, attach_horizontal_scroll, attach_tab_focus,
        },
        styling::{
            CODE_COPY_HOVER_MIX, INLINE_CODE_FONT_SIZE_EM, INLINE_CODE_PAD_INLINE_EM,
            focus_ring_shadows, line_height, mix, pad_block, pad_inline, row_direction,
            scaled_length, tabular_nums, transparent_color, underline_style, zero_length,
        },
    },
};
use gpui::{
    App, ClickEvent, ClipboardItem, ElementId, FocusHandle, FontStyle, HighlightStyle, IntoElement,
    Refineable, RenderOnce, Role, ScrollHandle, SharedString, Stateful, StyleRefinement, Styled,
    StyledText, Window, div, prelude::*,
};
use std::ops::Range;

/// A syntax token role from `code.css`, mapping one-to-one onto upstream's
/// `fc_highlight::Role` and `--fc-code-*` colour tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SyntaxRole {
    /// Plain code foreground (`--fc-code-fg`).
    Fg,
    /// Comment (`--fc-code-comment`, italic).
    Comment,
    /// Keyword (`--fc-code-keyword`, semibold).
    Keyword,
    /// String literal (`--fc-code-string`).
    String,
    /// Numeric literal (`--fc-code-number`).
    Number,
    /// Function identifier (`--fc-code-function`).
    Function,
    /// Type identifier (`--fc-code-type`).
    Type,
    /// Operator (`--fc-code-operator`).
    Operator,
    /// Punctuation (`--fc-code-punctuation`).
    Punctuation,
    /// Property or field (`--fc-code-property`).
    Property,
    /// Constant such as `true` (`--fc-code-constant`).
    Constant,
    /// Markup tag (`--fc-code-tag`).
    Tag,
    /// Markup attribute (`--fc-code-attribute`).
    Attribute,
    /// Regular expression (`--fc-code-regexp`).
    Regexp,
    /// Prose heading (`--fc-code-heading`, semibold).
    Heading,
    /// Link (`--fc-code-link`, underlined).
    Link,
    /// Invalid syntax (`--fc-code-invalid`).
    Invalid,
}

impl SyntaxRole {
    /// Every syntax role variant.
    pub const ALL: &'static [Self] = &[
        Self::Fg,
        Self::Comment,
        Self::Keyword,
        Self::String,
        Self::Number,
        Self::Function,
        Self::Type,
        Self::Operator,
        Self::Punctuation,
        Self::Property,
        Self::Constant,
        Self::Tag,
        Self::Attribute,
        Self::Regexp,
        Self::Heading,
        Self::Link,
        Self::Invalid,
    ];

    /// Converts an upstream [`fc_highlight::Role`] into a [`SyntaxRole`].
    #[must_use]
    pub const fn from_upstream(role: fc_highlight::Role) -> Self {
        use fc_highlight::Role as Upstream;
        match role {
            Upstream::Fg => Self::Fg,
            Upstream::Comment => Self::Comment,
            Upstream::Keyword => Self::Keyword,
            Upstream::String => Self::String,
            Upstream::Number => Self::Number,
            Upstream::Function => Self::Function,
            Upstream::Type => Self::Type,
            Upstream::Operator => Self::Operator,
            Upstream::Punctuation => Self::Punctuation,
            Upstream::Property => Self::Property,
            Upstream::Constant => Self::Constant,
            Upstream::Tag => Self::Tag,
            Upstream::Attribute => Self::Attribute,
            Upstream::Regexp => Self::Regexp,
            Upstream::Heading => Self::Heading,
            Upstream::Link => Self::Link,
            Upstream::Invalid => Self::Invalid,
        }
    }

    /// The `--fc-code-*` colour [`Token`] for this role.
    #[must_use]
    pub const fn color_token(self) -> Token {
        match self {
            Self::Fg => Token::CodeFg,
            Self::Comment => Token::CodeComment,
            Self::Keyword => Token::CodeKeyword,
            Self::String => Token::CodeString,
            Self::Number => Token::CodeNumber,
            Self::Function => Token::CodeFunction,
            Self::Type => Token::CodeType,
            Self::Operator => Token::CodeOperator,
            Self::Punctuation => Token::CodePunctuation,
            Self::Property => Token::CodeProperty,
            Self::Constant => Token::CodeConstant,
            Self::Tag => Token::CodeTag,
            Self::Attribute => Token::CodeAttribute,
            Self::Regexp => Token::CodeRegexp,
            Self::Heading => Token::CodeHeading,
            Self::Link => Token::CodeLink,
            Self::Invalid => Token::CodeInvalid,
        }
    }

    /// Resolves this role's [`HighlightStyle`] (colour, weight, italic, underline)
    /// from `theme`, matching `.fc-code__tok--*` in `code.css`.
    #[must_use]
    pub fn highlight_style(self, theme: Theme) -> HighlightStyle {
        let color = theme.color(self.color_token());
        let mut style = HighlightStyle {
            color: Some(color),
            ..HighlightStyle::default()
        };
        match self {
            Self::Comment => {
                style.font_style = Some(FontStyle::Italic);
            }
            Self::Keyword | Self::Heading => {
                style.font_weight = Some(theme.font_weight(Token::FontWeightSemibold));
            }
            Self::Link => {
                style.underline = Some(underline_style(theme, color));
            }
            _ => {}
        }
        style
    }
}

/// Tokenizes `source` with `fc_highlight` and converts non-default spans into
/// strictly valid, sorted, non-overlapping UTF-8 byte ranges for [`StyledText`].
///
/// Returns an empty vector for empty input or unknown languages, never panicking
/// on multi-byte UTF-8, CRLF line endings, or unsupported language names.
#[must_use]
pub fn highlight_runs(
    source: &str,
    language: &str,
    theme: Theme,
) -> Vec<(Range<usize>, HighlightStyle)> {
    if source.is_empty() || fc_highlight::Language::resolve(language).is_none() {
        return Vec::new();
    }

    let spans = fc_highlight::highlight(source, language);
    let mut runs = Vec::new();
    let mut offset: usize = 0;

    for span in spans {
        let len = span.text.len();
        if len == 0 {
            continue;
        }
        let Some(end) = offset.checked_add(len) else {
            break;
        };
        if end > source.len()
            || !source.is_char_boundary(offset)
            || !source.is_char_boundary(end)
            || source.get(offset..end) != Some(span.text)
        {
            break;
        }
        if span.role != fc_highlight::Role::Fg {
            let role = SyntaxRole::from_upstream(span.role);
            runs.push((offset..end, role.highlight_style(theme)));
        }
        offset = end;
    }

    runs
}

/// An inline monospace code span matching `:where(code):not(pre code)` in `base.css`.
///
/// Exposes [`Role::Code`] with its text content.
#[derive(IntoElement)]
pub struct Code {
    id: ElementId,
    text: SharedString,
    refinement: StyleRefinement,
}

impl Code {
    /// Creates an inline code element displaying `text`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            refinement: StyleRefinement::default(),
        }
    }
}

impl Styled for Code {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Code {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let a11y_label = self.text.clone();

        let mut el = div()
            .flex()
            .items_center()
            .text_left()
            .bg(theme.color(Token::ColorBgSubtle))
            .text_color(theme.color(Token::ColorTextDefault));

        if let Some(mono) = theme.font_family(Token::FontFamilyMono) {
            el = el.font_family(mono);
        }
        if let Some(size) = scaled_length(theme, Token::FontSizeMd, INLINE_CODE_FONT_SIZE_EM) {
            el = el.text_size(size);
        }
        if let Some(pad_x) = scaled_length(theme, Token::FontSizeMd, INLINE_CODE_PAD_INLINE_EM) {
            el = pad_inline(el, pad_x);
        }
        if let Some(radius) = theme.length(Token::RadiusSm) {
            el = el.rounded(radius);
        }
        if let Some(lh) = line_height(theme, Token::LineHeightSnug) {
            el = el.line_height(lh);
        }

        el.style().refine(&self.refinement);
        let id_for_debug = self.id.clone();
        el.id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::Code)
            .aria_label(a11y_label)
            .child(self.text)
    }
}

/// A syntax-highlighted source code block matching `.fc-code` in `code.css`.
///
/// The optional header bar (`.fc-code__bar`) mirrors under [`crate::Direction::Rtl`],
/// while the code gutter and source surface always flow left-to-right per standard
/// bidirectional code presentation (`dir="ltr"` in upstream `code.rs`).
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    language: Option<SharedString>,
    show_line_numbers: bool,
    copyable: bool,
    scroll: bool,
    accessible_label: Option<AccessibleName>,
    copy_label: Option<AccessibleName>,
    copy_focus_handle: Option<FocusHandle>,
    scroll_handle: Option<ScrollHandle>,
    refinement: StyleRefinement,
}

impl CodeBlock {
    /// Creates a plain code block displaying `code`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            language: None,
            show_line_numbers: false,
            copyable: false,
            scroll: false,
            accessible_label: None,
            copy_label: None,
            copy_focus_handle: None,
            scroll_handle: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the source language (name or alias, such as `Some("rust")` or `Some("rs")`)
    /// used for syntax highlighting and the header label.
    #[must_use]
    pub fn language(mut self, language: Option<&str>) -> Self {
        self.language = language.map(|lang| SharedString::from(lang.to_owned()));
        self
    }

    /// Toggles the decorative line-number gutter (`.fc-code--numbered`).
    #[must_use]
    pub fn show_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    /// Toggles the header copy button, which writes the exact source string to the
    /// clipboard on pointer click or keyboard `Enter` / `Space`.
    #[must_use]
    pub fn copyable(mut self, copyable: bool) -> Self {
        self.copyable = copyable;
        self
    }

    /// Disables soft line wrapping in favour of horizontal scrolling (`.fc-code--scroll`).
    #[must_use]
    pub fn scroll(mut self, scroll: bool) -> Self {
        self.scroll = scroll;
        self
    }

    /// Sets an accessible name for the outer code block region.
    #[must_use]
    pub fn accessible_label(mut self, label: AccessibleName) -> Self {
        self.accessible_label = Some(label);
        self
    }

    /// Sets a custom accessible name for the copy button (defaults to `"Copy code"`).
    #[must_use]
    pub fn copy_label(mut self, label: AccessibleName) -> Self {
        self.copy_label = Some(label);
        self
    }

    /// Tracks an explicit [`FocusHandle`] on the copy button when [`CodeBlock::copyable`]
    /// is enabled.
    #[must_use]
    pub fn copy_focus_handle(mut self, handle: FocusHandle) -> Self {
        self.copy_focus_handle = Some(handle);
        self
    }

    /// Tracks an explicit [`ScrollHandle`] on the source region when
    /// [`CodeBlock::scroll`] is enabled.
    #[must_use]
    pub fn scroll_handle(mut self, handle: ScrollHandle) -> Self {
        self.scroll_handle = Some(handle);
        self
    }

    /// Returns whether upstream `fc_highlight` has a tokenizer for `language` (by
    /// canonical name or alias).
    #[must_use]
    pub fn supports_language(language: &str) -> bool {
        fc_highlight::Language::resolve(language).is_some()
    }
}

impl Styled for CodeBlock {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

fn build_copy_button(
    id: ElementId,
    label: SharedString,
    code_to_copy: SharedString,
    focus_handle: Option<&FocusHandle>,
    theme: Theme,
) -> Stateful<gpui::Div> {
    let direction = theme.direction();
    let fg = theme.color(Token::CodeFg);
    let clear = transparent_color();
    let hover_bg = mix(clear, fg, CODE_COPY_HOVER_MIX);
    let focus_ring = focus_ring_shadows(theme);
    let zero = zero_length(theme);
    let icon_size = IconSize::Sm.length(theme).unwrap_or(zero);

    let mut btn = row_direction(
        div()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .bg(clear)
            .text_color(fg)
            .cursor_pointer(),
        direction,
    );
    if let Some(gap) = theme.length(Token::Space1) {
        btn = btn.gap(gap);
    }
    if let Some(pad_y) = theme.length(Token::Space1) {
        btn = pad_block(btn, pad_y);
    }
    if let Some(pad_x) = theme.length(Token::Space2) {
        btn = pad_inline(btn, pad_x);
    }
    if let Some(radius) = theme.length(Token::RadiusMd) {
        btn = btn.rounded(radius);
    }
    if let Some(size) = theme.length(Token::FontSizeXs) {
        btn = btn.text_size(size);
    }

    let id_for_debug = id.clone();
    let interactive = attach_tab_focus(
        btn.id(id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::Button)
            .aria_label(label)
            .child(icon_svg_colored(
                IconName::Copy,
                icon_size,
                Some(fg),
                direction,
            ))
            .child("Copy")
            .hover(move |s| s.bg(hover_bg))
            .focus_visible(move |s| s.shadow(focus_ring)),
        focus_handle,
        true,
    );

    let click_code = code_to_copy.clone();
    let key_code = code_to_copy;
    interactive
        .on_click(move |event, _window, cx| {
            if matches!(event, ClickEvent::Keyboard(_)) {
                return;
            }
            cx.stop_propagation();
            cx.write_to_clipboard(ClipboardItem::new_string(click_code.to_string()));
        })
        .on_key_down(move |event, window, cx| {
            if activation_button(event).is_some() {
                window.prevent_default();
                cx.stop_propagation();
                cx.write_to_clipboard(ClipboardItem::new_string(key_code.to_string()));
            }
        })
}

fn build_header_bar(
    id: &ElementId,
    language: Option<&SharedString>,
    copyable: bool,
    code: &SharedString,
    copy_label: Option<AccessibleName>,
    copy_focus_handle: Option<&FocusHandle>,
    theme: Theme,
) -> gpui::Div {
    let direction = theme.direction();
    let mut bar = row_direction(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .w_full(),
        direction,
    )
    .bg(theme.color(Token::CodeBgSubtle))
    .text_color(theme.color(Token::CodeFg))
    .border_color(theme.color(Token::CodeBorderDefault));

    if let Some(gap) = theme.length(Token::Space2) {
        bar = bar.gap(gap);
    }
    if let Some(pad_y) = theme.length(Token::Space2) {
        bar = pad_block(bar, pad_y);
    }
    if let Some(pad_x) = theme.length(Token::Space4) {
        bar = pad_inline(bar, pad_x);
    }
    if let Some(thin) = theme.length(Token::BorderWidthThin) {
        bar = bar.border_b(thin);
    }
    if let Some(sans) = theme.font_family(Token::FontFamilySans) {
        bar = bar.font_family(sans);
    }
    if let Some(size) = theme.length(Token::FontSizeXs) {
        bar = bar.text_size(size);
    }

    if let Some(lang) = language {
        let lang_id: ElementId = (id.clone(), "lang").into();
        let lang_debug = lang_id.clone();
        bar = bar.child(
            div()
                .id(lang_id)
                .debug_selector(move || lang_debug.to_string())
                .font_weight(theme.font_weight(Token::FontWeightMedium))
                .child(lang.to_ascii_uppercase()),
        );
    } else {
        bar = bar.child(div());
    }

    if copyable {
        let label = copy_label.map_or_else(
            || SharedString::new_static("Copy code"),
            |name| SharedString::from(name.to_string()),
        );
        bar = bar.child(build_copy_button(
            (id.clone(), "copy").into(),
            label,
            code.clone(),
            copy_focus_handle,
            theme,
        ));
    }

    bar
}

fn build_gutter(id: &ElementId, line_count: usize, theme: Theme) -> Stateful<gpui::Div> {
    let gutter_id: ElementId = (id.clone(), "gutter").into();
    let gutter_debug = gutter_id.clone();
    let mut gutter = tabular_nums(
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .bg(theme.color(Token::CodeBgInset))
            .text_color(theme.color(Token::CodeFg))
            .border_color(theme.color(Token::CodeBorderDefault))
            .text_right(),
    );
    if let Some(pad_y) = theme.length(Token::Space3) {
        gutter = pad_block(gutter, pad_y);
    }
    if let Some(pad_x) = theme.length(Token::Space2) {
        gutter = pad_inline(gutter, pad_x);
    }
    if let Some(thin) = theme.length(Token::BorderWidthThin) {
        gutter = gutter.border_r(thin);
    }
    if let Some(mono) = theme.font_family(Token::FontFamilyMono) {
        gutter = gutter.font_family(mono);
    }
    if let Some(size) = theme.length(Token::FontSizeSm) {
        gutter = gutter.text_size(size);
    }
    if let Some(lh) = line_height(theme, Token::LineHeightSnug) {
        gutter = gutter.line_height(lh);
    }

    // Line numbers have no accessibility role so assistive technology skips them,
    // matching `aria-hidden="true"` in upstream `code.css`.
    for line_no in 1..=line_count {
        gutter = gutter.child(div().child(line_no.to_string()));
    }

    gutter
        .id(gutter_id)
        .debug_selector(move || gutter_debug.to_string())
}

enum SourceScroll {
    Wrap,
    Scroll(Option<ScrollHandle>),
}

fn build_source_element(
    id: &ElementId,
    code: SharedString,
    runs: Vec<(Range<usize>, HighlightStyle)>,
    scroll: SourceScroll,
    theme: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<gpui::Div> {
    let zero = zero_length(theme);
    let source_id: ElementId = (id.clone(), "source").into();
    let source_debug = source_id.clone();
    let code_a11y = code.clone();
    let styled_code = if runs.is_empty() {
        StyledText::new(code)
    } else {
        StyledText::new(code).with_highlights(runs)
    };

    let mut source_el = div()
        .flex_1()
        .min_w(zero)
        .text_left()
        .text_color(theme.color(Token::CodeFg));
    if let Some(pad_y) = theme.length(Token::Space3) {
        source_el = pad_block(source_el, pad_y);
    }
    if let Some(pad_x) = theme.length(Token::Space4) {
        source_el = pad_inline(source_el, pad_x);
    }
    if let Some(mono) = theme.font_family(Token::FontFamilyMono) {
        source_el = source_el.font_family(mono);
    }
    if let Some(size) = theme.length(Token::FontSizeSm) {
        source_el = source_el.text_size(size);
    }
    if let Some(lh) = line_height(theme, Token::LineHeightSnug) {
        source_el = source_el.line_height(lh);
    }
    let is_scroll = matches!(scroll, SourceScroll::Scroll(_));
    if is_scroll {
        source_el = source_el.flex().flex_row().whitespace_nowrap();
    }

    let mut stateful_source = source_el
        .id(source_id.clone())
        .debug_selector(move || source_debug.to_string())
        .role(Role::Code)
        .aria_label(code_a11y);
    if let SourceScroll::Scroll(scroll_handle) = scroll {
        stateful_source = attach_horizontal_scroll(
            &source_id,
            stateful_source.overflow_x_scroll().overflow_y_hidden(),
            HorizontalScrollConfig {
                scroll_handle,
                focus_handle: None,
                direction: Direction::Ltr,
            },
            theme,
            window,
            cx,
        );
    }

    if is_scroll {
        stateful_source.child(div().flex_shrink_0().child(styled_code))
    } else {
        stateful_source.child(styled_code)
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let zero = zero_length(theme);
        let runs = self
            .language
            .as_deref()
            .map_or_default(|lang| highlight_runs(&self.code, lang, theme));

        let mut shell = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w(zero)
            .overflow_hidden()
            .bg(theme.color(Token::CodeBg))
            .text_color(theme.color(Token::CodeFg))
            .border_color(theme.color(Token::CodeBorderDefault));

        if let Some(border_w) = theme
            .theme_length(ThemeToken::BorderWidthSurface)
            .or_else(|| theme.length(Token::BorderWidthThin))
        {
            shell = shell.border(border_w);
        }
        if let Some(radius) = theme.length(Token::RadiusLg) {
            shell = shell.rounded(radius);
        }
        if let Some(lh) = line_height(theme, Token::LineHeightSnug) {
            shell = shell.line_height(lh);
        }

        if self.language.is_some() || self.copyable {
            shell = shell.child(build_header_bar(
                &self.id,
                self.language.as_ref(),
                self.copyable,
                &self.code,
                self.copy_label,
                self.copy_focus_handle.as_ref(),
                theme,
            ));
        }

        // Source code and its line-number gutter stay LTR in every document.
        let mut body = div().flex().flex_row().w_full().min_w(zero);
        if self.show_line_numbers {
            let line_count = self.code.split('\n').count().max(1);
            body = body.child(build_gutter(&self.id, line_count, theme));
        }
        let scroll = if self.scroll {
            SourceScroll::Scroll(self.scroll_handle)
        } else {
            SourceScroll::Wrap
        };
        body = body.child(build_source_element(
            &self.id, self.code, runs, scroll, theme, window, cx,
        ));

        shell = shell.child(body);
        shell.style().refine(&self.refinement);

        let region_label = if let Some(label) = self.accessible_label {
            SharedString::from(label.to_string())
        } else if let Some(lang) = self.language {
            SharedString::from(format!("{lang} code"))
        } else {
            SharedString::new_static("Code block")
        };
        let id_for_debug = self.id.clone();
        shell
            .id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::Region)
            .aria_label(region_label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;
    use gpui::{Context, Render, TestAppContext};

    struct SourceStyleProbe {
        scroll: bool,
        captured_overflow_x: std::rc::Rc<std::cell::Cell<Option<gpui::Overflow>>>,
        captured_overflow_y: std::rc::Rc<std::cell::Cell<Option<gpui::Overflow>>>,
        captured_white_space: std::rc::Rc<std::cell::Cell<Option<gpui::WhiteSpace>>>,
    }

    impl Render for SourceStyleProbe {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::new(Scheme::Light);
            let id = ElementId::from("unit-cb");
            let scroll = if self.scroll {
                SourceScroll::Scroll(None)
            } else {
                SourceScroll::Wrap
            };
            let mut el = build_source_element(
                &id,
                SharedString::from("let x = 1;"),
                Vec::new(),
                scroll,
                theme,
                window,
                cx,
            );
            self.captured_overflow_x.set(el.style().overflow.x);
            self.captured_overflow_y.set(el.style().overflow.y);
            self.captured_white_space.set(el.style().text.white_space);
            el
        }
    }

    #[gpui::test]
    fn code_block_scroll_sets_horizontal_scroll_overflow_and_nowrap(cx: &mut TestAppContext) {
        let wrap_x = std::rc::Rc::new(std::cell::Cell::new(None));
        let wrap_ws = std::rc::Rc::new(std::cell::Cell::new(None));
        let (_v1, wrapped_view) = cx.add_window_view(|_, _| SourceStyleProbe {
            scroll: false,
            captured_overflow_x: std::rc::Rc::clone(&wrap_x),
            captured_overflow_y: std::rc::Rc::new(std::cell::Cell::new(None)),
            captured_white_space: std::rc::Rc::clone(&wrap_ws),
        });
        wrapped_view.run_until_parked();
        assert_eq!(wrap_x.get(), None);
        assert_eq!(wrap_ws.get(), None);

        let scrolled_x = std::rc::Rc::new(std::cell::Cell::new(None));
        let scrolled_y = std::rc::Rc::new(std::cell::Cell::new(None));
        let scrolled_ws = std::rc::Rc::new(std::cell::Cell::new(None));
        let (_v2, scrolled_view) = cx.add_window_view(|_, _| SourceStyleProbe {
            scroll: true,
            captured_overflow_x: std::rc::Rc::clone(&scrolled_x),
            captured_overflow_y: std::rc::Rc::clone(&scrolled_y),
            captured_white_space: std::rc::Rc::clone(&scrolled_ws),
        });
        scrolled_view.run_until_parked();
        assert_eq!(scrolled_x.get(), Some(gpui::Overflow::Scroll));
        assert_eq!(scrolled_y.get(), Some(gpui::Overflow::Hidden));
        assert_eq!(scrolled_ws.get(), Some(gpui::WhiteSpace::Nowrap));
    }
}
