//! AccessKit node extensions for states not exposed on `gpui::Div` in `0.3.0`.

#![allow(
    dead_code,
    reason = "used by interactive and feedback components in Tasks 6-8"
)]

use gpui::StatefulInteractiveElement;

/// Accessibility states omitted from `gpui 0.3.0`'s `Div` builder methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "mirrors the five independent boolean ARIA/AccessKit flags on NodeExtras"
)]
pub(crate) struct NodeExtras {
    /// Disabled state (`aria-disabled`).
    pub(crate) disabled: bool,
    /// Invalid input state (`aria-invalid`).
    pub(crate) invalid: bool,
    /// Read-only state (`aria-readonly`).
    pub(crate) read_only: bool,
    /// Busy state (`aria-busy`).
    pub(crate) busy: bool,
    /// Live region politeness (`aria-live`).
    pub(crate) live: Option<accesskit::Live>,
    /// Modal container state (`aria-modal`).
    pub(crate) modal: bool,
}

/// Applies `extras` directly to `node`, setting active flags and clearing
/// inactive ones.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "preserves the documented `&NodeExtras` signature"
)]
pub(crate) fn apply_node_extras(node: &mut accesskit::Node, extras: &NodeExtras) {
    if extras.disabled {
        node.set_disabled();
    } else {
        node.clear_disabled();
    }
    if extras.invalid {
        node.set_invalid(accesskit::Invalid::True);
    } else {
        node.clear_invalid();
    }
    if extras.read_only {
        node.set_read_only();
    } else {
        node.clear_read_only();
    }
    if extras.busy {
        node.set_busy();
    } else {
        node.clear_busy();
    }
    if let Some(live) = extras.live {
        node.set_live(live);
    } else {
        node.clear_live();
    }
    if extras.modal {
        node.set_modal();
    } else {
        node.clear_modal();
    }
}

/// Attaches `extras` to an interactive element's `accesskit::Node` via GPUI's
/// `a11y_synthetic_children` parent-node hook. Requires `.id(...)` and `.role(...)`
/// on the element so GPUI emits an accessibility node.
pub(crate) fn with_node_extras<E: StatefulInteractiveElement>(element: E, extras: NodeExtras) -> E {
    if extras == NodeExtras::default() {
        return element;
    }
    element.a11y_synthetic_children(move |builder| {
        apply_node_extras(builder.parent_node(), &extras);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, IntoElement, Render, Role, TestAppContext, Window, div, prelude::*};

    #[test]
    fn apply_node_extras_sets_and_clears_all_states() {
        let mut node = accesskit::Node::new(accesskit::Role::Button);
        let extras = NodeExtras {
            disabled: true,
            invalid: true,
            read_only: true,
            busy: true,
            live: Some(accesskit::Live::Assertive),
            modal: true,
        };
        apply_node_extras(&mut node, &extras);
        assert!(node.is_disabled());
        assert!(node.is_busy());
        assert_eq!(node.live(), Some(accesskit::Live::Assertive));
        assert!(node.is_modal());
        assert!(node.is_read_only());
        assert_eq!(node.invalid(), Some(accesskit::Invalid::True));

        apply_node_extras(&mut node, &NodeExtras::default());
        assert!(!node.is_disabled());
        assert!(!node.is_busy());
        assert_eq!(node.live(), None);
        assert!(!node.is_modal());
        assert!(!node.is_read_only());
        assert_eq!(node.invalid(), None);
    }

    struct ExtrasView;

    impl Render for ExtrasView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            with_node_extras(
                div()
                    .id("disabled-btn")
                    .role(Role::Button)
                    .aria_label("Save"),
                NodeExtras {
                    disabled: true,
                    busy: true,
                    ..NodeExtras::default()
                },
            )
        }
    }

    #[gpui::test]
    fn with_node_extras_attaches_to_interactive_element_cleanly(cx: &mut TestAppContext) {
        let (_view, cx) = cx.add_window_view(|_, _| ExtrasView);
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let json = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap_or_default();
        assert!(json.contains("\"Button\""));
        assert!(json.contains("\"Save\""));
    }
}
