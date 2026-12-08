//! Dense lists and rows whose leading icon stands for something.
use dioxus::prelude::*;
use fc_dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn a_dense_list_says_so_in_its_class() {
    fn app() -> Element {
        rsx! { List { dense: true, ListItem { headline: rsx! { "One" } } } }
    }
    let html = render(app);
    assert!(html.contains("class=\"fc-list fc-list--dense\""), "{html}");
}

#[test]
fn what_a_leading_icon_stands_for_is_part_of_the_rows_name() {
    fn app() -> Element {
        let Ok(state) = AccessibleName::try_from("running") else {
            return rsx! {};
        };
        rsx! { List {
            ListItem { headline: rsx! { "Plan the release" }, action: ListAction::Link("/plan".into()),
                leading: rsx! { Icon { name: IconName::Play } }, leading_label: state }
        } }
    }
    let html = render(app);
    // The icon stays hidden; its meaning is in words inside the link, after the headline.
    assert!(
        html.contains("class=\"fc-list__leading\" aria-hidden=\"true\""),
        "{html}"
    );
    let link = html
        .split("<a ")
        .nth(1)
        .and_then(|link| link.split("</a>").next())
        .unwrap_or_default();
    assert!(
        link.contains("Plan the release<span class=\"fc-u-visually-hidden\">, running</span>"),
        "{link}"
    );
}

#[test]
fn a_row_without_a_leading_label_adds_no_hidden_text() {
    fn app() -> Element {
        rsx! { List { ListItem { headline: rsx! { "Plain" }, action: ListAction::Link("/plain".into()) } } }
    }
    assert!(!render(app).contains("fc-u-visually-hidden"));
}

#[test]
fn a_clipped_headline_keeps_its_full_text_on_the_action() {
    fn app() -> Element {
        let Ok(state) = AccessibleName::try_from("finished") else {
            return rsx! {};
        };
        rsx! { List { dense: true,
            ListItem { headline_clipped: Clipped::lines("A long conversation title", 1),
                action: ListAction::Link("/long".into()), leading_label: state }
        } }
    }
    let html = render(app);
    let link = html
        .split("<a ")
        .nth(1)
        .and_then(|link| link.split("</a>").next())
        .unwrap_or_default();
    // The pointer is over the action anywhere in the row, so the title goes there.
    // Whether the text is cut is measured in a browser; unmeasured, nothing is declared.
    assert!(!link.contains("data-fc-truncated"), "{link}");
    assert!(
        link.contains("title=\"A long conversation title\""),
        "{link}"
    );
    assert!(
        link.contains(
            ">A long conversation title<span class=\"fc-u-visually-hidden\">, finished</span>"
        ),
        "{link}"
    );
}

#[test]
fn a_clipped_headline_on_a_button_row_keeps_its_full_text_there() {
    fn app() -> Element {
        rsx! { List { dense: true,
            ListItem { headline_clipped: Clipped::lines("Draft", 1), action: ListAction::Button(EventHandler::new(|()| {})) }
        } }
    }
    let html = render(app);
    let button = html.split("<button ").nth(1).unwrap_or_default();
    assert!(button.contains("title=\"Draft\""), "{button}");
    assert!(!button.contains("data-fc-truncated"), "{button}");
}
