//! The frame of an application that fills its window, from app.css: the window, a page
//! with one title bar, and panes beside it.
use super::layout::{tagged, HtmlTag};
use crate::{
    core::{
        assets,
        attrs::{clipped_attributes, component_attributes},
        measure::{custom_property, CustomProperty},
    },
    prelude::*,
    theme::use_stylesheets,
};
const APP: Bem = Bem::new("fc-app");
const PAGE: Bem = Bem::new("fc-page");
const PAGE_HEADER: Bem = Bem::new("fc-page__header");
const PAGE_BODY: Bem = Bem::new("fc-page__body");
const PANE: Bem = Bem::new("fc-pane");
const PANE_HEADER: Bem = Bem::new("fc-pane__header");
fc_modifier! { enum HeaderTint for PAGE_HEADER { Plain => None, Accent => "accent" } }
fc_modifier! { enum BodyFlow for PAGE_BODY { Scroll => None, Fill => "fill" } }
fc_modifier! {
    /// Which side of the page a [`Pane`] is on. Its border faces the page.
    pub enum PaneSide for PANE {
        /// Before the page: a list to choose from, a second navigation.
        Start => None,
        /// After the page: details of what is open.
        End => "end",
    }
}
fc_modifier! { enum PaneSurface for PANE { Subtle => None, Plain => "plain" } }
fc_modifier! { enum PaneWidth for PANE { Given => None, Fixed => "fixed" } }
fc_modifier! { enum PaneHeaderSize for PANE_HEADER { Bar => None, Compact => "compact" } }

/// Whether a [`NavSidebar`] is the frame's own, directly in an [`AppFrame`], which a
/// narrow frame turns into a drawer, or a second navigation inside an [`AppMain`] or
/// [`AppColumns`].
#[derive(Clone, Copy)]
pub(crate) struct FrameSidebar(pub(crate) bool);

/// The class of the scrim a frame's own sidebar lays over the page as a drawer.
pub(crate) fn scrim_class() -> String {
    APP.element("scrim")
}

fn stylesheet() -> Element {
    rsx! { if use_stylesheets() { document::Stylesheet { href: assets::COMPONENTS_APP_CSS } } }
}

/// The window: navigation beside an [`AppMain`] column. It is as tall as the viewport
/// and never scrolls; a [`Page`]'s body and a [`Pane`]'s body do.
#[component]
pub fn AppFrame(
    /// The frame's block size as a CSS length, for a frame embedded in something
    /// shorter than the viewport, such as a panel or a demo.
    #[props(default)]
    block_size: Option<String>,
    /// Keys nothing inside handled, for shortcuts that work anywhere in the window.
    /// Give the frame `tabindex: "-1"` and focus it once mounted, so keys reach it
    /// before the user has focused a control.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(default)] onmounted: Option<EventHandler<MountedEvent>>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut attributes = component_attributes(
        attributes,
        ClassList::new(APP.block()).extend(class.as_deref()),
        &["style"],
    );
    if let Some(block_size) = &block_size {
        attributes.push(custom_property(CustomProperty::AppBlockSize, block_size));
    }
    use_context_provider(|| FrameSidebar(true));
    rsx! {
        {stylesheet()}
        div {
            onkeydown: move |event| if let Some(onkeydown) = onkeydown { onkeydown.call(event); },
            onmounted: move |event| if let Some(onmounted) = onmounted { onmounted.call(event); },
            ..attributes,
            {children}
        }
    }
}

/// The column beside the navigation, or beside a pane in [`AppColumns`]. Banners go
/// first and an [`AppView`] fills what they leave; a [`Page`] can also sit in it
/// directly.
#[component]
pub fn AppMain(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let attributes = component_attributes(
        attributes,
        ClassList::new(&APP.element("main")).extend(class.as_deref()),
        &[],
    );
    // A navigation inside the column is a second one, never the frame's drawer.
    use_context_provider(|| FrameSidebar(false));
    rsx! { div { ..attributes, {children} } }
}

/// The part of an [`AppMain`] the current view fills. It is the document's `<main>`
/// unless `tag` says otherwise, which a second frame on one page must.
#[component]
pub fn AppView(
    #[props(default = HtmlTag::Main)] tag: HtmlTag,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let attributes = component_attributes(
        attributes,
        ClassList::new(&APP.element("view")).extend(class.as_deref()),
        &[],
    );
    tagged(tag, attributes, children)
}

/// A view divided into columns: a second navigation or a fixed [`Pane`], then an
/// [`AppMain`].
#[component]
pub fn AppColumns(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let attributes = component_attributes(
        attributes,
        ClassList::new(&APP.element("columns")).extend(class.as_deref()),
        &[],
    );
    // Its navigation is a second one, even straight inside a frame.
    use_context_provider(|| FrameSidebar(false));
    rsx! { div { ..attributes, {children} } }
}

/// One view: a single title bar over a scrolling body.
///
/// The title is the page's `<h1>` and names the section. It is one line; give
/// [`Clipped::lines`] with one line for a title that comes from data, so its elision is
/// declared and the full text stays reachable. A list to choose from or details of what
/// is open belong in a [`Pane`] beside the page, not in a second bar.
#[component]
pub fn Page(
    title: Clipped,
    /// A decorative icon on a tile before the title.
    #[props(default)]
    mark: Option<Element>,
    /// A short status beside the title: a count, a state.
    #[props(default)]
    detail: Option<Element>,
    /// Back and forward controls, before the heading.
    #[props(default)]
    nav: Option<Element>,
    /// Controls at the end of the bar.
    #[props(default)]
    actions: Option<Element>,
    /// Tint the bar with the accent.
    #[props(default)]
    accent: bool,
    /// Give the whole body to content that lays itself out and scrolls its own parts,
    /// such as a split or a transcript, instead of padding and scrolling it.
    #[props(default)]
    fill: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let id = use_id();
    let attributes = component_attributes(
        attributes,
        ClassList::new(PAGE.block()).extend(class.as_deref()),
        &["aria-labelledby"],
    );
    let header = ClassList::new(PAGE_HEADER.block())
        .with_modifier(
            PAGE_HEADER,
            if accent {
                HeaderTint::Accent
            } else {
                HeaderTint::Plain
            },
        )
        .to_string();
    let body = ClassList::new(PAGE_BODY.block())
        .with_modifier(
            PAGE_BODY,
            if fill {
                BodyFlow::Fill
            } else {
                BodyFlow::Scroll
            },
        )
        .to_string();
    let shown = title.shown();
    rsx! {
        {stylesheet()}
        section { aria_labelledby: "{id}", ..attributes,
            header { class: header,
                if let Some(nav) = nav { div { class: PAGE.element("nav"), {nav} } }
                div { class: PAGE.element("heading"),
                    if let Some(mark) = mark { span { class: PAGE.element("mark"), aria_hidden: "true", {mark} } }
                    h1 { class: PAGE.element("title"), id: "{id}", ..clipped_attributes(&title), "{shown}" }
                    if let Some(detail) = detail { span { class: PAGE.element("detail"), {detail} } }
                }
                if let Some(actions) = actions { div { class: PAGE.element("actions"), {actions} } }
            }
            // The keyboard must be able to scroll a page that holds nothing focusable.
            div { class: body, tabindex: (!fill).then_some("0"), {children} }
        }
    }
}

/// A centred column of sections inside a [`Page`], so lines stay readable on a wide
/// window.
#[component]
pub fn PageContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let attributes = component_attributes(
        attributes,
        ClassList::new(&PAGE.element("content")).extend(class.as_deref()),
        &[],
    );
    rsx! { div { ..attributes, {children} } }
}

/// One or two sentences on what a [`Page`] is for, first in its [`PageContent`].
#[component]
pub fn PageLead(children: Element) -> Element {
    rsx! { p { class: PAGE.element("lead"), {children} } }
}

/// A column beside a [`Page`]: a list to choose from, or details of what is open.
///
/// With a `title` the pane has a header and is named by it; without one, give `label`.
/// Children follow the header and tools directly, so a pane can hold a [`PaneBody`]
/// or content that scrolls its own parts.
#[component]
pub fn Pane(
    /// The visible heading. It names the pane.
    #[props(default)]
    title: Option<String>,
    /// The pane's name when it has no `title`.
    #[props(default)]
    label: Option<AccessibleName>,
    /// Controls at the end of the header. Shown only with a `title`.
    #[props(default)]
    actions: Option<Element>,
    /// A lighter header, for one column among several under a page's own bar.
    #[props(default)]
    compact: bool,
    /// Search and filters that stay in place while the body scrolls.
    #[props(default)]
    tools: Option<Element>,
    #[props(default)] side: PaneSide,
    /// A column of the content itself, on the page's surface with no edge.
    #[props(default)]
    plain: bool,
    /// Take a fixed width, for a pane in [`AppColumns`] where no split sizes it.
    #[props(default)]
    fixed: bool,
    /// The element to render; a complementary `<aside>` unless told otherwise.
    #[props(default = HtmlTag::Aside)]
    tag: HtmlTag,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let id = use_id();
    let mut attributes = component_attributes(
        attributes,
        ClassList::new(PANE.block())
            .with_modifier(PANE, side)
            .with_modifier(
                PANE,
                if plain {
                    PaneSurface::Plain
                } else {
                    PaneSurface::Subtle
                },
            )
            .with_modifier(
                PANE,
                if fixed {
                    PaneWidth::Fixed
                } else {
                    PaneWidth::Given
                },
            )
            .extend(class.as_deref()),
        &["aria-labelledby", "aria-label"],
    );
    match (&title, &label) {
        (Some(_), _) => attributes.push(Attribute::new(
            "aria-labelledby",
            id.to_string(),
            None,
            false,
        )),
        (None, Some(label)) => {
            attributes.push(Attribute::new("aria-label", label.to_string(), None, false));
        }
        (None, None) => {}
    }
    let header = ClassList::new(PANE_HEADER.block())
        .with_modifier(
            PANE_HEADER,
            if compact {
                PaneHeaderSize::Compact
            } else {
                PaneHeaderSize::Bar
            },
        )
        .to_string();
    tagged(
        tag,
        attributes,
        rsx! {
            {stylesheet()}
            if let Some(title) = title {
                header { class: header,
                    h2 { class: PANE.element("title"), id: "{id}", "{title}" }
                    if let Some(actions) = actions { div { class: PANE.element("actions"), {actions} } }
                }
            }
            if let Some(tools) = tools { div { class: PANE.element("tools"), {tools} } }
            {children}
        },
    )
}

/// The scrolling part of a [`Pane`].
#[component]
pub fn PaneBody(
    /// Let the keyboard focus the body to scroll it. Set it for a body that can
    /// scroll and holds only text; one with links or controls is reached through them.
    #[props(default)]
    focusable: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let attributes = component_attributes(
        attributes,
        ClassList::new(&PANE.element("body")).extend(class.as_deref()),
        &["tabindex"],
    );
    rsx! { div { tabindex: focusable.then_some("0"), ..attributes, {children} } }
}
