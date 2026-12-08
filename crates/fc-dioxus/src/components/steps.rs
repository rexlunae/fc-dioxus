//! Where someone is in a task that has an order, from steps.css.
use crate::{
    core::{
        assets,
        attrs::{availability_attributes, component_attributes, named_state_attribute},
    },
    prelude::*,
    theme::use_stylesheets,
};
const BEM: Bem = Bem::new("fc-steps");
const HIDDEN: Bem = Bem::new("fc-u-visually-hidden");
fc_modifier! { enum StepsLayout for BEM { Row => None, Column => "vertical" } }

/// The steps of one task, in order. The marker of each [`Step`] counts with the list,
/// so adding a step renumbers the ones after it.
#[component]
pub fn Steps(
    /// Names the task, such as "Connect a provider".
    label: AccessibleName,
    /// Stack the steps in a column, for a rail beside the task. A row narrower than
    /// 32rem keeps every marker but only the current step's words on screen (with no
    /// current step, those of a failed step), so a row should mark its current step.
    #[props(default)]
    vertical: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let layout = if vertical {
        StepsLayout::Column
    } else {
        StepsLayout::Row
    };
    let attributes = component_attributes(
        attributes,
        ClassList::new(BEM.block())
            .with_modifier(BEM, layout)
            .extend(class.as_deref()),
        &["aria-label", "role"],
    );
    // role="list": Safari drops the role of a list whose markers are removed.
    rsx! {
        if use_stylesheets() { document::Stylesheet { href: assets::COMPONENTS_STEPS_CSS } }
        ol { role: "list", aria_label: label.to_string(), ..attributes, {children} }
    }
}

/// How far a [`Step`] has got. Whether it is the step being worked on is separate:
/// see [`Step`]'s `current`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StepState {
    /// Not reached yet, or not finished.
    #[default]
    Upcoming,
    /// Finished: the marker is a check and the line to the next step is coloured.
    Complete,
    /// Needs attention before the task can go on.
    Failed,
}

/// What choosing a [`Step`] does.
#[derive(Debug, Default, Clone, PartialEq)]
pub enum StepAction {
    /// The step cannot be returned to from here.
    #[default]
    None,
    /// The step has an address of its own.
    Link(String),
    /// The step is opened within the page.
    Button(EventHandler<()>),
}

/// One step of [`Steps`]. Its children are the step's label.
#[component]
pub fn Step(
    #[props(default)] state: StepState,
    /// The step being worked on. A finished step opened again is current and complete.
    #[props(default)]
    current: bool,
    #[props(default)] action: StepAction,
    #[props(default)] availability: Availability,
    /// Under the label: what was chosen in a finished step, or what this one asks for.
    #[props(default)]
    hint: Option<Element>,
    /// Read before the label of a complete step, because the check mark is decorative.
    #[props(default = "Completed".to_owned())]
    complete_word: String,
    /// Read before the label of a failed step.
    #[props(default = "Needs attention".to_owned())]
    failed_word: String,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut attributes = component_attributes(
        attributes,
        ClassList::new(&BEM.element("step")).extend(class.as_deref()),
        &["aria-current"],
    );
    match state {
        StepState::Upcoming => {}
        StepState::Complete => attributes.push(named_state_attribute("complete")),
        StepState::Failed => attributes.push(named_state_attribute("error")),
    }
    let said = match state {
        StepState::Upcoming => None,
        StepState::Complete => Some(complete_word),
        StepState::Failed => Some(failed_word),
    };
    let body = BEM.element("body");
    let inner = rsx! {
        span { class: BEM.element("marker"), aria_hidden: "true" }
        span { class: BEM.element("text"),
            span { class: BEM.element("label"),
                if let Some(word) = said { span { class: HIDDEN.block(), "{word}: " } }
                {children}
            }
            if let Some(hint) = hint { span { class: BEM.element("hint"), {hint} } }
        }
    };
    let blocked = availability != Availability::Enabled;
    let item = match action {
        StepAction::None => rsx! { span { class: body, {inner} } },
        StepAction::Link(href) => {
            let link = crate::core::link::use_link((!blocked).then_some(href));
            let href = link.href.clone();
            // Links have no disabled attribute, so both kinds of unavailability are ARIA.
            let state = match &availability {
                Availability::Disabled => {
                    crate::spread![Attribute::new("aria-disabled", "true", None, false)]
                }
                other => availability_attributes(other),
            };
            rsx! {
                a { class: body, href, onclick: move |event| { link.follow(&event); }, ..state, {inner} }
            }
        }
        StepAction::Button(onclick) => {
            let state = availability_attributes(&availability);
            rsx! {
                button { class: body, r#type: "button",
                    onclick: move |_| if !blocked { onclick.call(()); }, ..state, {inner} }
            }
        }
    };
    rsx! {
        li { aria_current: current.then_some("step"), ..attributes, {item} }
    }
}
