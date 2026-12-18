//! Term and value metadata lists from `description-list.css`.

use crate::{
    AccessibleName, ActiveTheme, Token,
    core::{
        styling::{
            DL_COMPACT_VALUE_MIN_REMS, DL_TERM_SIZE_REMS, DL_VALUE_MIN_REMS, gap_axes, layout_rems,
            row_direction, tabular_nums, text_end, text_start, zero_length,
        },
        surface::{SurfaceContext, active_surface},
    },
};
use gpui::{
    AnyElement, App, ElementId, IntoElement, Refineable, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*,
};

/// How terms sit relative to their values, matching `.fc-dl` and `.fc-dl--*` in
/// `description-list.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum DescriptionLayout {
    /// Term and detail side by side, wrapping when the container narrows.
    #[default]
    Columns,
    /// Term above detail at every width (`.fc-dl--stacked`).
    Stacked,
    /// Each term as wide as its words, with details aligned to the inline-end edge
    /// (`.fc-dl--compact`).
    Compact,
}

impl DescriptionLayout {
    /// Every description-list layout variant.
    pub const ALL: &'static [Self] = &[Self::Columns, Self::Stacked, Self::Compact];
}

/// One term/detail entry in a [`DescriptionList`], matching `.fc-dl__item`,
/// `dt`, `dd`, and `.fc-dl__num`.
pub struct DescriptionItem {
    term: SharedString,
    detail: SharedString,
    detail_element: Option<AnyElement>,
    numeric: bool,
}

impl DescriptionItem {
    /// Creates a term/detail pair whose accessible text matches `term` and `detail`.
    #[must_use]
    pub fn new(term: impl Into<SharedString>, detail: impl Into<SharedString>) -> Self {
        Self {
            term: term.into(),
            detail: detail.into(),
            detail_element: None,
            numeric: false,
        }
    }

    /// Uses tabular lining figures (`.fc-dl__num`) for numeric values.
    #[must_use]
    pub fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    /// Replaces the rendered detail child with a custom element while keeping the
    /// text passed to [`DescriptionItem::new`] as its accessible label.
    #[must_use]
    pub fn detail_element(mut self, element: impl IntoElement) -> Self {
        self.detail_element = Some(element.into_any_element());
        self
    }
}

/// A key/value metadata list matching `.fc-dl` in `description-list.css`.
///
/// Exposes [`Role::DescriptionList`] on the container, [`Role::Term`] on each
/// term, and [`Role::Definition`] on each detail.
#[derive(IntoElement)]
pub struct DescriptionList {
    id: ElementId,
    layout: DescriptionLayout,
    divided: bool,
    accessible_label: Option<AccessibleName>,
    items: Vec<DescriptionItem>,
    refinement: StyleRefinement,
}

impl DescriptionList {
    /// Creates an empty description list with the default [`DescriptionLayout::Columns`]
    /// layout.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            layout: DescriptionLayout::Columns,
            divided: false,
            accessible_label: None,
            items: Vec::new(),
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets how terms and details are arranged.
    #[must_use]
    pub fn layout(mut self, layout: DescriptionLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Adds hairline dividers and extra spacing between items (`.fc-dl--divided`).
    #[must_use]
    pub fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }

    /// Sets an accessible name for the description list container.
    #[must_use]
    pub fn accessible_label(mut self, label: AccessibleName) -> Self {
        self.accessible_label = Some(label);
        self
    }

    /// Appends one [`DescriptionItem`].
    #[must_use]
    pub fn item(mut self, item: DescriptionItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`DescriptionItem`]s.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = DescriptionItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl Styled for DescriptionList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

struct DescriptionRowCtx<'a> {
    list_id: &'a ElementId,
    layout: DescriptionLayout,
    divided: bool,
    theme: crate::Theme,
    surface: SurfaceContext,
}

fn build_term_box(
    row_ctx: &DescriptionRowCtx<'_>,
    index: usize,
    term: SharedString,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    #[cfg(not(feature = "testing"))]
    let _ = cx;
    let theme = row_ctx.theme;
    let direction = theme.direction();
    let zero = zero_length(theme);
    let term_id: ElementId = (row_ctx.list_id.clone(), format!("term-{index}")).into();
    let term_debug = term_id.clone();
    let term_a11y = term.clone();
    #[cfg(feature = "testing")]
    crate::core::surface::record_resolved_text_color(cx, &term_id, row_ctx.surface.muted);

    let mut term_box = text_start(div(), direction)
        .min_w(zero)
        .max_w_full()
        .text_color(row_ctx.surface.muted)
        .font_weight(theme.font_weight(Token::FontWeightMedium));
    match row_ctx.layout {
        DescriptionLayout::Columns => {
            term_box = term_box.flex_shrink_0();
            if let Some(term_w) = layout_rems(theme, DL_TERM_SIZE_REMS) {
                term_box = term_box.flex_basis(term_w);
            }
        }
        DescriptionLayout::Stacked => {
            term_box = term_box.w_full();
        }
        DescriptionLayout::Compact => {
            term_box = term_box.flex_shrink_0();
        }
    }

    term_box
        .id(term_id)
        .debug_selector(move || term_debug.to_string())
        .role(Role::Term)
        .aria_label(term_a11y)
        .child(term)
}

fn build_detail_box(
    row_ctx: &DescriptionRowCtx<'_>,
    index: usize,
    detail: SharedString,
    detail_element: Option<AnyElement>,
    numeric: bool,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    #[cfg(not(feature = "testing"))]
    let _ = cx;
    let theme = row_ctx.theme;
    let direction = theme.direction();
    let zero = zero_length(theme);
    let detail_id: ElementId = (row_ctx.list_id.clone(), format!("detail-{index}")).into();
    let detail_debug = detail_id.clone();
    let detail_a11y = detail.clone();
    #[cfg(feature = "testing")]
    crate::core::surface::record_resolved_text_color(cx, &detail_id, row_ctx.surface.fg);

    let mut detail_box = match row_ctx.layout {
        DescriptionLayout::Compact => text_end(div(), direction),
        DescriptionLayout::Columns | DescriptionLayout::Stacked => text_start(div(), direction),
    }
    .min_w(zero)
    .m(zero)
    .text_color(row_ctx.surface.fg);
    match row_ctx.layout {
        DescriptionLayout::Columns => {
            detail_box = detail_box.flex_1();
            if let Some(val_min) = layout_rems(theme, DL_VALUE_MIN_REMS) {
                detail_box = detail_box.flex_basis(val_min);
            }
        }
        DescriptionLayout::Stacked => {
            detail_box = detail_box.w_full();
        }
        DescriptionLayout::Compact => {
            detail_box = detail_box.flex_1();
            if let Some(val_min) = layout_rems(theme, DL_COMPACT_VALUE_MIN_REMS) {
                detail_box = detail_box.flex_basis(val_min);
            }
        }
    }
    if numeric {
        detail_box = tabular_nums(detail_box);
    }

    let base = detail_box
        .id(detail_id)
        .debug_selector(move || detail_debug.to_string())
        .role(Role::Definition)
        .aria_label(detail_a11y);
    match detail_element {
        Some(custom) => base.child(custom),
        None => base.child(detail),
    }
}

fn render_description_item(
    row_ctx: &DescriptionRowCtx<'_>,
    index: usize,
    item: DescriptionItem,
    is_last: bool,
    cx: &mut App,
) -> gpui::Div {
    let theme = row_ctx.theme;
    let direction = theme.direction();
    let zero = zero_length(theme);
    let mut row = match row_ctx.layout {
        DescriptionLayout::Stacked => {
            let mut col = div().flex().flex_col().w_full().min_w(zero);
            if let Some(row_gap) = theme.length(Token::Space05) {
                col = col.gap(row_gap);
            }
            col
        }
        DescriptionLayout::Columns | DescriptionLayout::Compact => {
            let mut horizontal =
                row_direction(div().flex().flex_wrap().w_full().min_w(zero), direction);
            if let (Some(col_gap), Some(row_gap)) =
                (theme.length(Token::Space4), theme.length(Token::Space05))
            {
                horizontal = gap_axes(horizontal, col_gap, row_gap);
            }
            horizontal
        }
    };

    if row_ctx.divided && !is_last {
        row = row.border_color(theme.color(Token::ColorBorderSubtle));
        if let Some(pad_end) = theme.length(Token::Space3) {
            row = row.pb(pad_end);
        }
        if let Some(border_w) = theme.length(Token::BorderWidthThin) {
            row = row.border_b(border_w);
        }
    }

    let term_el = build_term_box(row_ctx, index, item.term, cx);
    let detail_el = build_detail_box(
        row_ctx,
        index,
        item.detail,
        item.detail_element,
        item.numeric,
        cx,
    );
    row.child(term_el).child(detail_el)
}

impl RenderOnce for DescriptionList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let surface = active_surface(cx, theme);
        let zero = zero_length(theme);
        let item_count = self.items.len();

        let mut list = div().flex().flex_col().w_full().min_w(zero).m(zero);
        let gap_token = if self.divided {
            Token::Space3
        } else {
            Token::Space2
        };
        if let Some(gap) = theme.length(gap_token) {
            list = list.gap(gap);
        }
        if let Some(font_size) = theme.length(Token::FontSizeSm) {
            list = list.text_size(font_size);
        }

        let row_ctx = DescriptionRowCtx {
            list_id: &self.id,
            layout: self.layout,
            divided: self.divided,
            theme,
            surface,
        };
        for (index, item) in self.items.into_iter().enumerate() {
            let is_last = index + 1 == item_count;
            list = list.child(render_description_item(&row_ctx, index, item, is_last, cx));
        }

        list.style().refine(&self.refinement);
        let id_for_debug = self.id.clone();
        let mut container = list
            .id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::DescriptionList);
        if let Some(label) = self.accessible_label {
            container = container.aria_label(SharedString::from(label.to_string()));
        }
        container
    }
}
