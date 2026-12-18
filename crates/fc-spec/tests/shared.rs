//! Shared text, heading, lifecycle, and message role types.
#![forbid(unsafe_code)]

use fc_spec::{
    AccessibleName, Alt, ClipMode, Clipped, EmptyName, HeadingLevel, Lifecycle, MessageRole,
};

#[test]
fn accessible_name_and_alt_enforce_non_empty_text() {
    assert_eq!(AccessibleName::try_from("  "), Err(EmptyName));
    let close = AccessibleName::try_from(" Close ");
    assert_eq!(close.as_ref().map(AccessibleName::as_str), Ok("Close"));
    assert_eq!(
        close.as_ref().map(ToString::to_string).as_deref(),
        Ok("Close")
    );
    assert_eq!(
        AccessibleName::try_from(String::from("Save"))
            .as_ref()
            .map(AccessibleName::as_str),
        Ok("Save")
    );
    assert_eq!(
        AccessibleName::from_checked_literal("  Help  ").as_str(),
        "Help"
    );

    let decorative = Alt::Decorative;
    assert_eq!(decorative, Alt::Decorative);
    if let Ok(name) = close {
        assert_ne!(Alt::Text(name), Alt::Decorative);
    }
}

#[test]
fn clipped_preserves_full_text_and_mode() {
    let full = Clipped::full("Ready");
    assert_eq!(full.full_text(), "Ready");
    assert_eq!(full.shown(), "Ready");
    assert_eq!(full.mode(), ClipMode::Full);
    assert!(!full.is_truncated());

    let lines = Clipped::lines("Long line", 2);
    assert_eq!(lines.full_text(), "Long line");
    assert_eq!(lines.shown(), "Long line");
    assert_eq!(lines.mode(), ClipMode::Lines(2));
    assert!(lines.is_truncated());

    let id = Clipped::chars("9f2c1e04b7a3", 7);
    assert_eq!(id.full_text(), "9f2c1e04b7a3");
    assert_eq!(id.shown(), "9f2c1e0…");
    assert_eq!(id.mode(), ClipMode::Chars(7));
    assert!(id.is_truncated());

    let short = Clipped::chars("short", 7);
    assert_eq!(short.shown(), "short");
    assert!(!short.is_truncated());
}

#[test]
fn heading_lifecycle_and_message_role_contracts() {
    assert_eq!(HeadingLevel::default(), HeadingLevel::H3);

    assert_eq!(Lifecycle::ALL.len(), 8);
    assert!(!Lifecycle::Pending.is_settled());
    assert!(!Lifecycle::Queued.is_settled());
    assert!(!Lifecycle::Streaming.is_settled());
    assert!(!Lifecycle::Running.is_settled());
    assert!(Lifecycle::Complete.is_settled());
    assert!(Lifecycle::Aborted.is_settled());
    assert!(Lifecycle::Denied.is_settled());
    assert!(Lifecycle::Error.is_settled());
    assert_eq!(Lifecycle::Streaming.as_str(), "streaming");
    assert_eq!(Lifecycle::Complete.as_str(), "complete");

    assert_eq!(MessageRole::User.as_str(), "user");
    assert_eq!(MessageRole::Assistant.as_str(), "assistant");
    assert_eq!(MessageRole::System.as_str(), "system");
    assert_eq!(MessageRole::Tool.as_str(), "tool");
}
