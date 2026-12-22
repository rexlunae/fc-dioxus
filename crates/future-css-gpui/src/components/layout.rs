//! Direction-agnostic layout primitives from `layout.css`.

use crate::{
    AccessibleName, ActiveTheme, Clipped, Direction, Token,
    components::utilities::Surface,
    core::{
        a11y::{AUTO_ID_CLAMP, auto_element_id},
        keys::{HorizontalScrollConfig, attach_horizontal_scroll},
        styling::{
            CONTAINER_DEFAULT_REMS, CONTAINER_NARROW_REMS, CONTAINER_WIDE_REMS,
            GRID_AUTO_DEFAULT_REMS, GRID_AUTO_DENSE_REMS, GRID_AUTO_WIDE_REMS, RATIO_LANDSCAPE,
            RATIO_PORTRAIT, RATIO_SQUARE, RATIO_STANDARD, RATIO_WIDE, SIDEBAR_DEFAULT_BASIS_REMS,
            SIDEBAR_MAIN_GROW, full_fraction, justify_end, justify_start, layout_rems, pad_inline,
            row_direction, zero_length,
        },
        surface::{SurfaceContext, SurfaceScope},
    },
};
use gpui::{
    AbsoluteLength, AnyElement, App, ElementId, FocusHandle, IntoElement, ParentElement,
    Refineable, RenderOnce, Role, ScrollHandle, StyleRefinement, Styled, Window, div, prelude::*,
};
use std::panic::Location;

/// Gap between children in a [`Stack`], matching `.fc-stack--*` in `layout.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum StackGap {
    /// `--fc-space-4`.
    #[default]
    Default,
    /// No gap (`--fc-space-0`).
    S0,
    /// `--fc-space-1`.
    S1,
    /// `--fc-space-2`.
    S2,
    /// `--fc-space-3`.
    S3,
    /// `--fc-space-4`, stated explicitly.
    S4,
    /// `--fc-space-6`.
    S6,
    /// `--fc-space-8`.
    S8,
}

impl StackGap {
    /// Every stack gap step.
    pub const ALL: &'static [Self] = &[
        Self::Default,
        Self::S0,
        Self::S1,
        Self::S2,
        Self::S3,
        Self::S4,
        Self::S6,
        Self::S8,
    ];

    /// The spacing [`Token`] for this gap step.
    #[must_use]
    pub const fn token(self) -> Token {
        match self {
            Self::Default | Self::S4 => Token::Space4,
            Self::S0 => Token::Space0,
            Self::S1 => Token::Space1,
            Self::S2 => Token::Space2,
            Self::S3 => Token::Space3,
            Self::S6 => Token::Space6,
            Self::S8 => Token::Space8,
        }
    }
}

/// Uniformly spaced vertical stack (or wrapping horizontal row when `inline`), matching `.fc-stack`.
#[derive(IntoElement)]
pub struct Stack {
    id: Option<ElementId>,
    gap: StackGap,
    inline: bool,
    align: Option<ClusterAlign>,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Stack {
    /// A vertical stack with `--fc-space-4` gap.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            gap: StackGap::Default,
            inline: false,
            align: None,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the gap between children.
    #[must_use]
    pub fn gap(mut self, gap: StackGap) -> Self {
        self.gap = gap;
        self
    }

    /// Lays children out in a wrapping row instead of a column (`.fc-stack--inline`).
    #[must_use]
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// Sets cross-axis alignment (defaults to centered when `inline` is true).
    #[must_use]
    pub fn align(mut self, align: ClusterAlign) -> Self {
        self.align = Some(align);
        self
    }
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Stack {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Stack {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Stack {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let mut el = div().flex().min_w(zero_length(theme));
        if self.inline {
            el = row_direction(el, direction).flex_wrap();
            el = self.align.unwrap_or(ClusterAlign::Center).apply(el);
        } else {
            el = el.flex_col();
            if let Some(align) = self.align {
                el = align.apply(el);
            }
        }
        if let Some(gap) = theme.length(self.gap.token()) {
            el = el.gap(gap);
        }
        el.style().refine(&self.refinement);
        el = el.children(self.children);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Gap between items in a [`Cluster`] or [`Inline`], matching `.fc-cluster--*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ClusterGap {
    /// `--fc-space-3`.
    #[default]
    Default,
    /// No gap (`--fc-space-0`).
    S0,
    /// `--fc-space-1`.
    S1,
    /// `--fc-space-2`.
    S2,
    /// `--fc-space-3`, stated explicitly.
    S3,
    /// `--fc-space-4`.
    S4,
    /// `--fc-space-6`.
    S6,
}

impl ClusterGap {
    /// Every cluster gap step.
    pub const ALL: &'static [Self] = &[
        Self::Default,
        Self::S0,
        Self::S1,
        Self::S2,
        Self::S3,
        Self::S4,
        Self::S6,
    ];

    /// The spacing [`Token`] for this gap step.
    #[must_use]
    pub const fn token(self) -> Token {
        match self {
            Self::Default | Self::S3 => Token::Space3,
            Self::S0 => Token::Space0,
            Self::S1 => Token::Space1,
            Self::S2 => Token::Space2,
            Self::S4 => Token::Space4,
            Self::S6 => Token::Space6,
        }
    }
}

/// Main-axis justification for [`Cluster`] and [`Inline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ClusterJustify {
    /// Packed at inline-start (left in LTR, right in RTL).
    #[default]
    Start,
    /// Centred along the row.
    Center,
    /// Packed at inline-end (right in LTR, left in RTL).
    End,
    /// First and last items at the edges, the rest distributed between.
    Between,
}

impl ClusterJustify {
    pub(crate) fn apply<E: Styled>(self, el: E, direction: Direction) -> E {
        match self {
            Self::Start => justify_start(el, direction),
            Self::Center => el.justify_center(),
            Self::End => justify_end(el, direction),
            Self::Between => el.justify_between(),
        }
    }
}

/// Cross-axis alignment for [`Cluster`] and [`Inline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ClusterAlign {
    /// Centred across the row.
    #[default]
    Center,
    /// Aligned to the top edge.
    Top,
    /// Stretched to the row height.
    Stretch,
}

impl ClusterAlign {
    pub(crate) fn apply<E: Styled>(self, el: E) -> E {
        match self {
            Self::Center => el.items_center(),
            Self::Top => el.items_start(),
            Self::Stretch => el.items_stretch(),
        }
    }
}

/// Wrapping horizontal group of items that mirrors automatically in RTL (`.fc-cluster`).
#[derive(IntoElement)]
pub struct Cluster {
    id: Option<ElementId>,
    gap: ClusterGap,
    justify: ClusterJustify,
    align: ClusterAlign,
    inline: bool,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Cluster {
    /// A wrapping cluster with `--fc-space-3` gap, start-packed and vertically centered.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            gap: ClusterGap::Default,
            justify: ClusterJustify::Start,
            align: ClusterAlign::Center,
            inline: false,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the gap between items.
    #[must_use]
    pub fn gap(mut self, gap: ClusterGap) -> Self {
        self.gap = gap;
        self
    }

    /// Sets main-axis justification.
    #[must_use]
    pub fn justify(mut self, justify: ClusterJustify) -> Self {
        self.justify = justify;
        self
    }

    /// Sets cross-axis alignment.
    #[must_use]
    pub fn align(mut self, align: ClusterAlign) -> Self {
        self.align = align;
        self
    }

    /// Marks the cluster as inline (`fc-cluster--inline` parity with fc-dioxus).
    #[must_use]
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }
}

impl Default for Cluster {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Cluster {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Cluster {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Cluster {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let mut el = row_direction(div().flex().flex_wrap(), direction).min_w(zero_length(theme));
        if let Some(gap) = theme.length(self.gap.token()) {
            el = el.gap(gap);
        }
        el = self.justify.apply(el, direction);
        el = self.align.apply(el);
        if self.inline {
            el = el.flex_shrink_0();
        }
        el.style().refine(&self.refinement);
        el = el.children(self.children);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Direction-aware horizontal row that stays on a single line by default.
#[derive(IntoElement)]
pub struct Inline {
    id: Option<ElementId>,
    gap: ClusterGap,
    justify: ClusterJustify,
    align: ClusterAlign,
    wrap: bool,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Inline {
    /// A single-line horizontal row with `--fc-space-2` gap.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            gap: ClusterGap::S2,
            justify: ClusterJustify::Start,
            align: ClusterAlign::Center,
            wrap: false,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the gap between items.
    #[must_use]
    pub fn gap(mut self, gap: ClusterGap) -> Self {
        self.gap = gap;
        self
    }

    /// Sets main-axis justification.
    #[must_use]
    pub fn justify(mut self, justify: ClusterJustify) -> Self {
        self.justify = justify;
        self
    }

    /// Sets cross-axis alignment.
    #[must_use]
    pub fn align(mut self, align: ClusterAlign) -> Self {
        self.align = align;
        self
    }

    /// Allows items to wrap onto additional lines when space runs out.
    #[must_use]
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
}

impl Default for Inline {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Inline {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Inline {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Inline {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let mut el = row_direction(div().flex(), direction).min_w(zero_length(theme));
        if self.wrap {
            el = el.flex_wrap();
        }
        if let Some(gap) = theme.length(self.gap.token()) {
            el = el.gap(gap);
        }
        el = self.justify.apply(el, direction);
        el = self.align.apply(el);
        el.style().refine(&self.refinement);
        el = el.children(self.children);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Gap between [`GridAuto`] cells, matching `.fc-grid-auto--*` in `layout.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum GridAutoGap {
    /// `--fc-space-4`.
    #[default]
    Default,
    /// No gap (`--fc-space-0`).
    S0,
    /// `--fc-space-2`.
    S2,
    /// `--fc-space-4`, stated explicitly.
    S4,
    /// `--fc-space-6`.
    S6,
}

impl GridAutoGap {
    /// Every auto-grid gap step.
    pub const ALL: &'static [Self] = &[Self::Default, Self::S0, Self::S2, Self::S4, Self::S6];

    /// The spacing [`Token`] for this gap step.
    #[must_use]
    pub const fn token(self) -> Token {
        match self {
            Self::Default | Self::S4 => Token::Space4,
            Self::S0 => Token::Space0,
            Self::S2 => Token::Space2,
            Self::S6 => Token::Space6,
        }
    }
}

/// Minimum cell width for [`GridAuto`], matching `.fc-grid-auto--dense` / `--wide`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum GridAutoMin {
    /// Standard 16rem minimum width.
    #[default]
    Default,
    /// Compact 12rem minimum width for small cards.
    Dense,
    /// Generous 24rem minimum width for wide panels.
    Wide,
}

impl GridAutoMin {
    /// Every minimum cell width preset.
    pub const ALL: &'static [Self] = &[Self::Default, Self::Dense, Self::Wide];

    fn resolve(self, theme: crate::Theme) -> Option<AbsoluteLength> {
        let mult = match self {
            Self::Default => GRID_AUTO_DEFAULT_REMS,
            Self::Dense => GRID_AUTO_DENSE_REMS,
            Self::Wide => GRID_AUTO_WIDE_REMS,
        };
        layout_rems(theme, mult)
    }
}

/// Auto-fitting responsive grid without breakpoints (`.fc-grid-auto`).
///
/// By default cells wrap using `flex_wrap` with a minimum basis from [`GridAutoMin`]
/// so columns flow naturally in both LTR and RTL. Call [`GridAuto::columns`] to lock
/// an explicit column track count.
#[derive(IntoElement)]
pub struct GridAuto {
    id: Option<ElementId>,
    gap: GridAutoGap,
    min: GridAutoMin,
    columns: Option<u16>,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl GridAuto {
    /// An auto-fitting grid with `--fc-space-4` gap and `16rem` minimum cell width.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            gap: GridAutoGap::Default,
            min: GridAutoMin::Default,
            columns: None,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the gap between grid cells.
    #[must_use]
    pub fn gap(mut self, gap: GridAutoGap) -> Self {
        self.gap = gap;
        self
    }

    /// Sets the minimum cell width preset before wrapping.
    #[must_use]
    pub fn min(mut self, min: GridAutoMin) -> Self {
        self.min = min;
        self
    }

    /// Locks the grid to an explicit column count via gpui's CSS grid layout.
    #[must_use]
    pub fn columns(mut self, columns: u16) -> Self {
        self.columns = Some(columns.max(1));
        self
    }
}

impl Default for GridAuto {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for GridAuto {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for GridAuto {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for GridAuto {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let zero = zero_length(theme);
        let mut el = if let Some(cols) = self.columns {
            let mut grid = div().grid().grid_cols(cols).w_full().min_w(zero);
            if direction == Direction::Rtl {
                let cols_usize = usize::from(cols);
                for (index, child) in self.children.into_iter().enumerate() {
                    let row =
                        i16::try_from((index / cols_usize).saturating_add(1)).unwrap_or(i16::MAX);
                    let col_offset = index % cols_usize;
                    let col = i16::try_from(cols_usize.saturating_sub(col_offset)).unwrap_or(1);
                    grid = grid.child(div().row_start(row).col_start(col).min_w(zero).child(child));
                }
            } else {
                grid = grid.children(self.children);
            }
            grid
        } else {
            let basis = self.min.resolve(theme);
            let mut row = row_direction(div().flex().flex_wrap(), direction)
                .w_full()
                .min_w(zero);
            for child in self.children {
                let mut cell = div().flex_grow_1().min_w(zero).max_w(full_fraction());
                if let Some(basis) = basis {
                    cell = cell.flex_basis(basis);
                }
                row = row.child(cell.child(child));
            }
            row
        };
        if let Some(gap) = theme.length(self.gap.token()) {
            el = el.gap(gap);
        }
        el.style().refine(&self.refinement);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Two-column sidebar + main layout that wraps to a single column when narrow (`.fc-sidebar`).
#[derive(IntoElement)]
pub struct SidebarLayout {
    id: Option<ElementId>,
    sidebar: Option<AnyElement>,
    main: Option<AnyElement>,
    gap: StackGap,
    sidebar_end: bool,
    sidebar_basis: Option<AbsoluteLength>,
    refinement: StyleRefinement,
}

impl SidebarLayout {
    /// An empty sidebar layout with `--fc-space-4` gap and `20rem` sidebar basis.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            sidebar: None,
            main: None,
            gap: StackGap::S4,
            sidebar_end: false,
            sidebar_basis: None,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the narrow sidebar column content.
    #[must_use]
    pub fn sidebar(mut self, sidebar: impl IntoElement) -> Self {
        self.sidebar = Some(sidebar.into_any_element());
        self
    }

    /// Sets the flexible main column content.
    #[must_use]
    pub fn main(mut self, main: impl IntoElement) -> Self {
        self.main = Some(main.into_any_element());
        self
    }

    /// Sets the gap between columns.
    #[must_use]
    pub fn gap(mut self, gap: StackGap) -> Self {
        self.gap = gap;
        self
    }

    /// Places the sidebar at inline-end instead of inline-start.
    #[must_use]
    pub fn sidebar_end(mut self, sidebar_end: bool) -> Self {
        self.sidebar_end = sidebar_end;
        self
    }

    /// Overrides the sidebar's `20rem` default flex basis using a theme-derived length.
    #[must_use]
    pub fn sidebar_basis(mut self, basis: AbsoluteLength) -> Self {
        self.sidebar_basis = Some(basis);
        self
    }
}

impl Default for SidebarLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for SidebarLayout {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for SidebarLayout {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let zero = zero_length(theme);
        let mut el = row_direction(div().flex().flex_wrap(), theme.direction())
            .w_full()
            .min_w(zero);
        if let Some(gap) = theme.length(self.gap.token()) {
            el = el.gap(gap);
        }

        let basis = self
            .sidebar_basis
            .or_else(|| layout_rems(theme, SIDEBAR_DEFAULT_BASIS_REMS));
        let side_box = self.sidebar.map(|sidebar| {
            let mut side = div().flex_grow_1().min_w(zero).child(sidebar);
            if let Some(basis) = basis {
                side = side.flex_basis(basis);
            }
            side
        });
        let main_box = self.main.map(|main| {
            div()
                .flex_grow(SIDEBAR_MAIN_GROW)
                .flex_basis(zero)
                .min_w(zero)
                .child(main)
        });
        if self.sidebar_end {
            if let Some(main_col) = main_box {
                el = el.child(main_col);
            }
            if let Some(side_col) = side_box {
                el = el.child(side_col);
            }
        } else {
            if let Some(side_col) = side_box {
                el = el.child(side_col);
            }
            if let Some(main_col) = main_box {
                el = el.child(main_col);
            }
        }

        el.style().refine(&self.refinement);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Maximum measure of a [`Container`], matching `.fc-container--*` in `layout.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ContainerWidth {
    /// Standard `80rem` maximum width.
    #[default]
    Default,
    /// Reading width (`48rem`).
    Narrow,
    /// Wide workspace (`90rem`).
    Wide,
}

impl ContainerWidth {
    /// Every container width preset.
    pub const ALL: &'static [Self] = &[Self::Default, Self::Narrow, Self::Wide];

    fn resolve(self, theme: crate::Theme) -> Option<AbsoluteLength> {
        let mult = match self {
            Self::Default => CONTAINER_DEFAULT_REMS,
            Self::Narrow => CONTAINER_NARROW_REMS,
            Self::Wide => CONTAINER_WIDE_REMS,
        };
        layout_rems(theme, mult)
    }
}

/// Centred container with a maximum measure and inline padding (`.fc-container`).
#[derive(IntoElement)]
pub struct Container {
    id: Option<ElementId>,
    width: ContainerWidth,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Container {
    /// A container with `80rem` maximum measure and `--fc-space-4` inline padding.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            width: ContainerWidth::Default,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the maximum measure preset.
    #[must_use]
    pub fn width(mut self, width: ContainerWidth) -> Self {
        self.width = width;
        self
    }
}

impl Default for Container {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Container {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Container {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Container {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let mut el = div().w_full().mx_auto();
        if let Some(max_w) = self.width.resolve(theme) {
            el = el.max_w(max_w);
        }
        if let Some(pad) = theme.length(Token::Space4) {
            el = pad_inline(el, pad);
        }
        el.style().refine(&self.refinement);
        el = el.children(self.children);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Content centred on both axes with centred text (`.fc-center`).
#[derive(IntoElement)]
pub struct Center {
    id: Option<ElementId>,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Center {
    /// A centred layout box.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Default for Center {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Center {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Center {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Center {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut el = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center();
        el.style().refine(&self.refinement);
        el = el.children(self.children);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Vertically centred principal section with optional top and bottom bands.
#[derive(IntoElement)]
pub struct Cover {
    id: Option<ElementId>,
    top: Option<AnyElement>,
    center: Option<AnyElement>,
    bottom: Option<AnyElement>,
    gap: StackGap,
    padded: bool,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Cover {
    /// A full-height cover layout with `--fc-space-4` gap and padding.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            top: None,
            center: None,
            bottom: None,
            gap: StackGap::S4,
            padded: true,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the top band pinned to the block start.
    #[must_use]
    pub fn top(mut self, top: impl IntoElement) -> Self {
        self.top = Some(top.into_any_element());
        self
    }

    /// Sets the principal vertically centred band.
    #[must_use]
    pub fn center(mut self, center: impl IntoElement) -> Self {
        self.center = Some(center.into_any_element());
        self
    }

    /// Sets the bottom band pinned to the block end.
    #[must_use]
    pub fn bottom(mut self, bottom: impl IntoElement) -> Self {
        self.bottom = Some(bottom.into_any_element());
        self
    }

    /// Sets the gap between bands.
    #[must_use]
    pub fn gap(mut self, gap: StackGap) -> Self {
        self.gap = gap;
        self
    }

    /// Controls whether `--fc-space-4` outer padding is applied.
    #[must_use]
    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
        self
    }
}

impl Default for Cover {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Cover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Cover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Cover {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let mut el = div().flex().flex_col().w_full().min_h_full();
        if let Some(gap) = theme.length(self.gap.token()) {
            el = el.gap(gap);
        }
        if self.padded
            && let Some(pad) = theme.length(Token::Space4)
        {
            el = el.p(pad);
        }
        if let Some(top) = self.top {
            el = el.child(top);
        }
        if self.center.is_some() || !self.children.is_empty() {
            let mut mid = div().my_auto().flex().flex_col();
            if let Some(gap) = theme.length(self.gap.token()) {
                mid = mid.gap(gap);
            }
            if let Some(center) = self.center {
                mid = mid.child(center);
            }
            mid = mid.children(self.children);
            el = el.child(mid);
        }
        if let Some(bottom) = self.bottom {
            el = el.child(bottom);
        }
        el.style().refine(&self.refinement);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Aspect-ratio preset for [`Frame`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum FrameRatio {
    /// `1:1` square.
    Square,
    /// `4:3` standard frame.
    Standard,
    /// `16:9` landscape frame.
    #[default]
    Landscape,
    /// `21:9` ultrawide frame.
    Wide,
    /// `3:4` portrait frame.
    Portrait,
}

impl FrameRatio {
    /// Every preset aspect ratio.
    pub const ALL: &'static [Self] = &[
        Self::Square,
        Self::Standard,
        Self::Landscape,
        Self::Wide,
        Self::Portrait,
    ];

    /// Width divided by height for this ratio.
    #[must_use]
    pub const fn ratio(self) -> f32 {
        match self {
            Self::Square => RATIO_SQUARE,
            Self::Standard => RATIO_STANDARD,
            Self::Landscape => RATIO_LANDSCAPE,
            Self::Wide => RATIO_WIDE,
            Self::Portrait => RATIO_PORTRAIT,
        }
    }
}

/// Aspect-ratio cropping container for media and previews.
#[derive(IntoElement)]
pub struct Frame {
    id: Option<ElementId>,
    ratio: FrameRatio,
    custom_ratio: Option<f32>,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Frame {
    /// A `16:9` clipping container.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            ratio: FrameRatio::Landscape,
            custom_ratio: None,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets a preset aspect ratio.
    #[must_use]
    pub fn ratio(mut self, ratio: FrameRatio) -> Self {
        self.ratio = ratio;
        self.custom_ratio = None;
        self
    }

    /// Overrides the preset with a custom positive `width / height` ratio.
    #[must_use]
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        if ratio.is_finite() && ratio > 0.0 {
            self.custom_ratio = Some(ratio);
        }
        self
    }
}

impl Default for Frame {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Frame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Frame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Frame {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let ratio = self.custom_ratio.unwrap_or_else(|| self.ratio.ratio());
        let mut el = div()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .w_full()
            .aspect_ratio(ratio);
        el.style().refine(&self.refinement);
        el = el.children(self.children);
        if let Some(id) = self.id {
            el.id(id).into_any_element()
        } else {
            el.into_any_element()
        }
    }
}

/// Padded, surface-backed container using `Theme` fill, border, and radius tokens.
#[derive(IntoElement)]
pub struct SurfaceBox {
    id: Option<ElementId>,
    surface: Surface,
    padding: StackGap,
    bordered: bool,
    rounded: bool,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl SurfaceBox {
    /// A bordered, rounded surface box with `--fc-space-4` padding.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            surface: Surface::Surface,
            padding: StackGap::S4,
            bordered: true,
            rounded: true,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets an element id.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the surface token fill and elevation.
    #[must_use]
    pub fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }

    /// Sets inner padding on the spacing scale.
    #[must_use]
    pub fn padding(mut self, padding: StackGap) -> Self {
        self.padding = padding;
        self
    }

    /// Controls whether the subtle border is drawn (`--fc-border-width-thin`).
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Controls whether `--fc-radius-md` corners are applied.
    #[must_use]
    pub fn rounded(mut self, rounded: bool) -> Self {
        self.rounded = rounded;
        self
    }
}

impl Default for SurfaceBox {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for SurfaceBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for SurfaceBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for SurfaceBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let mut el = self.surface.apply(
            div().text_color(theme.color(Token::ColorTextDefault)),
            theme,
        );
        if let Some(pad) = theme.length(self.padding.token()) {
            el = el.p(pad);
        }
        if self.bordered
            && let Some(width) = theme.length(Token::BorderWidthThin)
        {
            el = el
                .border(width)
                .border_color(theme.color(Token::ColorBorderSubtle));
        }
        if self.rounded
            && let Some(radius) = theme.length(Token::RadiusMd)
        {
            el = el.rounded(radius);
        }
        el.style().refine(&self.refinement);
        el = el.children(self.children);
        let context = SurfaceContext::default_for(theme);
        if let Some(id) = self.id {
            SurfaceScope::new(context, el.id(id)).into_any_element()
        } else {
            SurfaceScope::new(context, el).into_any_element()
        }
    }
}

/// Horizontally scrolling named region reachable by keyboard (`.fc-scroll-x`).
#[derive(IntoElement)]
pub struct ScrollX {
    id: ElementId,
    label: AccessibleName,
    hide_scrollbar: bool,
    scroll_handle: Option<ScrollHandle>,
    focus_handle: Option<FocusHandle>,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ScrollX {
    /// Creates a focusable, named horizontal scroll region.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: AccessibleName) -> Self {
        Self {
            id: id.into(),
            label,
            hide_scrollbar: false,
            scroll_handle: None,
            focus_handle: None,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Mirrors `.fc-scroll-x--hide` while keeping keyboard and wheel scrolling active.
    #[must_use]
    pub fn hide_scrollbar(mut self, hide: bool) -> Self {
        self.hide_scrollbar = hide;
        self
    }

    /// Tracks an explicit [`ScrollHandle`] instead of allocating keyed state.
    #[must_use]
    pub fn scroll_handle(mut self, handle: ScrollHandle) -> Self {
        self.scroll_handle = Some(handle);
        self
    }

    /// Tracks an explicit [`FocusHandle`] on the scroll region (tab stop is forced on).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }
}

impl ParentElement for ScrollX {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ScrollX {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for ScrollX {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let inner = justify_start(
            row_direction(div().flex().flex_shrink_0().min_w_full(), direction),
            direction,
        )
        .children(self.children);
        let id = self.id;
        let mut el = div()
            .id(id.clone())
            .role(Role::Region)
            .aria_label(self.label.to_string())
            .flex()
            .flex_row()
            .min_w(zero_length(theme))
            .overflow_x_scroll()
            .overflow_y_hidden();
        if self.hide_scrollbar {
            el = el.scrollbar_width(zero_length(theme));
        }
        el.style().refine(&self.refinement);
        let el = attach_horizontal_scroll(
            &id,
            el,
            HorizontalScrollConfig {
                scroll_handle: self.scroll_handle,
                focus_handle: self.focus_handle.as_ref(),
                direction,
            },
            theme,
            window,
            cx,
        );
        el.child(inner)
    }
}

/// Line count for [`Clamp`], matching `.fc-clamp-2` and `.fc-clamp-3` in `layout.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ClampLines {
    /// Two lines.
    #[default]
    Two,
    /// Three lines.
    Three,
}

/// Multi-line clamped text (`.fc-clamp-2` / `.fc-clamp-3`).
///
/// Automatically receives a stable [`Role::Label`] node carrying the full
/// untruncated text via `aria_label` even when [`Clamp::id`] is omitted.
#[derive(IntoElement)]
pub struct Clamp {
    id: Option<ElementId>,
    caller: &'static Location<'static>,
    text: Clipped,
    lines: ClampLines,
    refinement: StyleRefinement,
}

impl Clamp {
    /// Creates clamped text defaulting to two lines.
    #[track_caller]
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            id: None,
            caller: Location::caller(),
            text: Clipped::lines(text, 2),
            lines: ClampLines::Two,
            refinement: StyleRefinement::default(),
        }
    }

    /// Overrides the auto-generated element id for this clamped text node.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets how many lines to display before truncating.
    #[must_use]
    pub fn lines(mut self, lines: ClampLines) -> Self {
        self.lines = lines;
        self
    }
}

impl Styled for Clamp {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Clamp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let count = match self.lines {
            ClampLines::Two => 2,
            ClampLines::Three => 3,
        };
        let mut el = div().min_w(zero_length(theme)).line_clamp(count);
        el.style().refine(&self.refinement);
        let full = self.text.full_text().to_owned();
        el = el.child(full.clone());
        let id = self
            .id
            .unwrap_or_else(|| auto_element_id(AUTO_ID_CLAMP, self.caller, window, cx));
        el.id(id).role(Role::Label).aria_label(full)
    }
}
