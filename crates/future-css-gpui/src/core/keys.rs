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

/// Returns the GPUI [`KeyboardButton`](gpui::KeyboardButton) when `event` is an
/// unmodified, non-repeated `Enter` or `Space` activation keystroke.
#[must_use]
pub(crate) fn activation_button(event: &gpui::KeyDownEvent) -> Option<gpui::KeyboardButton> {
    if event.is_held || event.keystroke.modifiers.modified() {
        return None;
    }
    match from_keystroke(&event.keystroke)? {
        fc_spec::Key::Enter => Some(gpui::KeyboardButton::Enter),
        fc_spec::Key::Space => Some(gpui::KeyboardButton::Space),
        _ => None,
    }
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

    #[test]
    fn activation_button_accepts_only_unmodified_non_held_enter_and_space() {
        let make = |raw: &'static str, is_held: bool| {
            Keystroke::parse(raw)
                .ok()
                .map(|keystroke| gpui::KeyDownEvent {
                    keystroke,
                    is_held,
                    prefer_character_input: false,
                })
        };

        assert_eq!(
            make("enter", false).as_ref().and_then(activation_button),
            Some(gpui::KeyboardButton::Enter)
        );
        assert_eq!(
            make("space", false).as_ref().and_then(activation_button),
            Some(gpui::KeyboardButton::Space)
        );
        assert_eq!(
            make("enter", true).as_ref().and_then(activation_button),
            None
        );
        assert_eq!(
            make("ctrl-enter", false)
                .as_ref()
                .and_then(activation_button),
            None
        );
        assert_eq!(
            make("shift-space", false)
                .as_ref()
                .and_then(activation_button),
            None
        );
        assert_eq!(
            make("tab", false).as_ref().and_then(activation_button),
            None
        );
    }
}
