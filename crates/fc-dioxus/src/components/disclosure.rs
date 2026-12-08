//! Native show/hide sections, from disclosure.css.
use crate::{
    core::{assets, attrs::component_attributes},
    prelude::*,
    theme::use_stylesheets,
};
const BEM: Bem = Bem::new("fc-disclosure");
fc_modifier! { enum DisclosureFrame for BEM { Plain => None, Boxed => "boxed" } }

/// A `<details>` section. The platform owns opening and closing, keyboard included;
/// `open` sets the state and `ontoggle` reports that it changed.
///
/// To open or close a section from outside without rebuilding it, keep a signal, pass
/// it as `open`, and set it from `onopenchange`, which reports the state the section is
/// now in. Content already in the section, such as a half-filled field, stays as it is.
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
    /// Whether the section is open, after each change, the user's or the owner's.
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
    // The toggle event does not say which state it ended in on every renderer, so the
    // state is counted: it starts as rendered, and each event is one change.
    let mut shown = use_hook(|| CopyValue::new(open));
    rsx! {
        if use_stylesheets() { document::Stylesheet { href: assets::COMPONENTS_DISCLOSURE_CSS } }
        details { open,
            ontoggle: move |_| {
                let now = !shown();
                shown.set(now);
                if let Some(ontoggle) = ontoggle { ontoggle.call(()); }
                if let Some(onopenchange) = onopenchange { onopenchange.call(now); }
            },
            ..attributes,
            summary { class: BEM.element("summary"),
                {summary}
                if let Some(hint) = hint { span { class: BEM.element("hint"), {hint} } }
            }
            div { class: BEM.element("content"), {children} }
        }
    }
}
