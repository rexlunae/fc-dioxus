//! Rows of one to three lines with optional leading and trailing content, from list.css.
use crate::{
    core::{
        assets,
        attrs::{
            availability_attributes, clipped_attributes, component_attributes, cut_attribute,
            full_text_title,
        },
        platform::DomBridge,
    },
    prelude::*,
    theme::use_stylesheets,
};
const BEM: Bem = Bem::new("fc-list");
const HIDDEN: Bem = Bem::new("fc-u-visually-hidden");
fc_modifier! { enum ListRule for BEM { Plain => None, Divided => "divided" } }
fc_modifier! { enum ListDensity for BEM { Comfortable => None, Dense => "dense" } }

/// A native list of [`ListItem`]s.
#[component]
pub fn List(
    #[props(default)] divided: bool,
    /// One short line of small text per row, for a list beside other content that
    /// should show many entries at once. Its rows take the width the list is given, so
    /// put a dense list in a container with a width of its own, such as a pane.
    #[props(default)]
    dense: bool,
    /// Render `<ol>`, when the order is itself information.
    #[props(default)]
    ordered: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let attributes = component_attributes(
        attributes,
        ClassList::new(BEM.block())
            .with_modifier(
                BEM,
                if divided {
                    ListRule::Divided
                } else {
                    ListRule::Plain
                },
            )
            .with_modifier(
                BEM,
                if dense {
                    ListDensity::Dense
                } else {
                    ListDensity::Comfortable
                },
            )
            .extend(class.as_deref()),
        &[],
    );
    rsx! {
        if use_stylesheets() { document::Stylesheet { href: assets::COMPONENTS_LIST_CSS } }
        if ordered { ol { ..attributes, {children} } } else { ul { ..attributes, {children} } }
    }
}

/// What activating a list row does.
#[derive(Debug, Default, Clone, PartialEq)]
#[non_exhaustive]
pub enum ListAction {
    /// The row is static content.
    #[default]
    None,
    /// The headline is a link covering the whole row.
    Link(String),
    /// The headline is a button covering the whole row.
    Button(EventHandler<()>),
    /// The row is a `<label>` for the control in `trailing`, such as a switch.
    Label,
}

/// One row of a [`List`].
#[component]
pub fn ListItem(
    #[props(default)] headline: Option<Element>,
    /// A headline the CSS cuts to one line, as a [`List`] that is `dense` does; any
    /// dense headline can be cut, so give every dense row one. The full text is the
    /// `title` of the row's action, which the pointer is over anywhere in the row;
    /// `data-fc-truncated` is set only while the row measures its text as cut, and
    /// with keyboard focus the row shows it whole. Used instead of `headline`.
    #[props(default)]
    headline_clipped: Option<Clipped>,
    #[props(default)] overline: Option<Element>,
    #[props(default)] supporting: Option<Element>,
    /// Supporting text the CSS clamps; truncation is declared and the full text kept
    /// in `title`. Used instead of `supporting`.
    #[props(default)]
    supporting_clipped: Option<Clipped>,
    /// Decorative leading content: an avatar, an icon. Hidden from assistive technology.
    #[props(default)]
    leading: Option<Element>,
    /// What `leading` shows, when it means something, such as a state drawn as an
    /// icon. Read after the headline, as part of the row's name.
    #[props(default)]
    leading_label: Option<AccessibleName>,
    #[props(default)] trailing: Option<Element>,
    /// Hide `trailing` from assistive technology, e.g. a chevron.
    #[props(default)]
    trailing_decorative: bool,
    #[props(default)] action: ListAction,
    /// The current page for a link, or the current item for a button.
    #[props(default)]
    current: bool,
    #[props(default)] availability: Availability,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let item = BEM.element("item");
    let headline_class = ClassList::new(&BEM.element("action"))
        .with(BEM.element("headline"))
        .to_string();
    let blocked = availability != Availability::Enabled;
    // Links have no disabled attribute, so both kinds of unavailability are ARIA there.
    let mut link_state = match &availability {
        Availability::Disabled => {
            crate::spread![Attribute::new("aria-disabled", "true", None, false)]
        }
        state => availability_attributes(state),
    };
    let mut button_state = availability_attributes(&availability);
    // Whether a clipped headline is cut is a fact of layout (the pane's width, the
    // text size, focus), so it is measured, and declared only while it holds.
    let mut cut = use_signal(|| false);
    let mut mounted = use_signal(|| false);
    let id = use_id();
    let measure = {
        let id = id.clone();
        move || {
            if !*mounted.peek() {
                return;
            }
            let id = id.clone();
            spawn(async move {
                if let Ok(now) = DomBridge.cut(&id).await {
                    if *cut.peek() != now {
                        cut.set(now);
                    }
                }
            });
        }
    };
    let full = headline_clipped
        .as_ref()
        .map(|text| text.full_text().to_owned());
    // New text in the same width changes nothing a resize would report.
    use_effect({
        let measure = measure.clone();
        use_reactive!(|full| {
            let _ = &full;
            measure();
        })
    });
    let mut clipped = Spread::default();
    if let Some(text) = &headline_clipped {
        let mut attributes = full_text_title(text);
        attributes.extend(cut_attribute(cut()));
        link_state.extend(attributes.clone());
        button_state.extend(attributes.clone());
        clipped = attributes;
    }
    let measured = headline_clipped.is_some();
    let target = measured.then(|| id.to_string());
    let onmounted = {
        let measure = measure.clone();
        move |_: MountedEvent| {
            if measured {
                mounted.set(true);
                measure();
            }
        }
    };
    let remeasure = move || {
        if measured {
            measure();
        }
    };
    let headline = match headline_clipped {
        Some(text) => {
            let shown = text.shown();
            rsx! { "{shown}" }
        }
        None => rsx! { {headline} },
    };
    // The leading content is hidden, so what it means is said in words inside the
    // headline, which is what names a linked or button row.
    let headline = rsx! {
        {headline}
        if let Some(label) = &leading_label { span { class: HIDDEN.block(), ", {label}" } }
    };
    let headline = match action.clone() {
        ListAction::Link(href) => {
            let link = crate::core::link::use_link((!blocked).then_some(href));
            let current = current || link.current;
            let href = link.href.clone();
            rsx! {
                a { class: headline_class, href, aria_current: current.then_some("page"),
                    onclick: move |event| { link.follow(&event); },
                    id: target.clone(), onmounted, onresize: { let remeasure = remeasure.clone(); move |_| remeasure() },
                    onfocus: { let remeasure = remeasure.clone(); move |_| remeasure() }, onblur: move |_| remeasure(),
                    ..link_state, {headline} }
            }
        }
        ListAction::Button(onclick) => rsx! {
            button { class: headline_class, r#type: "button", aria_current: current.then_some("true"),
                onclick: move |_| if !blocked { onclick.call(()); },
                id: target.clone(), onmounted, onresize: { let remeasure = remeasure.clone(); move |_| remeasure() },
                onfocus: { let remeasure = remeasure.clone(); move |_| remeasure() }, onblur: move |_| remeasure(),
                ..button_state, {headline} }
        },
        ListAction::None | ListAction::Label => {
            rsx! { span { class: BEM.element("headline"), id: target, onmounted, onresize: move |_| remeasure(), ..clipped, {headline} } }
        }
    };
    let supporting = match (supporting_clipped, supporting) {
        (Some(text), _) => {
            let clipped = clipped_attributes(&text);
            let shown = text.shown();
            rsx! { span { class: BEM.element("supporting"), ..clipped, "{shown}" } }
        }
        (None, Some(supporting)) => {
            rsx! { span { class: BEM.element("supporting"), {supporting} } }
        }
        (None, None) => rsx! {},
    };
    let body = rsx! {
        if let Some(leading) = leading { span { class: BEM.element("leading"), aria_hidden: "true", {leading} } }
        span { class: BEM.element("content"),
            if let Some(overline) = overline { span { class: BEM.element("overline"), {overline} } }
            {headline}
            {supporting}
        }
        if let Some(trailing) = trailing {
            span { class: BEM.element("trailing"), aria_hidden: trailing_decorative.then_some("true"), {trailing} }
        }
    };
    if action == ListAction::Label {
        let attributes = component_attributes(
            attributes,
            ClassList::new(&item).extend(class.as_deref()),
            &[],
        );
        rsx! { li { label { ..attributes, {body} } } }
    } else {
        let attributes = component_attributes(
            attributes,
            ClassList::new(&item).extend(class.as_deref()),
            &[],
        );
        rsx! { li { ..attributes, {body} } }
    }
}
