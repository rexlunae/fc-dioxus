//! State shared across components, without inventing new upstream values.

use super::id::Id;
use dioxus::prelude::EventHandler;

pub use fc_spec::{HeadingLevel, Lifecycle, MessageRole, Orientation};

/// Whether a control can be activated, and whether it remains discoverable.
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Availability {
    /// The action is available.
    #[default]
    Enabled,
    /// Native disabled state, removed from sequential focus.
    Disabled,
    /// Focusable but inactive; visible explanatory text is referenced by ID.
    Unavailable {
        /// ID of the element explaining the unavailable action.
        reason: Id,
    },
}
impl Availability {
    /// `Enabled` when `enabled`, otherwise `Disabled`: the common case of a
    /// control that is only usable while a condition holds. A control whose
    /// reason should stay discoverable uses `Unavailable` instead.
    #[must_use]
    pub const fn enabled_when(enabled: bool) -> Self {
        if enabled {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }

    /// Drop activation handlers for both forms of unavailability.
    #[must_use]
    pub fn guard<T: 'static>(&self, handler: Option<EventHandler<T>>) -> Option<EventHandler<T>> {
        if *self == Self::Enabled {
            handler
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_when_maps_a_condition_to_enabled_or_disabled() {
        assert_eq!(Availability::enabled_when(true), Availability::Enabled);
        assert_eq!(Availability::enabled_when(false), Availability::Disabled);
    }
}
