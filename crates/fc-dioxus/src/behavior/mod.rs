//! Keyboard and focus behaviour shared by several components.
//!
//! The decisions themselves live in [`fc_spec`], which future-css-gpui shares, so a
//! keyboard or sorting rule cannot drift between the two renderers. These modules
//! re-export them and adapt Dioxus key events; the hooks around them only read and
//! write signals.

pub mod context;
pub mod date;
pub mod roving;
pub mod sort;
pub mod splitter;
pub mod url;

use dioxus::prelude::Key;

/// The shared key a Dioxus key event stands for, if any behaviour handles it.
pub(crate) fn spec_key(key: &Key) -> Option<fc_spec::Key> {
    Some(match key {
        Key::ArrowUp => fc_spec::Key::ArrowUp,
        Key::ArrowDown => fc_spec::Key::ArrowDown,
        Key::ArrowLeft => fc_spec::Key::ArrowLeft,
        Key::ArrowRight => fc_spec::Key::ArrowRight,
        Key::Home => fc_spec::Key::Home,
        Key::End => fc_spec::Key::End,
        Key::PageUp => fc_spec::Key::PageUp,
        Key::PageDown => fc_spec::Key::PageDown,
        Key::Enter => fc_spec::Key::Enter,
        Key::Escape => fc_spec::Key::Escape,
        Key::Tab => fc_spec::Key::Tab,
        Key::Character(text) if text == " " => fc_spec::Key::Space,
        _ => return None,
    })
}
