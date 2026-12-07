//! The text a native field shows, and when to write it.
//!
//! A host changes a text field before the field's `input` event reaches Rust. A field
//! that renders its text back as `value`, as a controlled input does, sends the host a
//! write of text it already shows, and Dioxus marks `value` volatile, so it sends that
//! write on every render of the component, whatever caused the render. On desktop and
//! mobile, Dioxus applies a render over a channel and on the next animation frame, so
//! while keys come faster than that round trip, or while anything else re-renders the
//! component as the user types, the write carries an older text than the field now
//! holds: it lands on the newer typing, the newest characters vanish (and are lost if
//! another key follows before the next render), and the caret jumps to the end. A slow
//! render widens that window and a fast one narrows it, but no render closes it.
//!
//! So a field never writes what the host reported. It writes `value` only to change
//! what the host shows: when its owner sets text the host did not report, such as
//! clearing a composer after sending, and when its element is new.
//!
//! A server renders that first text as a `value` attribute, which a browser shows in
//! an `input` but ignores on a `textarea`, and hydration writes nothing. So a field a
//! browser hydrates fills itself with its owner's text when it is mounted, if it still
//! shows nothing then.

use crate::core::{attrs::Spread, platform};
use dioxus::dioxus_core::{current_scope_id, generation, schedule_update};
use dioxus::prelude::*;
use std::sync::Arc;

/// How the host shows the text typed into a field. Set on [`FutureCss`](crate::prelude::FutureCss).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FieldText {
    /// The host's field keeps and shows its own text, as browsers, webviews and Blitz
    /// do. A field writes `value` only when its owner changes the text.
    #[default]
    Host,
    /// The host paints a field from its `value` attribute alone, as the terminal
    /// renderer does, so every change is written back for it to show. Only for hosts
    /// that apply a render before handling the next input event, where the write
    /// cannot land on newer typing.
    Echoed,
}

/// What the last render gave the element, and what the host shows.
struct Record {
    /// The scope and render generation that last gave the element its `value`. A
    /// render that does not directly follow it renders a new element.
    shown: Option<(ScopeId, usize)>,
    /// The host's text, as it last reported it or as this field last wrote it.
    host: String,
    /// The `value` attribute of the last render. `None` renders none, which every
    /// renderer applies as clearing the field.
    attribute: Option<String>,
}

/// The `value` of one native text field, written to the host only when the field's
/// owner changes the text. Create one with [`use_host_text`] in the component that
/// renders the field, handle the element's `input` event with [`HostText::report`]
/// (its `change` event, for a field that commits when it loses focus), and spread
/// [`HostText::value`] onto it:
///
/// ```
/// use fc_dioxus::prelude::*;
///
/// #[component]
/// fn Note(text: Signal<String>) -> Element {
///     let host = use_host_text();
///     let mut text = text;
///     rsx! {
///         textarea { aria_label: "Note", oninput: host.report(move |typed| text.set(typed)),
///             ..host.value(&text.read()) }
///     }
/// }
/// ```
///
/// Never give a text field a `value:` attribute instead: Dioxus writes that one on every
/// render, which is the bug this type exists to prevent.
///
/// One `HostText` serves one element, rendered in one place in the component's
/// markup. A field that is not rendered for a while gets its owner's text when it is
/// rendered again. Each field of a list, and an editor that moves from one place to
/// another (one per grid cell), is a component of its own with its own `HostText`.
#[derive(Clone, Copy)]
pub struct HostText {
    record: CopyValue<Record>,
    rerender: CopyValue<Arc<dyn Fn() + Send + Sync>>,
    mode: Option<ReadSignal<FieldText>>,
}

impl HostText {
    /// The field's `value` while its owner holds `text`, as a spread for the field's
    /// element. Call it once per render, in the markup of that element.
    ///
    /// The attribute is not volatile, so Dioxus writes it only when a render changes
    /// it, and it changes only when the owner's text differs from what the host shows.
    /// A new element is given the owner's text. Under [`FieldText::Echoed`] it is the
    /// owner's text, written on every render.
    #[must_use]
    pub fn value(self, text: &str) -> Spread {
        let echoed = self
            .mode
            .is_some_and(|mode| *mode.read() == FieldText::Echoed);
        let new = !self.continues();
        // A host that shows only what it is given gets the text on every render, as
        // Dioxus gives a `value:` attribute.
        let value = Attribute::new("value", self.attribute(text, echoed, new), None, echoed);
        // Only the render that creates the element can be hydrated, and an empty field
        // needs no filling. Every other render, and every host that does not hydrate,
        // leaves the listener out: Dioxus sends a mounted event for each `onmounted` an
        // element has, so the element's own listeners would run twice.
        if platform::HYDRATES && new && !text.is_empty() {
            return crate::spread![value, fill_when_mounted(text)];
        }
        crate::spread![value]
    }

    /// Whether this render follows the one that last gave the element its `value`, so
    /// renders the same element. Otherwise the element is new.
    fn continues(self) -> bool {
        let (scope, render) = (current_scope_id(), generation());
        self.record
            .read()
            .shown
            .is_some_and(|(shown, at)| shown == scope && render.saturating_sub(at) <= 1)
    }

    fn attribute(mut self, text: &str, echoed: bool, new: bool) -> Option<String> {
        let mut record = self.record.write();
        record.shown = Some((current_scope_id(), generation()));
        if echoed || new {
            text.clone_into(&mut record.host);
            record.attribute = Some(text.to_owned());
        } else if record.host != text {
            let attribute = if text.is_empty() {
                // Removing the attribute clears a field on every renderer, so an empty
                // `value` and none alternate and a clear always differs from the last.
                if record.attribute.as_deref() == Some("") {
                    None
                } else {
                    Some(String::new())
                }
            } else if record.attribute.as_deref() == Some(text) {
                // The diff sees no change in the same text as the last render, and
                // would leave the host showing what was typed since. Render the host's
                // own text, which changes nothing there, and this text on the next
                // render.
                (self.rerender.read())();
                let shown = record.host.clone();
                record.attribute = Some(shown);
                return record.attribute.clone();
            } else {
                Some(text.to_owned())
            };
            text.clone_into(&mut record.host);
            record.attribute = attribute;
        }
        record.attribute.clone()
    }

    /// The field's `input` handler, or its `change` handler if it commits when it
    /// loses focus: records the text the host reported, which it already shows, and
    /// passes it to `report`.
    pub fn report(
        self,
        mut report: impl FnMut(String) + 'static,
    ) -> impl FnMut(FormEvent) + 'static {
        let mut record = self.record;
        move |event: FormEvent| {
            let typed = event.value();
            typed.clone_into(&mut record.write().host);
            report(typed);
            // An owner that refuses the text changes nothing a render would follow, so
            // the field renders anyway, and puts the owner's text back.
            (self.rerender.read())();
        }
    }
}

/// Fills a hydrated field with `text` when it is mounted, if it shows nothing then. See
/// [`platform::fill_empty_text_area`].
fn fill_when_mounted(text: &str) -> Attribute {
    let text = text.to_owned();
    dioxus::html::events::onmounted(move |event: MountedEvent| {
        platform::fill_empty_text_area(&event.data(), &text);
    })
}

/// A [`HostText`] for one native text field. Call it in the component that renders the
/// field, unconditionally like every hook.
#[must_use]
pub fn use_host_text() -> HostText {
    let mode = use_hook(try_consume_context::<ReadSignal<FieldText>>);
    let rerender = use_hook(|| CopyValue::new(schedule_update()));
    let record = use_hook(|| {
        CopyValue::new(Record {
            shown: None,
            host: String::new(),
            attribute: None,
        })
    });
    HostText {
        record,
        rerender,
        mode,
    }
}
