//! Typing into text fields at desktop timing: each render reaches the host only after
//! the next key, as Dioxus desktop applies edits on the following animation frame. No
//! keystroke may be lost or moved, the caret stays where the user is typing, and a
//! field writes `value` only when its owner changes the text.
#![forbid(unsafe_code)]
#![cfg(feature = "testing")]

use dioxus::prelude::*;
use fc_dioxus::{
    models::grid::CellRef,
    prelude::*,
    testing::{HostField, LateHost},
};
use std::cell::RefCell;

type App = fn() -> Element;

static TEXT: GlobalSignal<String> = Signal::global(|| "hello world".to_owned());
static SHOWN: GlobalSignal<bool> = Signal::global(|| true);
static MODE: GlobalSignal<FieldText> = Signal::global(|| FieldText::Host);
static TICK: GlobalSignal<u32> = Signal::global(|| 0);

thread_local! {
    static SENT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn sent() -> Vec<String> {
    SENT.with(|sent| sent.borrow().clone())
}

fn shown(host: &LateHost) -> Option<(String, usize)> {
    host.field()
        .map(|field| (field.text().to_owned(), field.caret()))
}

fn writes(host: &LateHost) -> Option<usize> {
    host.field().map(HostField::writes)
}

/// Write the owner's state from outside the app, as a gateway update or a button would.
fn owner(host: &mut LateHost, change: impl FnOnce()) {
    host.dom().in_scope(ScopeId::APP, change);
}

/// Focus the first field, put the caret after "hello", and type there.
fn type_mid_string(host: &mut LateHost) {
    assert!(host.focus(0), "the app renders a text field");
    host.set_caret(5);
    host.type_text(", big");
}

// The host reproduces the bug.

/// A field controlled the usual Dioxus way, by `value:` and `oninput`.
fn controlled() -> Element {
    let mut text = use_signal(|| "hello world".to_owned());
    rsx! { input { aria_label: "Name", value: "{text}", oninput: move |event| text.set(event.value()) } }
}

#[test]
fn a_controlled_field_loses_typing_at_desktop_timing() {
    // Without this, the tests below could pass on a host too forgiving to catch the bug.
    let mut host = LateHost::new(controlled);
    type_mid_string(&mut host);
    host.settle();
    let (text, caret) = shown(&host).unwrap_or_default();
    assert_ne!(
        (text.as_str(), caret),
        ("hello, big world", 10),
        "typing at desktop timing should break a controlled field"
    );
    assert!(writes(&host) > Some(0));
}

// Every text field keeps fast typing, mid-string, and its caret.

fn raw_field() -> Element {
    let host = use_host_text();
    let mut text = use_signal(|| "hello world".to_owned());
    rsx! { input { aria_label: "Name", oninput: host.report(move |typed| text.set(typed)), ..host.value(&text.read()) } }
}

fn input() -> Element {
    rsx! { Input { aria_label: "Name", default_value: "hello world" } }
}

fn owned_input() -> Element {
    rsx! { Input { aria_label: "Name", value: ReadSignal::from(TEXT.signal()), oninput: move |typed| *TEXT.write() = typed } }
}

fn textarea() -> Element {
    rsx! { Textarea { aria_label: "Notes", default_value: "hello world" } }
}

fn search() -> Element {
    rsx! { Search { label: name!("Search"), default_value: "hello world" } }
}

fn composer() -> Element {
    rsx! { Composer { label: name!("Message"), default_value: "hello world",
    onsubmit: move |(text, _): (String, Vec<Attachment>)| SENT.with(|sent| sent.borrow_mut().push(text)) } }
}

fn address_bar() -> Element {
    rsx! { Webview { title: name!("Preview"), src: "hello world" } }
}

fn grid_editor() -> Element {
    let rows = use_signal(|| vec![vec![GridCell::new("hello world")]]);
    rsx! { DataGrid { label: name!("Sheet"), columns: vec![GridColumn::text("Name")], rows: ReadSignal::from(rows), editing: CellRef::new(0, 0),
    onedit: move |edit: GridEdit| SENT.with(|sent| sent.borrow_mut().push(edit.value)) } }
}

#[test]
fn every_text_field_keeps_fast_typing_and_its_caret() {
    let fields: [(&str, App); 8] = [
        ("HostText field", raw_field),
        ("Input", input),
        ("Input with an owner", owned_input),
        ("Textarea", textarea),
        ("Search", search),
        ("Composer", composer),
        ("Webview address", address_bar),
        ("DataGrid editor", grid_editor),
    ];
    for (name, app) in fields {
        let mut host = LateHost::new(app);
        assert!(host.focus(0), "{name} renders a text field");
        // The address bar shows the address it normalised the source to.
        let mut expected: Vec<char> = host.field().map_or("", HostField::text).chars().collect();
        expected.splice(5..5, ", big".chars());
        type_mid_string(&mut host);
        host.settle();
        assert_eq!(
            shown(&host),
            Some((expected.into_iter().collect(), 10)),
            "{name}"
        );
        assert_eq!(writes(&host), Some(0), "{name} wrote typing back");
    }
}

fn terminal() -> Element {
    let output = use_signal(Vec::<TermLine>::new);
    rsx! { Terminal { label: name!("Shell"), output: ReadSignal::from(output),
    onsubmit: move |command: String| SENT.with(|sent| sent.borrow_mut().push(command)) } }
}

fn filter() -> Element {
    let option = MultiOption {
        value: "bug".into(),
        title: "Bug".into(),
        description: None,
        availability: Availability::Enabled,
    };
    rsx! { MultiSelect { label: rsx! { "Labels" }, legend: rsx! { "Labels" }, name: "labels", filter_label: "Filter",
    options: vec![option] } }
}

#[test]
fn fields_that_start_empty_keep_fast_typing() {
    for (name, app) in [
        ("Terminal", terminal as App),
        ("Multiselect filter", filter),
    ] {
        let mut host = LateHost::new(app);
        assert!(host.focus(0), "{name} renders a text field");
        host.type_text("hello world");
        host.set_caret(5);
        host.type_text(", big");
        host.settle();
        assert_eq!(
            shown(&host),
            Some(("hello, big world".to_owned(), 10)),
            "{name}"
        );
        assert_eq!(writes(&host), Some(0), "{name} wrote typing back");
    }
}

// What the owner changes is written once, and lands.

#[test]
fn a_composer_clears_after_each_send_and_keeps_what_follows() {
    SENT.with(|sent| sent.borrow_mut().clear());
    let mut host = LateHost::new(composer);
    assert!(host.focus(0));
    host.type_text("!");
    host.press(Key::Enter);
    host.settle();
    assert_eq!(shown(&host), Some((String::new(), 0)));
    // The second clear empties a field whose last render already said empty.
    host.type_text("second message");
    host.press(Key::Enter);
    host.settle();
    assert_eq!(shown(&host), Some((String::new(), 0)));
    host.type_text("third");
    host.settle();
    assert_eq!(shown(&host), Some(("third".to_owned(), 5)));
    assert_eq!(writes(&host), Some(2), "one write per send");
    assert_eq!(sent(), ["hello world!", "second message"]);
}

#[test]
fn a_terminal_clears_after_each_command_and_recalls_history() {
    SENT.with(|sent| sent.borrow_mut().clear());
    let mut host = LateHost::new(terminal);
    assert!(host.focus(0));
    for command in ["ls", "pwd"] {
        host.type_text(command);
        host.press(Key::Enter);
        host.settle();
        assert_eq!(shown(&host), Some((String::new(), 0)));
    }
    host.press(Key::ArrowUp);
    host.settle();
    assert_eq!(shown(&host), Some(("pwd".to_owned(), 3)));
    host.press(Key::ArrowUp);
    host.settle();
    assert_eq!(shown(&host), Some(("ls".to_owned(), 2)));
    host.type_text(" -la");
    host.press(Key::Enter);
    host.settle();
    assert_eq!(sent(), ["ls", "pwd", "ls -la"]);
}

#[test]
fn an_owners_new_text_is_written_once() {
    let mut host = LateHost::new(owned_input);
    type_mid_string(&mut host);
    owner(&mut host, || *TEXT.write() = "replaced".to_owned());
    host.settle();
    assert_eq!(shown(&host), Some(("replaced".to_owned(), 8)));
    assert_eq!(writes(&host), Some(1));
}

#[test]
fn an_owner_going_back_to_the_last_written_text_is_shown() {
    // The diff sees no change between two renders of the same text, so the field
    // renders the host's own text in between.
    let mut host = LateHost::new(owned_input);
    type_mid_string(&mut host);
    host.settle();
    owner(&mut host, || *TEXT.write() = "hello world".to_owned());
    host.settle();
    assert_eq!(shown(&host), Some(("hello world".to_owned(), 11)));
}

#[test]
fn clearing_twice_in_a_row_empties_the_field_both_times() {
    let mut host = LateHost::new(owned_input);
    for typed in ["first", "second"] {
        assert!(host.focus(0));
        host.type_text(typed);
        owner(&mut host, || TEXT.write().clear());
        host.settle();
        assert_eq!(shown(&host), Some((String::new(), 0)), "after {typed}");
    }
}

fn refusing() -> Element {
    // The owner keeps no digits: a refused key changes nothing it holds.
    rsx! { Input { aria_label: "Name", value: ReadSignal::from(TEXT.signal()),
    oninput: move |typed: String| if !typed.chars().any(|c| c.is_ascii_digit()) { *TEXT.write() = typed; } } }
}

#[test]
fn text_the_owner_refuses_is_taken_back() {
    let mut host = LateHost::new(refusing);
    assert!(host.focus(0));
    for typed in ["!", "1", "?"] {
        host.type_text(typed);
        host.settle();
    }
    assert_eq!(shown(&host), Some(("hello world!?".to_owned(), 13)));
}

fn sometimes_shown() -> Element {
    rsx! {
        if SHOWN() {
            Input { aria_label: "Name", value: ReadSignal::from(TEXT.signal()), oninput: move |typed| *TEXT.write() = typed }
        }
    }
}

#[test]
fn a_field_shown_again_shows_its_owners_text() {
    let mut host = LateHost::new(sometimes_shown);
    type_mid_string(&mut host);
    host.settle();
    owner(&mut host, || *SHOWN.write() = false);
    host.settle();
    assert_eq!(host.fields().count(), 0);
    owner(&mut host, || *SHOWN.write() = true);
    host.settle();
    assert!(host.focus(0));
    assert_eq!(shown(&host), Some(("hello, big world".to_owned(), 16)));
}

#[test]
fn a_grid_editor_commits_what_was_typed() {
    SENT.with(|sent| sent.borrow_mut().clear());
    let mut host = LateHost::new(grid_editor);
    type_mid_string(&mut host);
    host.press(Key::Enter);
    host.settle();
    assert_eq!(host.fields().count(), 0, "the editor closes");
    assert_eq!(sent(), ["hello, big world"]);
}

// A terminal renderer paints a field from its `value` alone, so it is given every change.

fn echoed() -> Element {
    rsx! { FutureCss { stylesheets: Stylesheets::External, field_text: MODE(),
        Input { aria_label: "Name", default_value: "hello world" }
    } }
}

#[test]
fn an_echoing_host_is_given_every_change() {
    let mut host = LateHost::new(echoed);
    owner(&mut host, || *MODE.write() = FieldText::Echoed);
    host.settle();
    assert!(host.focus(0));
    host.type_text("!");
    host.settle();
    host.type_text("?");
    host.settle();
    assert_eq!(shown(&host), Some(("hello world!?".to_owned(), 13)));
    assert!(writes(&host) >= Some(2), "every change is written");
}

// A field that commits when it loses focus keeps what is typed until then.

fn time_picker() -> Element {
    // The class changes on each tick, so the picker renders for a reason of its own.
    rsx! { TimePicker { legend: rsx! { "Start" }, class: format!("tick-{}", TICK()) } }
}

#[test]
fn a_field_that_commits_on_change_keeps_typing_through_other_renders() {
    let mut host = LateHost::new(time_picker);
    assert!(host.focus(0), "the hour field");
    assert_eq!(shown(&host), Some(("09".to_owned(), 2)));
    host.press(Key::Backspace);
    host.press(Key::Backspace);
    host.type_text("7");
    owner(&mut host, || *TICK.write() += 1);
    host.settle();
    assert_eq!(shown(&host), Some(("7".to_owned(), 1)));
    assert_eq!(writes(&host), Some(0));
    host.commit();
    host.settle();
    assert_eq!(
        shown(&host),
        Some(("07".to_owned(), 2)),
        "the owner's form of it"
    );
}
