//! Roving focus: one tab stop for a set of items, arrows to move within it.
//!
//! The key decisions are [`fc_spec::roving`], shared with future-css-gpui; this module
//! keeps the Dioxus roster that tracks a set's mounted members.

use crate::{core::state::Orientation, theme::Direction};
use dioxus::prelude::*;
use std::rc::Rc;

pub use fc_spec::roving::{target, Move};

/// The move a key makes, or `None` for keys the set leaves alone, such as Left and Right
/// in a vertical list, so the page can still scroll sideways. Shared with
/// future-css-gpui through [`fc_spec::roving::intent`].
#[must_use]
pub fn intent(key: &Key, orientation: Orientation, direction: Direction) -> Option<Move> {
    fc_spec::roving::intent(super::spec_key(key)?, orientation, direction)
}

/// One member of a roving set.
#[derive(Clone)]
pub(crate) struct Member {
    pub(crate) key: u64,
    pub(crate) value: String,
    /// Can take focus at all (not natively disabled).
    pub(crate) focusable: bool,
    /// Can be chosen (neither disabled nor unavailable).
    pub(crate) enabled: bool,
    pub(crate) mounted: Option<Rc<MountedData>>,
}

/// The members of a set in the order they first rendered, which is document order for
/// children written in place.
#[derive(Clone, Copy)]
pub(crate) struct Roster {
    members: Signal<Vec<Member>>,
    next: Signal<u64>,
}
impl Roster {
    pub(crate) fn new() -> Self {
        Self {
            members: Signal::new(Vec::new()),
            next: Signal::new(0),
        }
    }
    /// Snapshot without subscribing.
    pub(crate) fn peek(&self) -> Vec<Member> {
        self.members.peek().clone()
    }
    /// Snapshot, re-rendering the caller when membership changes.
    pub(crate) fn read(&self) -> Vec<Member> {
        self.members.read().clone()
    }
    fn join(mut self, value: String, focusable: bool, enabled: bool) -> u64 {
        let key = *self.next.peek();
        self.next.set(key + 1);
        self.members.write().push(Member {
            key,
            value,
            focusable,
            enabled,
            mounted: None,
        });
        key
    }
    fn update(mut self, key: u64, value: &str, focusable: bool, enabled: bool) {
        let stale = self.members.peek().iter().any(|m| {
            m.key == key && (m.value != value || m.focusable != focusable || m.enabled != enabled)
        });
        if stale {
            if let Some(member) = self.members.write().iter_mut().find(|m| m.key == key) {
                value.clone_into(&mut member.value);
                member.focusable = focusable;
                member.enabled = enabled;
            }
        }
    }
    pub(crate) fn mount(mut self, key: u64, mounted: Rc<MountedData>) {
        if let Some(member) = self.members.write().iter_mut().find(|m| m.key == key) {
            member.mounted = Some(mounted);
        }
    }
    fn leave(mut self, key: u64) {
        self.members.write().retain(|m| m.key != key);
    }
}

/// Join the nearest roster for as long as the calling component lives. Returns the
/// member's key, or `None` outside a roster.
pub(crate) fn use_member(value: &str, focusable: bool, enabled: bool) -> Option<(Roster, u64)> {
    let roster = try_consume_context::<Roster>();
    let joined = use_hook(|| roster.map(|r| (r, r.join(value.to_owned(), focusable, enabled))));
    if let Some((roster, key)) = joined {
        roster.update(key, value, focusable, enabled);
    }
    use_drop(move || {
        if let Some((roster, key)) = joined {
            roster.leave(key);
        }
    });
    joined
}

/// Move focus to a member after a key press.
pub(crate) fn focus(member: &Member) {
    if let Some(mounted) = member.mounted.clone() {
        spawn(async move {
            let _ = mounted.set_focus(true).await;
        });
    }
}
