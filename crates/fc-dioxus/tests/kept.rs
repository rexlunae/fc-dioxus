//! Content survives being hidden: a disclosure its owner opens and closes, and a tab
//! panel left for another tab, keep what is inside them instead of building it again.
#![forbid(unsafe_code)]
#![cfg(feature = "testing")]

use dioxus::core::{ElementId, Mutation};
use dioxus_html::{
    set_event_converter, PlatformEventData, SerializedHtmlEventConverter, SerializedToggleData,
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

/// The element that listens for `toggle`, as the first render names it.
fn toggle_target(edits: &[Mutation]) -> Option<ElementId> {
    edits.iter().find_map(|edit| match edit {
        Mutation::NewEventListener { name, id } if name == "toggle" => Some(*id),
        _ => None,
    })
}

/// Whether a render changed the `open` attribute, which is when a browser fires `toggle`.
fn sets_open(edits: &[Mutation]) -> bool {
    edits
        .iter()
        .any(|edit| matches!(edit, Mutation::SetAttribute { name, .. } if *name == "open"))
}

fn toggle(dom: &VirtualDom, id: ElementId) {
    let data: Box<dyn Any> = Box::new(SerializedToggleData {});
    let event = Event::new(Rc::new(PlatformEventData::new(data)) as Rc<dyn Any>, true);
    dom.runtime().handle_event("toggle", event, id);
}

#[test]
fn a_disclosure_reports_its_state_and_keeps_its_content_when_its_owner_moves_it() {
    set_event_converter(Box::new(SerializedHtmlEventConverter));
    let mut dom = VirtualDom::new(Section);
    let first = dom.rebuild_to_vec();
    let target = toggle_target(&first.edits);
    assert!(target.is_some(), "the section listens for toggle");
    let Some(target) = target else { return };
    let stored = OPEN.with(Cell::get);
    assert!(stored.is_some(), "the component stored its signal");
    let Some(mut open) = stored else { return };

    // The reader opens it. The document is already open, so the owner following along
    // changes nothing a browser would fire another toggle for.
    toggle(&dom, target);
    dom.render_immediate_to_vec();
    assert_eq!(REPORTED.with(|r| r.borrow().clone()), [true]);
    assert!(dioxus_ssr::render(&dom).contains("<details open"));

    // The owner closes it, then opens it: each is one attribute change, one toggle.
    for want in [false, true] {
        dom.in_runtime(|| open.set(want));
        let edits = dom.render_immediate_to_vec().edits;
        assert!(
            sets_open(&edits),
            "the owner's choice reaches the document: {edits:?}"
        );
        toggle(&dom, target);
        let after = dom.render_immediate_to_vec().edits;
        assert!(
            !sets_open(&after),
            "reporting the owner's own change moves nothing: {after:?}"
        );
        assert_eq!(REPORTED.with(|r| r.borrow().last().copied()), Some(want));
        assert_eq!(dom.in_runtime(|| *open.peek()), want);
    }
    assert_eq!(built(), ["limits"], "the content was built once and kept");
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
