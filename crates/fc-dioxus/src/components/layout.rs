//! Layout primitives from layout.css: stack, cluster, auto grid, centre, container,
//! sidebar, horizontal scroller, truncation and line clamping.
//!
//! Each primitive renders one element whose tag the author picks with [`HtmlTag`], so a
//! cluster of list items can be a real `<ul>` and a stack of sections a `<main>`.
use crate::{
    components::utilities::{Utility, UtilityList},
    core::{
        attrs::{component_attributes, full_text_title, truncated_attribute},
        text::{AccessibleName, Clipped},
    },
    prelude::*,
};

const STACK: Bem = Bem::new("fc-stack");
const CLUSTER: Bem = Bem::new("fc-cluster");
const GRID_AUTO: Bem = Bem::new("fc-grid-auto");
const CENTER: Bem = Bem::new("fc-center");
const CONTAINER: Bem = Bem::new("fc-container");
const SIDEBAR: Bem = Bem::new("fc-sidebar");
const SCROLL_X: Bem = Bem::new("fc-scroll-x");
const TRUNCATE: Bem = Bem::new("fc-truncate");
const CLAMP_2: Bem = Bem::new("fc-clamp-2");
const CLAMP_3: Bem = Bem::new("fc-clamp-3");

/// The element a layout primitive or [`Text`](crate::prelude::Text) renders. Semantics
/// stay with the author without a stringly typed tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum HtmlTag {
    /// `<div>`, the default for layout.
    #[default]
    Div,
    /// `<span>`, for inline content.
    Span,
    /// `<p>`.
    P,
    /// `<section>`.
    Section,
    /// `<article>`.
    Article,
    /// `<aside>`.
    Aside,
    /// `<header>`.
    Header,
    /// `<footer>`.
    Footer,
    /// `<main>`.
    Main,
    /// `<nav>`.
    Nav,
    /// `<ul>`.
    Ul,
    /// `<ol>`.
    Ol,
    /// `<li>`.
    Li,
    /// `<strong>`.
    Strong,
    /// `<em>`.
    Em,
    /// `<small>`.
    Small,
    /// `<code>`.
    Code,
    /// `<pre>`.
    Pre,
    /// `<h1>`. A heading's rank is its place in the outline; give it a
    /// [`TypeRole`](crate::prelude::TypeRole) when it should look smaller than its rank.
    H1,
    /// `<h2>`.
    H2,
    /// `<h3>`.
    H3,
    /// `<h4>`.
    H4,
    /// `<h5>`.
    H5,
    /// `<h6>`.
    H6,
}

/// Render `children` in the element `tag` names, with `attributes` spread onto it.
pub(crate) fn tagged(tag: HtmlTag, attributes: Spread, children: Element) -> Element {
    match tag {
        HtmlTag::Div => rsx! { div { ..attributes, {children} } },
        HtmlTag::Span => rsx! { span { ..attributes, {children} } },
        HtmlTag::P => rsx! { p { ..attributes, {children} } },
        HtmlTag::Section => rsx! { section { ..attributes, {children} } },
        HtmlTag::Article => rsx! { article { ..attributes, {children} } },
        HtmlTag::Aside => rsx! { aside { ..attributes, {children} } },
        HtmlTag::Header => rsx! { header { ..attributes, {children} } },
        HtmlTag::Footer => rsx! { footer { ..attributes, {children} } },
        HtmlTag::Main => rsx! { main { ..attributes, {children} } },
        HtmlTag::Nav => rsx! { nav { ..attributes, {children} } },
        HtmlTag::Ul => rsx! { ul { ..attributes, {children} } },
        HtmlTag::Ol => rsx! { ol { ..attributes, {children} } },
        HtmlTag::Li => rsx! { li { ..attributes, {children} } },
        HtmlTag::Strong => rsx! { strong { ..attributes, {children} } },
        HtmlTag::Em => rsx! { em { ..attributes, {children} } },
        HtmlTag::Small => rsx! { small { ..attributes, {children} } },
        HtmlTag::Code => rsx! { code { ..attributes, {children} } },
        HtmlTag::Pre => rsx! { pre { ..attributes, {children} } },
        HtmlTag::H1 => rsx! { h1 { ..attributes, {children} } },
        HtmlTag::H2 => rsx! { h2 { ..attributes, {children} } },
        HtmlTag::H3 => rsx! { h3 { ..attributes, {children} } },
        HtmlTag::H4 => rsx! { h4 { ..attributes, {children} } },
        HtmlTag::H5 => rsx! { h5 { ..attributes, {children} } },
        HtmlTag::H6 => rsx! { h6 { ..attributes, {children} } },
    }
}

/// Upstream classes, then utilities, then the consumer's own.
fn classes(base: ClassList, utilities: &[Utility], class: Option<&str>) -> ClassList {
    base.with(UtilityList(utilities).to_string()).extend(class)
}

fc_modifier! {
    /// The gap between a stack's children, on the spacing scale.
    pub enum StackGap for STACK {
        /// `--fc-space-4`.
        Default => None,
        /// No gap.
        S0 => "0",
        /// `--fc-space-1`.
        S1 => "1",
        /// `--fc-space-2`.
        S2 => "2",
        /// `--fc-space-3`.
        S3 => "3",
        /// `--fc-space-4`, stated explicitly.
        S4 => "4",
        /// `--fc-space-6`.
        S6 => "6",
        /// `--fc-space-8`.
        S8 => "8",
    }
}
fc_modifier! { enum StackFlow for STACK { Block => None, Inline => "inline" } }

/// Children spaced evenly on the block axis, or along a wrapping row when `inline`.
#[component]
pub fn Stack(
    /// Space between children.
    #[props(default)]
    gap: StackGap,
    /// Lay children out in a wrapping row instead of a column.
    #[props(default)]
    inline: bool,
    /// The element to render.
    #[props(default)]
    tag: HtmlTag,
    /// Utility classes, after the layout classes.
    #[props(default)]
    utilities: Vec<Utility>,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
    /// Additional global attributes.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let flow = if inline {
        StackFlow::Inline
    } else {
        StackFlow::Block
    };
    let base = ClassList::new(STACK.block())
        .with_modifier(STACK, gap)
        .with_modifier(STACK, flow);
    let attributes =
        component_attributes(attributes, classes(base, &utilities, class.as_deref()), &[]);
    tagged(tag, attributes, children)
}

fc_modifier! {
    /// The gap between a cluster's items, on the spacing scale.
    pub enum ClusterGap for CLUSTER {
        /// `--fc-space-3`.
        Default => None,
        /// No gap.
        S0 => "0",
        /// `--fc-space-1`.
        S1 => "1",
        /// `--fc-space-2`.
        S2 => "2",
        /// `--fc-space-3`, stated explicitly.
        S3 => "3",
        /// `--fc-space-4`.
        S4 => "4",
        /// `--fc-space-6`.
        S6 => "6",
    }
}
fc_modifier! {
    /// Where a cluster's items sit along the row.
    pub enum ClusterJustify for CLUSTER {
        /// Packed at the inline start.
        Start => None,
        /// Centred.
        Center => "center",
        /// Packed at the inline end.
        End => "end",
        /// First and last items at the edges, the rest spread between.
        Between => "between",
    }
}
fc_modifier! {
    /// How a cluster's items align across the row.
    pub enum ClusterAlign for CLUSTER {
        /// Centred on the cross axis.
        Center => None,
        /// Aligned to the top of the row.
        Top => "top",
        /// Stretched to the row's height.
        Stretch => "stretch",
    }
}
fc_modifier! { enum ClusterFlow for CLUSTER { Block => None, Inline => "inline" } }

/// Items that stay together on a row while there is room and wrap when there is not.
/// `inline` keeps the cluster inside a line of text: an icon and its label in a title.
#[component]
pub fn Cluster(
    /// Space between items.
    #[props(default)]
    gap: ClusterGap,
    /// Placement along the row.
    #[props(default)]
    justify: ClusterJustify,
    /// Alignment across the row.
    #[props(default)]
    align: ClusterAlign,
    /// Render as an inline-level box inside surrounding text.
    #[props(default)]
    inline: bool,
    /// The element to render.
    #[props(default)]
    tag: HtmlTag,
    /// Utility classes, after the layout classes.
    #[props(default)]
    utilities: Vec<Utility>,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
    /// Additional global attributes.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let flow = if inline {
        ClusterFlow::Inline
    } else {
        ClusterFlow::Block
    };
    let base = ClassList::new(CLUSTER.block())
        .with_modifier(CLUSTER, gap)
        .with_modifier(CLUSTER, justify)
        .with_modifier(CLUSTER, align)
        .with_modifier(CLUSTER, flow);
    let attributes =
        component_attributes(attributes, classes(base, &utilities, class.as_deref()), &[]);
    tagged(tag, attributes, children)
}

fc_modifier! {
    /// The gap between auto grid cells, on the spacing scale.
    pub enum GridAutoGap for GRID_AUTO {
        /// `--fc-space-4`.
        Default => None,
        /// No gap.
        S0 => "0",
        /// `--fc-space-2`.
        S2 => "2",
        /// `--fc-space-4`, stated explicitly.
        S4 => "4",
        /// `--fc-space-6`.
        S6 => "6",
    }
}
fc_modifier! {
    /// The narrowest a cell may become before the grid drops a column.
    pub enum GridAutoMin for GRID_AUTO {
        /// 16rem.
        Default => None,
        /// 12rem, for small cards.
        Dense => "dense",
        /// 24rem, for wide panels.
        Wide => "wide",
    }
}

/// A grid whose column count follows the available width, with no breakpoints.
#[component]
pub fn GridAuto(
    /// Space between cells.
    #[props(default)]
    gap: GridAutoGap,
    /// Minimum cell width.
    #[props(default)]
    min: GridAutoMin,
    /// The element to render.
    #[props(default)]
    tag: HtmlTag,
    /// Utility classes, after the layout classes.
    #[props(default)]
    utilities: Vec<Utility>,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
    /// Additional global attributes.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = ClassList::new(GRID_AUTO.block())
        .with_modifier(GRID_AUTO, gap)
        .with_modifier(GRID_AUTO, min);
    let attributes =
        component_attributes(attributes, classes(base, &utilities, class.as_deref()), &[]);
    tagged(tag, attributes, children)
}

/// Content centred on both axes, with centred text.
#[component]
pub fn Center(
    /// The element to render.
    #[props(default)]
    tag: HtmlTag,
    /// Utility classes, after the layout classes.
    #[props(default)]
    utilities: Vec<Utility>,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
    /// Additional global attributes.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = ClassList::new(CENTER.block());
    let attributes =
        component_attributes(attributes, classes(base, &utilities, class.as_deref()), &[]);
    tagged(tag, attributes, children)
}

fc_modifier! {
    /// A container's maximum measure.
    pub enum ContainerWidth for CONTAINER {
        /// 80rem.
        Default => None,
        /// 48rem, for reading.
        Narrow => "narrow",
        /// 90rem.
        Wide => "wide",
    }
}

/// Centred content with a maximum measure and inline padding.
#[component]
pub fn Container(
    /// Maximum measure.
    #[props(default)]
    width: ContainerWidth,
    /// The element to render.
    #[props(default)]
    tag: HtmlTag,
    /// Utility classes, after the layout classes.
    #[props(default)]
    utilities: Vec<Utility>,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
    /// Additional global attributes.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = ClassList::new(CONTAINER.block()).with_modifier(CONTAINER, width);
    let attributes =
        component_attributes(attributes, classes(base, &utilities, class.as_deref()), &[]);
    tagged(tag, attributes, children)
}

/// A narrow side column and a main column that collapse to one when space runs out.
/// Put the main content in [`SidebarMain`]; every other child is a side column.
#[component]
pub fn Sidebar(
    /// The element to render.
    #[props(default)]
    tag: HtmlTag,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
    /// Additional global attributes.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let attributes = component_attributes(
        attributes,
        ClassList::new(SIDEBAR.block()).extend(class.as_deref()),
        &[],
    );
    tagged(tag, attributes, children)
}

/// The main column of a [`Sidebar`], which takes the remaining space.
#[component]
pub fn SidebarMain(
    /// The element to render.
    #[props(default)]
    tag: HtmlTag,
    children: Element,
) -> Element {
    tagged(
        tag,
        Spread::from(vec![Attribute::new(
            "class",
            SIDEBAR.element("main"),
            None,
            false,
        )]),
        children,
    )
}

fc_modifier! { enum ScrollBar for SCROLL_X { Visible => None, Hidden => "hide" } }

/// A horizontally scrolling row that snaps to its children. A scroll region must be
/// reachable by keyboard, so it is focusable and named (WCAG 2.1.1).
#[component]
pub fn ScrollX(
    /// The region's accessible name.
    label: AccessibleName,
    /// Hide the scrollbar; the region still scrolls by touch, wheel and keyboard.
    #[props(default)]
    hide_scrollbar: bool,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
    /// Additional global attributes.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let bar = if hide_scrollbar {
        ScrollBar::Hidden
    } else {
        ScrollBar::Visible
    };
    let classes = ClassList::new(SCROLL_X.block())
        .with_modifier(SCROLL_X, bar)
        .extend(class.as_deref());
    let attributes = component_attributes(attributes, classes, &["role", "aria-label", "tabindex"]);
    rsx! {
        div { role: "region", aria_label: label.to_string(), tabindex: 0, ..attributes, {children} }
    }
}

/// One line of text cut with an ellipsis by the CSS. Truncation is declared with
/// `data-fc-truncated`, and the full value stays reachable as the element's title.
#[component]
pub fn Truncate(
    /// The text; give [`Clipped::lines`] with one line to declare that it may be cut.
    text: Clipped,
    /// The element to render. A block by default: the ellipsis needs a box with
    /// a width, which an inline element in normal flow does not have.
    #[props(default)]
    tag: HtmlTag,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
) -> Element {
    let mut attributes = vec![Attribute::new(
        "class",
        ClassList::new(TRUNCATE.block())
            .extend(class.as_deref())
            .to_string(),
        None,
        false,
    )];
    attributes.extend(Vec::from(truncated_attribute(&text)));
    attributes.extend(Vec::from(full_text_title(&text)));
    let shown = text.shown();
    tagged(tag, Spread::from(attributes), rsx! { "{shown}" })
}

/// How many lines a [`Clamp`] shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ClampLines {
    /// Two lines.
    #[default]
    Two,
    /// Three lines.
    Three,
}

/// Text clamped to a number of lines. The full text stays in the DOM, and the element
/// declares `data-fc-truncated` because the CSS may cut it.
#[component]
pub fn Clamp(
    /// The full text.
    text: String,
    /// Lines to show.
    #[props(default)]
    lines: ClampLines,
    /// The element to render.
    #[props(default = HtmlTag::P)]
    tag: HtmlTag,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
) -> Element {
    let (bem, count) = match lines {
        ClampLines::Two => (CLAMP_2, 2),
        ClampLines::Three => (CLAMP_3, 3),
    };
    let clipped = Clipped::lines(text, count);
    let mut attributes = vec![Attribute::new(
        "class",
        ClassList::new(bem.block())
            .extend(class.as_deref())
            .to_string(),
        None,
        false,
    )];
    attributes.extend(Vec::from(truncated_attribute(&clipped)));
    let shown = clipped.shown();
    tagged(tag, Spread::from(attributes), rsx! { "{shown}" })
}
