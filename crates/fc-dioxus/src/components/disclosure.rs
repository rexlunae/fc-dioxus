//! Native show/hide sections, from disclosure.css.
use crate::{
    core::{assets, attrs::component_attributes, platform::DomBridge},
    prelude::*,
    theme::use_stylesheets,
};
const BEM: Bem = Bem::new("fc-disclosure");
fc_modifier! { enum DisclosureFrame for BEM { Plain => None, Boxed => "boxed" } }

/// A `<details>` section. It works as plain markup before any script runs; once it
/// is live, a click or key on the summary changes the state here and the document
/// follows, so the state is always known. What the platform opens or closes itself is
/// read back from the element.
///
/// `open` sets the state, at first and whenever it changes. To open or close a section
/// from outside ("open every section") without rebuilding it, keep a signal, pass it as
/// `open`, and set it from `onopenchange`, which reports each change the reader or the
/// platform makes. Content already in the section, such as a half-filled field, stays.
#[component]
pub fn Disclosure(
    summary: Element,
    /// A few muted words at the end of the summary on what the section holds, so it
    /// answers the common question while closed.
    #[props(default)]
    hint: Option<Element>,
    #[props(default)] open: bool,
    #[props(default)] boxed: bool,
    #[props(default)] ontoggle: Option<EventHandler<()>>,
    /// The state after each change the reader or the platform makes.
    #[props(default)]
    onopenchange: Option<EventHandler<bool>>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let attributes = component_attributes(
        attributes,
        ClassList::new(BEM.block())
            .with_modifier(
                BEM,
                if boxed {
                    DisclosureFrame::Boxed
                } else {
                    DisclosureFrame::Plain
                },
            )
            .extend(class.as_deref()),
        &["open"],
    );
    let mut state = use_signal(|| open);
    // A new value from the owner replaces the state; the same value again leaves what
    // the reader did since alone.
    let mut given = use_hook(|| CopyValue::new(open));
    if *given.peek() != open {
        given.set(open);
        if *state.peek() != open {
            state.set(open);
        }
    }
    let shown = state();
    let label = use_id();
    let asked = label.clone();
    rsx! {
        if use_stylesheets() { document::Stylesheet { href: assets::COMPONENTS_DISCLOSURE_CSS } }
        details { open: shown,
            // The document fires `toggle` for every change: the ones made here, which
            // need nothing more, and the platform's own, such as find in page opening a
            // section to show a match. The event does not say which state it ended in
            // on every renderer, so the element is asked, and a state this component
            // did not choose becomes its state.
            ontoggle: move |_| {
                if let Some(ontoggle) = ontoggle { ontoggle.call(()); }
                let asked = asked.clone();
                spawn(async move {
                    let Ok(now) = DomBridge.disclosed(&asked).await else { return };
                    if now != *state.peek() {
                        state.set(now);
                        if let Some(onopenchange) = onopenchange { onopenchange.call(now); }
                    }
                });
            },
            ..attributes,
            summary { class: BEM.element("summary"), id: "{label}",
                onclick: move |event| {
                    event.prevent_default();
                    let now = !*state.peek();
                    state.set(now);
                    if let Some(onopenchange) = onopenchange { onopenchange.call(now); }
                },
                {summary}
                if let Some(hint) = hint { span { class: BEM.element("hint"), {hint} } }
            }
            div { class: BEM.element("content"), {children} }
        }
    }
}
