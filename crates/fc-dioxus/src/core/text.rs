//! Text with explicit accessibility intent and validation.

pub use fc_spec::{AccessibleName, Alt, ClipMode, Clipped, EmptyName};

/// Whether a literal has no visible text, for [`name!`](crate::name)'s compile-time check.
#[doc(hidden)]
#[must_use]
pub const fn is_blank(text: &str) -> bool {
    let mut rest = text.as_bytes();
    while let [first, tail @ ..] = rest {
        if !first.is_ascii_whitespace() {
            return false;
        }
        rest = tail;
    }
    true
}

/// An [`AccessibleName`] from a string literal, checked when the program compiles.
///
/// ```
/// use fc_dioxus::{name, prelude::*};
/// let close: AccessibleName = name!("Close");
/// assert_eq!(close.as_str(), "Close");
/// ```
///
/// A blank literal does not compile:
///
/// ```compile_fail
/// let _ = fc_dioxus::name!("  ");
/// ```
#[macro_export]
macro_rules! name {
    ($text:literal) => {{
        const _: () = assert!(
            !$crate::core::text::is_blank($text),
            "accessible names must contain text"
        );
        $crate::core::text::AccessibleName::from_checked_literal($text)
    }};
}
