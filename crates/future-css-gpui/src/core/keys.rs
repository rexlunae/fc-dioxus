//! Maps gpui keystrokes to [`fc_spec::Key`] and provides shared focus/activation
//! wiring for interactive controls.

#![allow(dead_code, reason = "used by interactive components in Phase 1+")]

use gpui::{
    App, Bounds, ClickEvent, Div, FocusHandle, InteractiveElement as _, KeyboardClickEvent,
    MouseButton, Stateful, StatefulInteractiveElement as _, Window,
};
use std::rc::Rc;

pub(crate) type ClickCallback = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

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

/// Attaches keyboard-reachable focus when `focusable` is `true`, ensuring any
/// explicit `FocusHandle` participates in Tab navigation, and omits focus
/// tracking entirely when `focusable` is `false` (disabled controls).
pub(crate) fn attach_tab_focus(
    el: Stateful<Div>,
    focus_handle: Option<&FocusHandle>,
    focusable: bool,
) -> Stateful<Div> {
    if !focusable {
        return el;
    }
    if let Some(handle) = focus_handle {
        let handle = handle.clone().tab_stop(true);
        el.track_focus(&handle)
    } else {
        el.focusable().tab_stop(true)
    }
}

/// Attaches pointer click and `Enter`/`Space` keyboard activation with
/// propagation stopped so nested interactive controls do not activate parents.
pub(crate) fn attach_click_activation(
    el: Stateful<Div>,
    handler: Option<ClickCallback>,
) -> Stateful<Div> {
    if let Some(handler) = handler {
        let click_handler = Rc::clone(&handler);
        let key_handler = handler;
        el.on_click(move |event, window, cx| {
            // Keyboard activation is handled via `on_key_down` + `core::keys`
            // so key-down + key-up never double-fires.
            if matches!(event, ClickEvent::Keyboard(_)) {
                return;
            }
            cx.stop_propagation();
            click_handler(event, window, cx);
        })
        .on_key_down(move |event, window, cx| {
            if let Some(button) = activation_button(event) {
                window.prevent_default();
                cx.stop_propagation();
                let click = ClickEvent::Keyboard(KeyboardClickEvent {
                    button,
                    bounds: Bounds::default(),
                });
                key_handler(&click, window, cx);
            }
        })
    } else {
        el.on_click(|event, _, cx| {
            if !matches!(event, ClickEvent::Keyboard(_)) {
                cx.stop_propagation();
            }
        })
        .on_key_down(|event, window, cx| {
            if activation_button(event).is_some() {
                window.prevent_default();
                cx.stop_propagation();
            }
        })
    }
}

/// Blocks pointer and activation-key propagation on disabled or busy controls
/// so nested blocked controls do not leak clicks or focus to enclosing cards.
pub(crate) fn attach_blocked_guards(
    mut el: Stateful<Div>,
    block_mouse_down: bool,
) -> Stateful<Div> {
    if block_mouse_down {
        // Disabled controls are not focusable; swallow mouse-down too so clicking
        // one inside an interactive parent neither focuses nor presses the parent.
        el = el.on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        });
    }
    el.on_mouse_up(MouseButton::Left, |_, window, cx| {
        window.prevent_default();
        cx.stop_propagation();
    })
    .on_key_down(|event, window, cx| {
        if activation_button(event).is_some() {
            window.prevent_default();
            cx.stop_propagation();
        }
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
