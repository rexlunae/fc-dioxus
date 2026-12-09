//! The navigation sidebar and its icon rail, from nav.css. Collapsing ports upstream's
//! `nav.ts`.
use super::app::{scrim_class, FrameSidebar};
use crate::{
    core::{
        assets,
        attrs::{availability_attributes, component_attributes},
        platform::DomBridge,
    },
    prelude::*,
    theme::use_stylesheets,
};
use std::rc::Rc;
const BEM: Bem = Bem::new("fc-nav");
const LIST: Bem = Bem::new("fc-nav__list");
fc_modifier! { enum ListDepth for LIST { Top => None, Nested => "nested" } }
fc_modifier! { enum Density for BEM { Comfortable => None, Compact => "compact" } }

#[derive(Clone, Copy)]
struct Rail(Signal<bool>);

/// Closes the sidebar when it is a drawer over the page, as a link chosen in it does.
#[derive(Clone, Copy)]
struct Drawer(Callback<bool>);

/// Whether the [`NavSidebar`] this is rendered in shows its icon rail, as it is drawn
/// now (a drawer open over the page counts as expanded); false outside a sidebar. For
/// content in the sidebar that is not a [`NavLink`], such as a status that shows its
/// words only when there is room for them.
#[must_use]
pub fn use_nav_rail() -> bool {
    try_consume_context::<Rail>().is_some_and(|rail| *rail.0.read())
}

/// Closes the [`NavSidebar`] this is rendered in when it is a drawer over the page, as
/// choosing one of its [`NavLink`]s does; elsewhere it does nothing. For a destination
/// in the sidebar that is not a `NavLink`, such as a status shown as a button: call it
/// from that control's `onclick`.
#[must_use]
pub fn use_nav_dismiss() -> Callback<()> {
    let drawer = try_consume_context::<Drawer>();
    use_callback(move |()| {
        if let Some(drawer) = drawer {
            drawer.0.call(false);
        }
    })
}

/// A sidebar of links that can collapse to an icon rail.
///
/// The toggle's `aria-expanded` is the single state: the stylesheet reads it, so what is
/// announced and what is drawn cannot disagree. Collapsing hides labels visually but
/// keeps them as each link's name, and gives each link a `title` so a mouse user can
/// read what an icon stands for.
///
/// Directly in an [`AppFrame`], too narrow a frame lays the expanded sidebar over the
/// page as a drawer, with a scrim over the rest (upstream app.css). A drawer opens only
/// from the toggle: an expansion that comes any other way, such as the first render or
/// an app's remembered width for another page, collapses again where the sidebar would
/// cover the page. A sidebar already open when its frame narrows stays open as a
/// drawer. It closes when a link in it is chosen (or [`use_nav_dismiss`] is called), on
/// Escape, which returns focus to the toggle, when focus moves out of it, and on a click
/// on the scrim. The scrim appears only once the sidebar is mounted, so
/// server-rendered markup keeps it beside the page.
///
/// `expanded` and `ontoggle` are the sidebar's width beside the page, which an app may
/// remember. Opening and closing it as a drawer does not change them: once the frame
/// is wide again the sidebar shows that width.
#[component]
pub fn NavSidebar(
    label: AccessibleName,
    title: Element,
    /// Names the collapse toggle; "Sidebar" when omitted. Without `collapsible` there is
    /// no toggle.
    #[props(default)]
    toggle_label: Option<AccessibleName>,
    #[props(default = true)] collapsible: bool,
    #[props(default)] expanded: Option<ReadSignal<bool>>,
    #[props(default = true)] default_expanded: bool,
    #[props(default)] ontoggle: Option<EventHandler<bool>>,
    /// Shorter rows and closer sections, for an application with many destinations.
    #[props(default)]
    compact: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_controllable(expanded, || default_expanded, ontoggle);
    let id = use_id();
    let scrim = use_id();
    let own = try_consume_context::<FrameSidebar>().is_some_and(|frame| frame.0);
    let mut toggle: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut by_toggle = use_signal(|| false);
    // Whether the drawer is open, while the frame is narrow; `None` shows `state`.
    let mut drawer = use_signal(|| None::<bool>);
    // The scrim opts the frame into the drawer, so it appears only once the sidebar
    // is mounted and can close it: server-rendered markup keeps the sidebar beside
    // the page.
    let mut mounted = use_signal(|| false);
    // Upstream nav.ts: the scrim being laid out says the frame is narrow, so the
    // breakpoint lives only in the stylesheet.
    let target = scrim.clone();
    let narrow = use_callback(move |()| {
        let scrim = target.clone();
        async move { own && DomBridge.laid_out(&scrim).await == Ok(true) }
    });
    let close = use_callback(move |refocus: bool| {
        if !own || !drawer.peek().unwrap_or_else(|| state.peek()) {
            return;
        }
        spawn(async move {
            if !narrow.call(()).await {
                return;
            }
            if refocus {
                if let Some(toggle) = toggle.peek().clone() {
                    let _ = toggle.set_focus(true).await;
                }
            }
            drawer.set(Some(false));
        });
    });
    use_context_provider(|| Drawer(close));
    // Runs again once the sidebar is mounted, when the scrim it then renders lets the
    // check see whether the frame is narrow: on a renderer that mounts later than it
    // renders, such as LiveView, a check before the scrim exists would find nothing.
    use_effect(move || {
        let open = state.get();
        if !mounted() {
            return;
        }
        if !*by_toggle.peek() {
            // A width the app chose shows once the frame is wide, and as a closed
            // drawer while it is narrow.
            spawn(async move {
                drawer.set((open && narrow.call(()).await).then_some(false));
            });
        }
        by_toggle.set(false);
    });
    let mut rail = use_context_provider(|| Rail(Signal::new(!default_expanded)));
    let open = drawer().unwrap_or_else(|| state.get());
    if *rail.0.peek() == open {
        rail.0.set(!open);
    }
    let attributes = component_attributes(
        attributes,
        ClassList::new(BEM.block())
            .with_modifier(
                BEM,
                if compact {
                    Density::Compact
                } else {
                    Density::Comfortable
                },
            )
            .extend(class.as_deref()),
        &["id", "aria-label"],
    );
    let toggle_label = toggle_label.map_or_else(|| "Sidebar".to_owned(), |l| l.to_string());
    rsx! {
        if use_stylesheets() { document::Stylesheet { href: assets::COMPONENTS_NAV_CSS } }
        if own && collapsible && mounted() {
            div { class: scrim_class(), id: "{scrim}", aria_hidden: "true", onclick: move |_| close.call(false),
                // The scrim is laid out only while the frame is narrow: once it is wide
                // again, the sidebar shows its own width.
                onresize: move |_| async move {
                    if drawer.peek().is_some() && !narrow.call(()).await {
                        drawer.set(None);
                    }
                },
            }
        }
        nav { id: "{id}", aria_label: label.to_string(),
            onmounted: move |_| mounted.set(true),
            onkeydown: move |event| if event.key() == Key::Escape { close.call(true) },
            // Focus moving out of a drawer, as Tab from its last link does, closes it,
            // so nothing behind the scrim is ever focused.
            onfocusout: {
                let nav = id.clone();
                move |_| {
                    let nav = nav.clone();
                    spawn(async move {
                        if DomBridge.focus_left(&nav).await == Ok(true) {
                            close.call(false);
                        }
                    });
                }
            },
            ..attributes,
            div { class: BEM.element("header"),
                span { class: BEM.element("title"), {title} }
                if collapsible {
                    button { class: BEM.element("toggle"), r#type: "button", aria_label: toggle_label,
                        aria_expanded: open.to_string(), aria_controls: "{id}",
                        onmounted: move |event| toggle.set(Some(event.data())),
                        onclick: move |_| {
                            // Narrow, the toggle opens and closes the drawer; wide, it
                            // changes the sidebar's own width.
                            spawn(async move {
                                if narrow.call(()).await {
                                    drawer.set(Some(!open));
                                } else {
                                    drawer.set(None);
                                    // The change comes from the toggle, so the effect
                                    // above leaves it be.
                                    if state.peek() == open {
                                        by_toggle.set(true);
                                        state.set(!open);
                                    }
                                }
                            });
                        },
                    }
                }
            }
            {children}
        }
    }
}

/// A small heading above a [`NavList`].
#[component]
pub fn NavHeading(children: Element) -> Element {
    rsx! { p { class: BEM.element("heading"), {children} } }
}

/// A list of [`NavLink`]s. `nested` indents it under the link it belongs to.
#[component]
pub fn NavList(#[props(default)] nested: bool, children: Element) -> Element {
    let class = ClassList::new(LIST.block())
        .with_modifier(
            LIST,
            if nested {
                ListDepth::Nested
            } else {
                ListDepth::Top
            },
        )
        .to_string();
    rsx! { ul { class, {children} } }
}

/// What a link has to do with where the user is.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NavCurrent {
    /// Elsewhere.
    #[default]
    No,
    /// The current page (`aria-current="page"`).
    Page,
    /// Contains the current page, e.g. its section (`aria-current="true"`).
    Section,
}

/// A destination. The label stays the accessible name in the rail.
#[component]
pub fn NavLink(
    label: String,
    #[props(default)] href: Option<String>,
    #[props(default)] icon: Option<Element>,
    /// A count or note after the label.
    #[props(default)]
    meta: Option<Element>,
    #[props(default)] current: NavCurrent,
    #[props(default)] availability: Availability,
    /// A nested [`NavList`] under this link.
    #[props(default)]
    nested: Option<Element>,
) -> Element {
    let rail = try_consume_context::<Rail>().is_some_and(|rail| *rail.0.read());
    let drawer = try_consume_context::<Drawer>();
    let blocked = availability != Availability::Enabled;
    let state = match &availability {
        Availability::Disabled => {
            crate::spread![Attribute::new("aria-disabled", "true", None, false)]
        }
        other => availability_attributes(other),
    };
    let link = crate::core::link::use_link(href.filter(|_| !blocked));
    let href = link.href.clone();
    let current = match current {
        // Inside a router, the link to the route being shown is current on its own.
        NavCurrent::No if link.current => Some("page"),
        NavCurrent::No => None,
        NavCurrent::Page => Some("page"),
        NavCurrent::Section => Some("true"),
    };
    rsx! {
        li {
            a { class: BEM.element("link"), href, aria_current: current,
                onclick: move |event| {
                    link.follow(&event);
                    if let Some(drawer) = drawer { drawer.0.call(false); }
                },
                // In the rail the label is hidden visually, so the title names the icon.
                title: rail.then(|| label.clone()),
                ..state,
                {icon}
                span { class: BEM.element("label"), "{label}" }
                if let Some(meta) = meta { span { class: BEM.element("meta"), {meta} } }
            }
            {nested}
        }
    }
}

/// A 20-unit stroke icon for a [`NavLink`]. Children are SVG shapes such as `path`.
#[component]
pub fn NavIcon(children: Element) -> Element {
    rsx! {
        svg { class: BEM.element("icon"), view_box: "0 0 20 20", fill: "none", stroke: "currentColor",
            stroke_width: "1.6", "aria-hidden": "true", {children}
        }
    }
}

/// A collapsible group of links under a label.
#[component]
pub fn NavGroup(label: Element, #[props(default)] open: bool, children: Element) -> Element {
    rsx! {
        details { class: BEM.element("group"), open,
            summary { class: BEM.element("group-label"), {label} }
            NavList { {children} }
        }
    }
}

/// Links pinned to the bottom of the sidebar, such as settings.
#[component]
pub fn NavFooter(children: Element) -> Element {
    rsx! { div { class: BEM.element("footer"), NavList { {children} } } }
}
