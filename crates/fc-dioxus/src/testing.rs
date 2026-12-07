//! SSR, static accessibility and typing helpers for application tests.

mod late_host;

pub use late_host::{HostField, LateHost};

use dioxus::prelude::*;

/// Render a component tree deterministically without requiring a browser.
#[must_use]
pub fn render_to_html(element: Element) -> String {
    dioxus_ssr::render_element(element)
}

/// Audit an HTML fragment using the currently implemented static rules.
/// This is not a claim of complete WCAG conformance; see the rule catalogue.
#[must_use]
pub fn audit(html: &str) -> fc_a11y::Report {
    fc_a11y::Audit.run(&fc_a11y::Document::parse(html))
}

/// A browser script defining `window.fcReadableText(root?)`, which measures every visible
/// text node against the colours actually painted behind it (ancestor backgrounds,
/// gradient stops and opacity) and returns `{ checked, failures }`. Evaluate it in a
/// real browser page, then assert `failures` is empty: axe-core leaves text on gradient
/// or layered backgrounds as "incomplete", and this check does not.
pub const READABLE_TEXT_SCRIPT: &str = include_str!("readable-text.js");
