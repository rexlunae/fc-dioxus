//! Inline citation markers and source lists from `citation.css`.

use crate::{
    AccessibleName, ActiveTheme, IconName, Theme, Token,
    components::icon::IconSize,
    core::{
        icons::icon_svg_colored,
        keys::activation_button,
        styling::{
            CITATION_SOURCE_INDEX_SIZE_REMS, CITATION_SOURCE_MIN_WIDTH_REMS, CITE_BOX_EM,
            CITE_FONT_SIZE_EM, CITE_LINE_HEIGHT, CITE_MARGIN_INLINE_EM, CITE_PAD_INLINE_EM,
            focus_ring_shadows, layout_rems, margin_inline, pad_block, pad_inline,
            relative_line_height, row_direction, scaled_length, tabular_nums, text_start,
            zero_length,
        },
    },
};
use gpui::{
    App, Bounds, ClickEvent, ElementId, FocusHandle, IntoElement, KeyboardClickEvent, Refineable,
    RenderOnce, Role, SharedString, Stateful, StyleRefinement, Styled, Window, div, prelude::*,
};
use std::rc::Rc;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// An inline numbered citation marker (`.fc-cite`), or a source card entry when
/// placed inside a [`CitationList`] (`.fc-source` / `.fc-source__link`).
///
/// Exposes [`Role::Link`] with the accessible name `"Source <index>: <label>"`
/// so assistive technology always receives the source title rather than a bare
/// numeral.
#[derive(IntoElement)]
pub struct Citation {
    id: ElementId,
    index: u32,
    label: SharedString,
    source: Option<SharedString>,
    icon: Option<IconName>,
    highlighted: bool,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
    refinement: StyleRefinement,
}

impl Citation {
    /// Creates an inline citation marker for `index` naming `label`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, index: u32, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            index,
            label: label.into(),
            source: None,
            icon: None,
            highlighted: false,
            focus_handle: None,
            on_click: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the source domain or location shown beneath the title in [`CitationList`]
    /// (`.fc-source__domain`).
    #[must_use]
    pub fn source(mut self, source: impl Into<SharedString>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Sets a decorative leading icon shown alongside the citation in [`CitationList`]
    /// (`.fc-source__icon`).
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Highlights the source entry as the active citation target (`.fc-source:target`).
    #[must_use]
    pub fn highlighted(mut self, highlighted: bool) -> Self {
        self.highlighted = highlighted;
        self
    }

    /// Tracks an explicit [`FocusHandle`] on the citation link.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// Runs `handler` when the citation is activated via pointer click or keyboard
    /// `Enter` / `Space`.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// The accessible link label (`"Source <index>: <label>"`).
    #[must_use]
    pub fn accessible_label_text(&self) -> String {
        format!("Source {}: {}", self.index, self.label)
    }

    fn render_source_card(self, theme: Theme) -> Stateful<gpui::Div> {
        let direction = theme.direction();
        let zero = zero_length(theme);
        let focus_ring = focus_ring_shadows(theme);
        let a11y_label = SharedString::from(self.accessible_label_text());

        let item_id: ElementId = (self.id.clone(), "item").into();
        let item_debug = item_id.clone();
        let mut item = div().min_w(zero).flex_1();
        if let Some(min_w) = layout_rems(theme, CITATION_SOURCE_MIN_WIDTH_REMS) {
            item = item.min_w(min_w);
        }
        if let Some(radius) = theme.length(Token::RadiusLg) {
            item = item.rounded(radius);
        }
        if self.highlighted {
            item = item.bg(theme.color(Token::ColorAccentBgSubtle));
        }

        let card_bg = if self.highlighted {
            theme.color(Token::ColorAccentBgSubtle)
        } else {
            theme.color(Token::ColorBgSurface)
        };
        let border_default = theme.color(Token::ColorBorderSubtle);
        let border_hover = theme.color(Token::ColorBorderStrong);

        let mut link = row_direction(div().flex().items_center().w_full().min_w(zero), direction)
            .bg(card_bg)
            .text_color(theme.color(Token::ColorTextDefault))
            .border_color(border_default)
            .cursor_pointer();
        if let Some(gap) = theme.length(Token::Space2) {
            link = link.gap(gap);
        }
        if let Some(pad_y) = theme.length(Token::Space2) {
            link = pad_block(link, pad_y);
        }
        if let Some(pad_x) = theme.length(Token::Space3) {
            link = pad_inline(link, pad_x);
        }
        if let Some(thin) = theme.length(Token::BorderWidthThin) {
            link = link.border(thin);
        }
        if let Some(radius) = theme.length(Token::RadiusLg) {
            link = link.rounded(radius);
        }

        let index_size = layout_rems(theme, CITATION_SOURCE_INDEX_SIZE_REMS).unwrap_or(zero);
        if let Some(icon_name) = self.icon {
            link = link.child(build_source_icon(icon_name, index_size, theme));
        }
        link = link
            .child(build_source_index_badge(
                &self.id, self.index, index_size, theme,
            ))
            .child(build_source_text_column(
                &self.id,
                self.label,
                self.source,
                theme,
            ));
        link.style().refine(&self.refinement);

        let link_id = self.id;
        let link_debug = link_id.clone();
        let interactive = attach_citation_interaction(
            link.id(link_id)
                .debug_selector(move || link_debug.to_string())
                .role(Role::Link)
                .aria_label(a11y_label)
                .hover(move |s| s.border_color(border_hover))
                .focus_visible(move |s| s.shadow(focus_ring)),
            self.focus_handle.as_ref(),
            self.on_click,
        );

        item.id(item_id)
            .debug_selector(move || item_debug.to_string())
            .role(Role::ListItem)
            .child(interactive)
    }
}

fn build_source_icon(
    icon_name: IconName,
    index_size: gpui::AbsoluteLength,
    theme: Theme,
) -> gpui::Div {
    let direction = theme.direction();
    let zero = zero_length(theme);
    let icon_len = IconSize::Sm.length(theme).unwrap_or(zero);
    let mut icon_wrap = div()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .w(index_size)
        .h(index_size);
    if let Some(radius) = theme.length(Token::RadiusMd) {
        icon_wrap = icon_wrap.rounded(radius);
    }
    icon_wrap.child(icon_svg_colored(
        icon_name,
        icon_len,
        Some(theme.color(Token::ColorTextMuted)),
        direction,
    ))
}

fn build_source_index_badge(
    id: &ElementId,
    index: u32,
    index_size: gpui::AbsoluteLength,
    theme: Theme,
) -> Stateful<gpui::Div> {
    let index_id: ElementId = (id.clone(), "index").into();
    let index_debug = index_id.clone();
    let mut index_box = tabular_nums(
        div()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w(index_size)
            .h(index_size)
            .bg(theme.color(Token::ColorBgMuted))
            .text_color(theme.color(Token::ColorTextMuted))
            .font_weight(theme.font_weight(Token::FontWeightSemibold)),
    );
    if let Some(radius) = theme.length(Token::RadiusMd) {
        index_box = index_box.rounded(radius);
    }
    if let Some(size) = theme.length(Token::FontSizeXs) {
        index_box = index_box.text_size(size);
    }
    index_box
        .id(index_id)
        .debug_selector(move || index_debug.to_string())
        .child(index.to_string())
}

fn build_source_text_column(
    id: &ElementId,
    label: SharedString,
    source: Option<SharedString>,
    theme: Theme,
) -> gpui::Div {
    let direction = theme.direction();
    let zero = zero_length(theme);
    let mut text_col = div().flex().flex_col().flex_1().min_w(zero);
    let title_id: ElementId = (id.clone(), "title").into();
    let title_debug = title_id.clone();
    let mut title_el = text_start(div(), direction)
        .min_w(zero)
        .truncate()
        .font_weight(theme.font_weight(Token::FontWeightMedium));
    if let Some(size) = theme.length(Token::FontSizeSm) {
        title_el = title_el.text_size(size);
    }
    text_col = text_col.child(
        title_el
            .id(title_id)
            .debug_selector(move || title_debug.to_string())
            .child(label),
    );

    if let Some(domain) = source {
        let mut domain_el = text_start(div(), direction)
            .min_w(zero)
            .truncate()
            .text_color(theme.color(Token::ColorTextMuted));
        if let Some(size) = theme.length(Token::FontSizeXs) {
            domain_el = domain_el.text_size(size);
        }
        text_col = text_col.child(domain_el.child(domain));
    }

    text_col
}

impl Styled for Citation {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

fn attach_citation_interaction(
    mut interactive: Stateful<gpui::Div>,
    focus_handle: Option<&FocusHandle>,
    handler: Option<ClickHandler>,
) -> Stateful<gpui::Div> {
    if let Some(handle) = focus_handle {
        interactive = interactive.track_focus(handle);
    } else {
        interactive = interactive.focusable().tab_stop(true);
    }

    if let Some(handler) = handler {
        let click_handler = Rc::clone(&handler);
        let key_handler = handler;
        interactive = interactive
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
            });
    }
    interactive
}

impl RenderOnce for Citation {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let hover_surface = theme.color(Token::ColorAccentBgSubtle);
        let hover_ink = theme.color(Token::ColorAccentText);
        let focus_ring = focus_ring_shadows(theme);
        let a11y_label = SharedString::from(self.accessible_label_text());

        let mut cite = tabular_nums(
            div()
                .flex()
                .items_center()
                .justify_center()
                .bg(theme.color(Token::ColorBgMuted))
                .text_color(theme.color(Token::ColorTextMuted))
                .font_weight(theme.font_weight(Token::FontWeightSemibold))
                .line_height(relative_line_height(CITE_LINE_HEIGHT))
                .cursor_pointer(),
        );
        if let Some(font_size) = scaled_length(theme, Token::FontSizeMd, CITE_FONT_SIZE_EM) {
            cite = cite.text_size(font_size);
        }
        if let Some(box_size) = scaled_length(theme, Token::FontSizeMd, CITE_BOX_EM) {
            cite = cite.min_w(box_size).h(box_size);
        }
        if let Some(mx) = scaled_length(theme, Token::FontSizeMd, CITE_MARGIN_INLINE_EM) {
            cite = margin_inline(cite, mx);
        }
        if let Some(pad_x) = scaled_length(theme, Token::FontSizeMd, CITE_PAD_INLINE_EM) {
            cite = pad_inline(cite, pad_x);
        }
        if let Some(radius) = theme.length(Token::RadiusFull) {
            cite = cite.rounded(radius);
        }

        cite = cite.child(self.index.to_string());
        cite.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        attach_citation_interaction(
            cite.id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .role(Role::Link)
                .aria_label(a11y_label)
                .hover(move |s| s.bg(hover_surface).text_color(hover_ink))
                .focus_visible(move |s| s.shadow(focus_ring)),
            self.focus_handle.as_ref(),
            self.on_click,
        )
    }
}

/// An ordered list of cited sources matching `.fc-sources` in `citation.css`.
///
/// Exposes [`Role::List`] named `"Sources"` by default, and renders each added
/// [`Citation`] as a `.fc-source` list item card.
#[derive(IntoElement)]
pub struct CitationList {
    id: ElementId,
    label: Option<AccessibleName>,
    items: Vec<Citation>,
    refinement: StyleRefinement,
}

impl CitationList {
    /// Creates an empty source list with default accessible name `"Sources"`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            items: Vec::new(),
            refinement: StyleRefinement::default(),
        }
    }

    /// Overrides the list's accessible name (defaults to `"Sources"`).
    #[must_use]
    pub fn label(mut self, label: AccessibleName) -> Self {
        self.label = Some(label);
        self
    }

    /// Appends one cited source entry.
    #[must_use]
    pub fn item(mut self, citation: Citation) -> Self {
        self.items.push(citation);
        self
    }

    /// Appends multiple cited source entries.
    #[must_use]
    pub fn items(mut self, citations: impl IntoIterator<Item = Citation>) -> Self {
        self.items.extend(citations);
        self
    }
}

impl Styled for CitationList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for CitationList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let zero = zero_length(theme);

        let mut list = row_direction(div().flex().flex_wrap().w_full().min_w(zero), direction)
            .m(zero)
            .p(zero);
        if let Some(gap) = theme.length(Token::Space2) {
            list = list.gap(gap);
        }

        for citation in self.items {
            list = list.child(citation.render_source_card(theme));
        }

        list.style().refine(&self.refinement);
        let a11y_label = self.label.map_or_else(
            || SharedString::new_static("Sources"),
            |name| SharedString::from(name.to_string()),
        );
        let id_for_debug = self.id.clone();
        list.id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::List)
            .aria_label(a11y_label)
    }
}
