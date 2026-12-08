//! Content survives being hidden: a disclosure its owner opens and closes, a tab panel
//! left for another tab, and the pane a split's other pane opens and closes beside, keep
//! what is inside them instead of building it again.
#![forbid(unsafe_code)]
#![cfg(feature = "testing")]

use dioxus::core::{AttributeValue, ElementId, Mutation};
use dioxus_html::{
    set_event_converter, PlatformEventData, SerializedHtmlEventConverter, SerializedMouseData,
    SerializedToggleData,
};
use fc_dioxus::prelude::*;
use std::{
    any::Any,
    cell::{Cell, RefCell},
    rc::Rc,
};

thread_local! {
    static OPEN: Cell<Option<Signal<bool>>> = const { Cell::new(None) };
    static TAB: Cell<Option<Signal<Option<String>>>> = const { Cell::new(None) };
    static ALONE: Cell<Option<Signal<bool>>> = const { Cell::new(None) };
    static REPORTED: RefCell<Vec<bool>> = const { RefCell::new(Vec::new()) };
    static BUILT: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

/// Stands for a half-filled field: it is built once, and building it again would lose
/// what was typed.
#[component]
fn Draft(name: &'static str) -> Element {
    use_hook(|| BUILT.with(|built| built.borrow_mut().push(name)));
    rsx! { "{name} draft" }
}

fn built() -> Vec<&'static str> {
    BUILT.with(|built| built.borrow().clone())
}

#[component]
fn Section() -> Element {
    let mut open = use_signal(|| false);
    OPEN.with(|cell| cell.set(Some(open)));
    rsx! {
        FutureCss { stylesheets: Stylesheets::External,
            Disclosure { summary: rsx! { "Run limits" }, open: open(),
                onopenchange: move |now| {
                    REPORTED.with(|reported| reported.borrow_mut().push(now));
                    open.set(now);
                },
                Draft { name: "limits" }
            }
        }
    }
}

/// The elements that listen for `name`, in the order the first render made them.
fn listeners(edits: &[Mutation], name: &str) -> Vec<ElementId> {
    edits
        .iter()
        .filter_map(|edit| match edit {
            Mutation::NewEventListener { name: event, id } if event == name => Some(*id),
            _ => None,
        })
        .collect()
}

/// The value a render gave the `open` attribute, if it set it.
fn open_written(edits: &[Mutation]) -> Option<bool> {
    edits.iter().rev().find_map(|edit| match edit {
        Mutation::SetAttribute { name, value, .. } if *name == "open" => {
            Some(matches!(value, AttributeValue::Bool(true)))
        }
        _ => None,
    })
}

fn dispatch(dom: &VirtualDom, name: &str, data: Box<dyn Any>, id: ElementId) -> bool {
    let event = Event::new(Rc::new(PlatformEventData::new(data)) as Rc<dyn Any>, true);
    dom.runtime().handle_event(name, event.clone(), id);
    event.default_action_enabled()
}

/// The document's side of one `<details>`: whether it is open, and the `toggle` it
/// fires when a render changes that.
struct Document {
    details: ElementId,
    open: bool,
}
impl Document {
    /// Render, and fire `toggle` if the render changed whether the element is open.
    /// Returns whether it did.
    fn settle(&mut self, dom: &mut VirtualDom) -> bool {
        let written = open_written(&dom.render_immediate_to_vec().edits);
        let changed = written.is_some_and(|open| open != self.open);
        if let (true, Some(open)) = (changed, written) {
            self.open = open;
            dispatch(
                dom,
                "toggle",
                Box::new(SerializedToggleData {}),
                self.details,
            );
            let again = open_written(&dom.render_immediate_to_vec().edits);
            assert!(
                again.is_none_or(|open| open == self.open),
                "its own toggle moves nothing"
            );
        }
        changed
    }
}

fn reported() -> Vec<bool> {
    REPORTED.with(|reported| reported.borrow().clone())
}

#[test]
fn a_disclosure_knows_its_state_and_keeps_its_content_whoever_moves_it() {
    set_event_converter(Box::new(SerializedHtmlEventConverter));
    let mut dom = VirtualDom::new(Section);
    let first = dom.rebuild_to_vec();
    let details = listeners(&first.edits, "toggle").first().copied();
    let summary = listeners(&first.edits, "click").first().copied();
    assert!(
        details.is_some() && summary.is_some(),
        "the section listens for toggle and click"
    );
    let (Some(details), Some(summary)) = (details, summary) else {
        return;
    };
    let stored = OPEN.with(Cell::get);
    assert!(stored.is_some(), "the component stored its signal");
    let Some(mut open) = stored else { return };
    let mut document = Document {
        details,
        open: false,
    };
    let click = |dom: &VirtualDom| {
        dispatch(
            dom,
            "click",
            Box::new(SerializedMouseData::default()),
            summary,
        )
    };

    // The reader opens it: the click is taken here, and the document follows.
    assert!(!click(&dom), "the summary's own toggling is replaced");
    assert!(document.settle(&mut dom));
    assert_eq!(reported(), [true]);
    assert!(dioxus_ssr::render(&dom).contains("<details open"));

    // The owner closes it, then opens it. Nothing is reported back: it was the owner's.
    for want in [false, true] {
        dom.in_runtime(|| open.set(want));
        assert!(
            document.settle(&mut dom),
            "the owner's choice reaches the document"
        );
        assert_eq!(dioxus_ssr::render(&dom).contains("<details open"), want);
    }
    assert_eq!(reported(), [true]);

    // The reader closes it, and the owner's signal follows.
    click(&dom);
    assert!(document.settle(&mut dom));
    assert_eq!(reported(), [true, false]);
    assert!(!dom.in_runtime(|| *open.peek()));

    assert_eq!(built(), ["limits"], "the content was built once and kept");
}

/// A section that starts open. Some documents fire `toggle` for that and some do not.
#[component]
fn StartsOpen() -> Element {
    rsx! {
        FutureCss { stylesheets: Stylesheets::External,
            Disclosure { summary: rsx! { "Usage" }, open: true,
                onopenchange: move |now| REPORTED.with(|reported| reported.borrow_mut().push(now)),
                "Shown"
            }
        }
    }
}

#[test]
fn a_toggle_the_section_caused_itself_is_not_reported_as_a_change() {
    set_event_converter(Box::new(SerializedHtmlEventConverter));
    REPORTED.with(|reported| reported.borrow_mut().clear());
    let mut dom = VirtualDom::new(StartsOpen);
    let first = dom.rebuild_to_vec();
    let details = listeners(&first.edits, "toggle").first().copied();
    assert!(details.is_some(), "the section listens for toggle");
    let Some(details) = details else { return };
    dispatch(&dom, "toggle", Box::new(SerializedToggleData {}), details);
    dom.render_immediate_to_vec();
    assert_eq!(reported(), [] as [bool; 0]);
    assert!(dioxus_ssr::render(&dom).contains("<details open"));
}

#[component]
fn Panels() -> Element {
    let tab = use_signal(|| Some("prompts".to_owned()));
    TAB.with(|cell| cell.set(Some(tab)));
    rsx! {
        FutureCss { stylesheets: Stylesheets::External,
            Tabs { label: name!("Agents"), value: ReadSignal::from(tab),
                tabs: rsx! {
                    Tab { value: "prompts", "Mode prompts" }
                    Tab { value: "profiles", "Profiles" }
                    Tab { value: "teams", "Teams" }
                    Tab { value: "plain", "Plain" }
                },
                TabPanel { value: "prompts", keep_mounted: true, Draft { name: "prompts" } }
                TabPanel { value: "profiles", keep_mounted: true, Draft { name: "profiles" } }
                TabPanel { value: "teams", keep_mounted: true, Draft { name: "teams" } }
                TabPanel { value: "plain", Draft { name: "plain" } }
            }
        }
    }
}

/// Each tab panel in the markup: whether it is hidden, and its text.
fn panels(html: &str) -> Vec<(bool, String)> {
    html.split("<div ")
        .filter(|element| element.contains("role=\"tabpanel\""))
        .filter_map(|element| {
            let (tag, rest) = element.split_once('>')?;
            let text = rest.split('<').next()?;
            Some((tag.contains("hidden"), text.to_owned()))
        })
        .collect()
}

#[test]
fn a_kept_tab_panel_stays_hidden_in_the_document_and_is_built_once() {
    BUILT.with(|built| built.borrow_mut().clear());
    let mut dom = VirtualDom::new(Panels);
    dom.rebuild_in_place();
    let stored = TAB.with(Cell::get);
    assert!(stored.is_some(), "the component stored its signal");
    let Some(mut tab) = stored else { return };
    assert_eq!(
        panels(&dioxus_ssr::render(&dom)),
        [(false, "prompts draft".to_owned())],
        "a panel nobody has opened is not built"
    );
    for value in ["profiles", "plain", "prompts", "profiles", "plain"] {
        dom.in_runtime(|| tab.set(Some(value.to_owned())));
        dom.render_immediate_to_vec();
    }
    assert_eq!(
        panels(&dioxus_ssr::render(&dom)),
        [
            (true, "prompts draft".to_owned()),
            (true, "profiles draft".to_owned()),
            (false, "plain draft".to_owned()),
        ],
        "visited kept panels stay, hidden; the selected one shows; an unvisited one is absent"
    );
    assert_eq!(
        built(),
        ["prompts", "profiles", "plain", "plain"],
        "kept panels are built once; a panel that is not kept is built on each visit"
    );
}

#[component]
fn Beside(primary_last: bool) -> Element {
    let alone = use_signal(|| true);
    ALONE.with(|cell| cell.set(Some(alone)));
    rsx! {
        FutureCss { stylesheets: Stylesheets::External,
            Split { label: name!("Conversation and details"), default_value: 66.0, primary_last,
                primary_only: alone(),
                primary: rsx! { Draft { name: "transcript" } },
                secondary: rsx! { Draft { name: "details" } },
            }
        }
    }
}

#[test]
fn a_split_opens_and_closes_its_second_pane_without_building_the_first_again() {
    for primary_last in [false, true] {
        BUILT.with(|built| built.borrow_mut().clear());
        let mut dom = VirtualDom::new_with_props(Beside, BesideProps { primary_last });
        dom.rebuild_in_place();
        let stored = ALONE.with(Cell::get);
        assert!(stored.is_some(), "the component stored its signal");
        let Some(mut alone) = stored else { return };

        // Alone, the primary pane is the whole split and nothing else is there.
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("--fc-split-size: 100%"), "{html}");
        assert!(!html.contains("role=\"separator\""), "{html}");
        assert_eq!(html.matches("class=\"fc-split__pane").count(), 1, "{html}");
        assert_eq!(built(), ["transcript"]);

        dom.in_runtime(|| alone.set(false));
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("--fc-split-size: 66%"), "{html}");
        assert!(html.contains("role=\"separator\""), "{html}");
        let (first, second) = (html.find("transcript draft"), html.find("details draft"));
        assert!(first.is_some() && second.is_some(), "{html}");
        assert_eq!(first > second, primary_last, "{html}");

        dom.in_runtime(|| alone.set(true));
        dom.render_immediate_to_vec();
        dom.in_runtime(|| alone.set(false));
        dom.render_immediate_to_vec();
        assert_eq!(
            built(),
            ["transcript", "details", "details"],
            "only the pane that left is built again"
        );
    }
}
