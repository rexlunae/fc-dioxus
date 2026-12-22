//! Accessibility-tree snapshots, for parity tests against fc-dioxus.
//!
//! gpui's headless test platform records the AccessKit tree a frame produced. This
//! reduces it to what a screen reader announces (role, name, orientation, and
//! state) so the same fixture can be compared with Chrome's tree for the Dioxus
//! renderer.

use gpui::{App, ElementId, Hsla, VisualTestContext, Window};
use serde_json::Value;

/// One node of a normalised accessibility tree.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct A11yNode {
    /// The AccessKit role, as gpui names it (`Button`, `Splitter`, …).
    pub role: String,
    /// The accessible name, if any.
    pub name: Option<String>,
    /// Other announced properties, sorted by key (`orientation=Vertical`, …).
    pub properties: Vec<String>,
    /// Children in tree order.
    pub children: Vec<A11yNode>,
}

/// Activates accessibility in the test window and returns the tree under the window
/// node, or `None` when gpui recorded no tree.
///
/// This reads gpui's debug JSON (`Window::debug_a11y_tree_json`), the only form the
/// test platform exposes, so a gpui upgrade that changes its keys shows up here first.
pub fn a11y_snapshot(cx: &mut VisualTestContext) -> Option<Vec<A11yNode>> {
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let json = cx.update(|window, _| window.debug_a11y_tree_json())?;
    let tree: Value = serde_json::from_str(&json).ok()?;
    let nodes = tree.get("nodes")?;
    let root = nodes.get(tree.get("root")?.as_str()?)?;
    Some(children(nodes, root))
}

fn children(nodes: &Value, node: &Value) -> Vec<A11yNode> {
    node.get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|key| nodes.get(key.as_str()?))
        .map(|child| normalise(nodes, child))
        .collect()
}

fn normalise(nodes: &Value, node: &Value) -> A11yNode {
    let aria = node.get("aria").and_then(Value::as_object);
    let text = |key: &str| {
        aria.and_then(|aria| aria.get(key)).map(|value| {
            value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned)
        })
    };
    let mut properties: Vec<String> = aria
        .into_iter()
        .flatten()
        .filter(|(key, _)| !matches!(key.as_str(), "role" | "label"))
        .map(|(key, value)| {
            format!(
                "{key}={}",
                value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned)
            )
        })
        .collect();
    properties.sort();
    A11yNode {
        role: text("role").unwrap_or_default(),
        name: text("label"),
        properties,
        children: children(nodes, node),
    }
}

/// Returns the foreground [`Hsla`] colour most recently resolved for `id`
/// during layout, so tests can verify surface-context ink propagation directly.
#[must_use]
pub fn resolved_text_color(cx: &App, id: impl Into<ElementId>) -> Option<Hsla> {
    let target = id.into();
    let log = cx.try_global::<crate::core::surface::ResolvedTextColorLog>()?;
    let list = log.0.try_borrow().ok()?;
    list.iter()
        .find(|(entry_id, _)| *entry_id == target)
        .map(|(_, color)| *color)
}

/// Invokes the exact `accesskit::Action::Click` listener registered with GPUI
/// for `id` in `window`, returning `false` when the element registered none.
///
/// `gpui 0.3.0` keeps `Window::handle_a11y_action` `pub(crate)`, so this helper
/// invokes the exact `Rc` closure passed to `.on_a11y_action(Action::Click, ...)`.
pub fn trigger_a11y_click(window: &mut Window, cx: &mut App, id: impl Into<ElementId>) -> bool {
    let listener = crate::core::a11y::get_a11y_click_listener(
        cx,
        window.window_handle().window_id(),
        &id.into(),
    );
    if let Some(listener) = listener {
        listener(window, cx);
        true
    } else {
        false
    }
}

/// Activates accessibility and returns `(frame_number, sorted_accesskit_ids)`
/// for every node in the last tree update matching `role` and `name`.
#[must_use]
pub fn a11y_node_ids_for(
    cx: &mut VisualTestContext,
    role: &str,
    name: &str,
) -> Option<(u64, Vec<String>)> {
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let json = cx.update(|window, _| window.debug_a11y_tree_json())?;
    let tree: Value = serde_json::from_str(&json).ok()?;
    let frame_number = tree
        .get("frame")
        .and_then(|frame| frame.get("frame_number"))
        .and_then(Value::as_u64)?;
    let nodes = tree.get("nodes")?.as_object()?;
    let mut ids: Vec<String> = nodes
        .values()
        .filter(|node| {
            let aria = node.get("aria").and_then(Value::as_object);
            let node_role = aria.and_then(|a| a.get("role")).and_then(Value::as_str);
            let node_label = aria.and_then(|a| a.get("label")).and_then(Value::as_str);
            node_role == Some(role) && node_label == Some(name)
        })
        .filter_map(|node| node.get("accesskit_id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect();
    ids.sort();
    Some((frame_number, ids))
}
