//! AccessKit node extensions for states not exposed on `gpui::Div` in `0.3.0`.

#![allow(
    dead_code,
    reason = "used by interactive and feedback components in Tasks 6-8"
)]

use gpui::{App, ElementId, Global, SharedString, StatefulInteractiveElement, Window, WindowId};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    panic::Location,
    rc::Rc,
};

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Element-id prefixes for components that auto-assign AccessKit label nodes.
pub(crate) const AUTO_ID_TEXT: &str = "fc-text";
pub(crate) const AUTO_ID_SHIMMER_TEXT: &str = "fc-shimmer-text";
pub(crate) const AUTO_ID_VISUALLY_HIDDEN: &str = "fc-visually-hidden";
pub(crate) const AUTO_ID_TRUNCATE: &str = "fc-truncate";
pub(crate) const AUTO_ID_CLAMP: &str = "fc-clamp";

type AutoIdKey = (WindowId, &'static str, &'static str, u32, u32);

#[derive(Clone, Default)]
struct AutoElementIdState {
    counters: Rc<RefCell<HashMap<AutoIdKey, u64>>>,
    clear_scheduled: Rc<Cell<bool>>,
}

impl Global for AutoElementIdState {}

fn fnv1a_hash_caller(caller: &'static Location<'static>, occurrence: u64) -> u64 {
    let mut hash = FNV_OFFSET_BASIS;
    let mut feed = |bytes: &[u8]| {
        for &byte in bytes {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
    };
    feed(caller.file().as_bytes());
    feed(&[0xff]);
    feed(&caller.line().to_le_bytes());
    feed(&caller.column().to_le_bytes());
    feed(&occurrence.to_le_bytes());
    hash
}

/// Generates a stable, per-call-site [`ElementId`] so elements without an
/// explicit `.id(...)` still receive deterministic AccessKit nodes across frames.
///
/// Counts occurrences per `(window, prefix, file, line, column)` within a single
/// render pass and clears the map once after the pass completes via `cx.defer`.
pub(crate) fn auto_element_id(
    prefix: &'static str,
    caller: &'static Location<'static>,
    window: &Window,
    cx: &mut App,
) -> ElementId {
    let (counters, clear_scheduled) = if let Some(state) = cx.try_global::<AutoElementIdState>() {
        (
            Rc::clone(&state.counters),
            Rc::clone(&state.clear_scheduled),
        )
    } else {
        let state = AutoElementIdState::default();
        let handles = (
            Rc::clone(&state.counters),
            Rc::clone(&state.clear_scheduled),
        );
        cx.set_global(state);
        handles
    };

    if !clear_scheduled.get() {
        clear_scheduled.set(true);
        let counters_to_clear = Rc::clone(&counters);
        let flag_to_reset = Rc::clone(&clear_scheduled);
        cx.defer(move |_| {
            if let Ok(mut map) = counters_to_clear.try_borrow_mut() {
                map.clear();
            }
            flag_to_reset.set(false);
        });
    }

    let key = (
        window.window_handle().window_id(),
        prefix,
        caller.file(),
        caller.line(),
        caller.column(),
    );
    let occurrence = if let Ok(mut map) = counters.try_borrow_mut() {
        let entry = map.entry(key).or_insert(0);
        let current = *entry;
        *entry = current.saturating_add(1);
        current
    } else {
        0
    };
    let hash = fnv1a_hash_caller(caller, occurrence);
    ElementId::NamedInteger(SharedString::new_static(prefix), hash)
}

pub(crate) type A11yClickListener = Rc<dyn Fn(&mut Window, &mut App)>;

#[cfg(feature = "testing")]
#[derive(Clone, Default)]
struct A11yClickRegistry(Rc<RefCell<HashMap<(WindowId, ElementId), A11yClickListener>>>);

#[cfg(feature = "testing")]
impl Global for A11yClickRegistry {}

#[cfg(feature = "testing")]
fn ensure_a11y_click_registry(
    cx: &mut App,
) -> Rc<RefCell<HashMap<(WindowId, ElementId), A11yClickListener>>> {
    if let Some(registry) = cx.try_global::<A11yClickRegistry>() {
        return Rc::clone(&registry.0);
    }
    let registry = A11yClickRegistry::default();
    let handle = Rc::clone(&registry.0);
    cx.set_global(registry);
    handle
}

/// Records the exact `Action::Click` closure registered with GPUI for `(window_id, id)`.
#[cfg(feature = "testing")]
pub(crate) fn record_a11y_click_listener(
    cx: &mut App,
    window_id: WindowId,
    id: &ElementId,
    listener: A11yClickListener,
) {
    let registry = ensure_a11y_click_registry(cx);
    if let Ok(mut map) = registry.try_borrow_mut() {
        map.insert((window_id, id.clone()), listener);
    }
}

/// Removes any recorded `Action::Click` closure for `(window_id, id)`.
#[cfg(feature = "testing")]
pub(crate) fn remove_a11y_click_listener(cx: &mut App, window_id: WindowId, id: &ElementId) {
    if let Some(registry) = cx.try_global::<A11yClickRegistry>()
        && let Ok(mut map) = registry.0.try_borrow_mut()
    {
        map.remove(&(window_id, id.clone()));
    }
}

/// Clones the recorded `Action::Click` closure for `(window_id, id)`, if present.
#[cfg(feature = "testing")]
pub(crate) fn get_a11y_click_listener(
    cx: &App,
    window_id: WindowId,
    id: &ElementId,
) -> Option<A11yClickListener> {
    let registry = cx.try_global::<A11yClickRegistry>()?;
    registry
        .0
        .try_borrow()
        .ok()?
        .get(&(window_id, id.clone()))
        .map(Rc::clone)
}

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
