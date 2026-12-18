//! Maps gpui keystrokes to [`fc_spec::Key`].

#![allow(dead_code, reason = "used by interactive components in Phase 1+")]

/// Converts a gpui [`Keystroke`](gpui::Keystroke) to the framework-neutral
/// [`fc_spec::Key`] used by shared navigation helpers, or `None` if unhandled.
#[must_use]
pub(crate) fn from_keystroke(keystroke: &gpui::Keystroke) -> Option<fc_spec::Key> {
    Some(match keystroke.key.as_str() {
        "up" => fc_spec::Key::ArrowUp,
        "down" => fc_spec::Key::ArrowDown,
        "left" => fc_spec::Key::ArrowLeft,
        "right" => fc_spec::Key::ArrowRight,
        "home" => fc_spec::Key::Home,
        "end" => fc_spec::Key::End,
        "pageup" => fc_spec::Key::PageUp,
        "pagedown" => fc_spec::Key::PageDown,
        "enter" => fc_spec::Key::Enter,
        "escape" => fc_spec::Key::Escape,
        "space" => fc_spec::Key::Space,
        "tab" => fc_spec::Key::Tab,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fc_spec::Key;
    use gpui::Keystroke;

    #[test]
    fn maps_all_navigation_and_activation_keys() {
        let cases = [
            ("up", Key::ArrowUp),
            ("down", Key::ArrowDown),
            ("left", Key::ArrowLeft),
            ("right", Key::ArrowRight),
            ("home", Key::Home),
            ("end", Key::End),
            ("pageup", Key::PageUp),
            ("pagedown", Key::PageDown),
            ("enter", Key::Enter),
            ("escape", Key::Escape),
            ("space", Key::Space),
            ("tab", Key::Tab),
            ("shift-tab", Key::Tab),
        ];
        for (raw, expected) in cases {
            let parsed = Keystroke::parse(raw).ok();
            assert_eq!(parsed.as_ref().and_then(from_keystroke), Some(expected));
        }
        for unmapped in ["a", "backspace", "f1"] {
            let parsed = Keystroke::parse(unmapped).ok();
            assert!(parsed.is_some());
            assert_eq!(parsed.as_ref().and_then(from_keystroke), None);
        }
    }
}
