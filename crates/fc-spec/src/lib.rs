//! The framework-neutral half of future-css's Rust components.
//!
//! fc-dioxus and future-css-gpui render the same components. What a component *is*,
//! apart from how a framework draws it, lives here once: the shared vocabulary
//! (orientation, reading direction, navigation keys) and the small behaviours ported
//! from upstream's TypeScript (calendar arithmetic, table sorting, splitter values,
//! roving focus, frame URL checks, the context strip's state). Both renderers call
//! these, so a keyboard or sorting rule cannot drift between them.
//!
//! Larger logic belongs in upstream's model crates, not here; see fc-dioxus's
//! AGENTS.md.
#![forbid(unsafe_code)]

pub mod context;
pub mod date;
pub mod roving;
pub mod sort;
pub mod splitter;
pub mod state;
pub mod text;
pub mod url;

pub use state::{HeadingLevel, Lifecycle, MessageRole};
pub use text::{AccessibleName, Alt, ClipMode, Clipped, EmptyName};

/// The orientation of a component.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Orientation {
    /// A horizontal separator or row.
    #[default]
    Horizontal,
    /// A vertical separator or column.
    Vertical,
}

/// Inline text direction.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Direction {
    /// Left to right.
    #[default]
    Ltr,
    /// Right to left.
    Rtl,
}

impl Direction {
    /// HTML's `dir` value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }
}

/// A key that the shared behaviours respond to. Each renderer maps its own key events
/// to this, so the behaviours do not depend on any framework's event types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Key {
    /// Arrow Up.
    ArrowUp,
    /// Arrow Down.
    ArrowDown,
    /// Arrow Left.
    ArrowLeft,
    /// Arrow Right.
    ArrowRight,
    /// Home.
    Home,
    /// End.
    End,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// Enter or Return.
    Enter,
    /// Escape.
    Escape,
    /// Space.
    Space,
    /// Tab.
    Tab,
}

impl Key {
    /// The key for a DOM `KeyboardEvent.key` value, the names both Dioxus and the
    /// browser use. `None` for keys no shared behaviour handles.
    #[must_use]
    pub fn from_dom(key: &str) -> Option<Self> {
        Some(match key {
            "ArrowUp" => Self::ArrowUp,
            "ArrowDown" => Self::ArrowDown,
            "ArrowLeft" => Self::ArrowLeft,
            "ArrowRight" => Self::ArrowRight,
            "Home" => Self::Home,
            "End" => Self::End,
            "PageUp" => Self::PageUp,
            "PageDown" => Self::PageDown,
            "Enter" => Self::Enter,
            "Escape" => Self::Escape,
            " " => Self::Space,
            "Tab" => Self::Tab,
            _ => return None,
        })
    }
}
