use fc_dioxus::prelude::*;

// example:start
/// Finished steps that can be returned to, the step being worked on, one that needs
/// attention, a finished step opened again, steps on a feature card, and a column.
#[component]
pub fn States() -> Element {
    let back = StepAction::Link("#steps".to_owned());
    let open = StepAction::Button(EventHandler::new(|()| {}));
    rsx! {
        Steps { label: name!("Connect a provider"),
            Step { state: StepState::Complete, action: back.clone(), hint: rsx! { "Anthropic" }, "Choose a provider" }
            Step { state: StepState::Complete, action: back.clone(), "Sign in" }
            Step { current: true, hint: rsx! { "Two of five chosen" }, "Choose models" }
            Step { "Try it" }
        }
        Steps { label: name!("Set up the gateway"),
            Step { current: true, "Where it runs" }
            Step { "Security" }
            Step { "First conversation" }
        }
        Steps { label: name!("Import settings"),
            Step { state: StepState::Complete, action: open.clone(), hint: rsx! { "Codex" }, "Choose a source" }
            Step { state: StepState::Failed, action: open.clone(), hint: rsx! { "Two files could not be read" }, "Read the files" }
            Step { "Review" }
            Step { action: open.clone(), availability: Availability::Disabled, "Done" }
        }
        Steps { label: name!("Add a messenger"),
            Step { state: StepState::Complete, current: true, hint: rsx! { "Matrix" }, "Choose a service" }
            Step { state: StepState::Complete, action: back.clone(), "Credentials" }
            Step { "Test message" }
        }
        Steps { label: name!("Pair another device"), vertical: true,
            Step { state: StepState::Complete, action: back.clone(), hint: rsx! { "Unlocked on this device" }, "Unlock the vault" }
            Step { current: true, hint: rsx! { "The code is valid for ten minutes" }, "Show the pairing code" }
            Step { "Confirm on the other device" }
            Step { "Finish" }
        }
        // Words follow the surface's own ink, so steps read on a feature card too.
        Card { variant: CardVariant::Feature,
            Steps { label: name!("Set up, on a feature card"),
                Step { state: StepState::Complete, action: back.clone(), hint: rsx! { "Running" }, "Start the gateway" }
                Step { state: StepState::Failed, action: open.clone(), hint: rsx! { "Unavailable here" }, "Unlock the vault" }
                Step { current: true, action: open.clone(), hint: rsx! { "To do" }, "Connect a provider" }
                Step { action: open.clone(), hint: rsx! { "To do" }, "First conversation" }
            }
        }
        // Below 32rem of room, a row keeps every marker and only the current step's words.
        Steps { label: name!("Connect a provider, last step"),
            Step { state: StepState::Complete, action: back.clone(), "Choose a provider" }
            Step { state: StepState::Complete, action: back.clone(), "Sign in" }
            Step { state: StepState::Complete, action: back.clone(), "Choose models" }
            Step { current: true, hint: rsx! { "Then you are done" }, "Send your first conversation" }
        }
        Steps { label: name!("Connect a provider, narrow"),
            Step { state: StepState::Complete, action: back.clone(), hint: rsx! { "Anthropic" }, "Choose a provider" }
            Step { state: StepState::Complete, action: back, "Sign in" }
            Step { current: true, "Choose models" }
            Step { "Try it" }
        }
    }
}
