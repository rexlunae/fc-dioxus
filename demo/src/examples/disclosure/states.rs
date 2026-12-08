use fc_dioxus::prelude::*;

// example:start
/// Closed and open sections, plain and boxed, and summaries with a hint. The browser
/// handles toggling and keys.
#[component]
pub fn States() -> Element {
    const STACK: Bem = Bem::new("fc-stack");
    rsx! {
        div { class: STACK.block(),
            Disclosure { summary: rsx! { "Closed" }, "Hidden content." }
            Disclosure { summary: rsx! { "Open" }, open: true, "Shown content." }
            Disclosure { summary: rsx! { "Boxed, open" }, open: true, boxed: true, "A card per item." }
            Disclosure { summary: rsx! { "Boxed, closed" }, boxed: true, "Hidden." }
            Disclosure { summary: rsx! { "Usage and cost" }, hint: rsx! { "12,480 tokens" },
                "The hint answers the common question while the section is closed." }
            Disclosure { summary: rsx! { "A section with a long name that wraps" }, hint: rsx! { "3 of 12 allowed" }, open: true,
                "Open, with the hint still shown." }
        }
    }
}
