//! Steps: where someone is in a task with an order.
use dioxus::prelude::*;
use fc_dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn each_state_is_marked_and_said_in_words() {
    fn app() -> Element {
        rsx! { Steps { label: name!("Import settings"),
            Step { state: StepState::Complete, action: StepAction::Link("/import/source".into()), hint: rsx! { "Codex" }, "Choose a source" }
            Step { state: StepState::Failed, current: true, "Read the files" }
            Step { "Review" }
        } }
    }
    let html = render(app);
    assert!(
        html.contains("<ol role=\"list\" aria-label=\"Import settings\" class=\"fc-steps\">"),
        "{html}"
    );
    let steps: Vec<&str> = html.split("<li ").skip(1).collect();
    assert_eq!(steps.len(), 3, "{html}");
    let [done, failed, upcoming] = steps.as_slice() else {
        return;
    };
    assert!(
        done.contains("data-fc-state=\"complete\"") && !done.contains("aria-current"),
        "{done}"
    );
    assert!(
        done.contains("<a class=\"fc-steps__body\" href=\"/import/source\""),
        "{done}"
    );
    assert!(
        done.contains("class=\"fc-u-visually-hidden\">Completed: </span>Choose a source"),
        "{done}"
    );
    assert!(
        done.contains("class=\"fc-steps__hint\">Codex</span>"),
        "{done}"
    );
    assert!(
        failed.contains("aria-current=\"step\"") && failed.contains("data-fc-state=\"error\""),
        "{failed}"
    );
    assert!(
        failed.contains(">Needs attention: </span>Read the files"),
        "{failed}"
    );
    assert!(
        failed.contains("<span class=\"fc-steps__body\">"),
        "{failed}"
    );
    assert!(
        !upcoming.contains("data-fc-state") && !upcoming.contains("fc-u-visually-hidden"),
        "{upcoming}"
    );
    // The marker shows the list's own number or a sign: it is never read.
    assert_eq!(
        html.matches("class=\"fc-steps__marker\" aria-hidden=\"true\"")
            .count(),
        3,
        "{html}"
    );
}

#[test]
fn a_column_says_so_in_its_class() {
    fn app() -> Element {
        rsx! { Steps { label: name!("Pair a device"), vertical: true, Step { current: true, "Unlock" } } }
    }
    let html = render(app);
    assert!(
        html.contains("class=\"fc-steps fc-steps--vertical\""),
        "{html}"
    );
}

#[test]
fn an_unavailable_step_cannot_be_chosen() {
    fn app() -> Element {
        rsx! { Steps { label: name!("Import settings"),
            Step { action: StepAction::Button(EventHandler::new(|()| {})), availability: Availability::Disabled, "Done" }
            Step { action: StepAction::Link("/done".into()), availability: Availability::Disabled, "Finish" }
        } }
    }
    let html = render(app);
    assert!(
        html.contains("<button class=\"fc-steps__body\" type=\"button\" disabled"),
        "{html}"
    );
    // A link has no disabled attribute: it loses its address and says it is disabled.
    assert!(
        html.contains("<a class=\"fc-steps__body\" aria-disabled=\"true\""),
        "{html}"
    );
    assert!(!html.contains("href=\"/done\""), "{html}");
}

#[test]
fn the_words_for_a_state_can_be_translated() {
    fn app() -> Element {
        rsx! { Steps { label: name!("Importer"),
            Step { state: StepState::Complete, complete_word: "Terminé", "Source" }
        } }
    }
    let html = render(app);
    assert!(html.contains(">Terminé: </span>Source"), "{html}");
}
