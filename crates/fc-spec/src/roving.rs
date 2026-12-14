//! Roving focus: one tab stop for a set of items, arrows to move within it.
//!
//! A port of the arrow handling in upstream's `tabs.ts` and `toolbar.ts`: arrows follow
//! the writing direction (in RTL, Left moves forward), orientation decides which arrows
//! apply, Home and End jump to the ends, and the step wraps.

use crate::{Direction, Key, Orientation};

/// Where a key asks focus to go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    /// The next item, wrapping.
    Next,
    /// The previous item, wrapping.
    Previous,
    /// The first item.
    First,
    /// The last item.
    Last,
}

/// The move a key makes, or `None` for keys the set leaves alone, such as Left and Right
/// in a vertical list, so the page can still scroll sideways.
#[must_use]
pub fn intent(key: Key, orientation: Orientation, direction: Direction) -> Option<Move> {
    let rtl = direction == Direction::Rtl;
    match (key, orientation) {
        (Key::Home, _) => Some(Move::First),
        (Key::End, _) => Some(Move::Last),
        (Key::ArrowDown, Orientation::Vertical) => Some(Move::Next),
        (Key::ArrowUp, Orientation::Vertical) => Some(Move::Previous),
        (Key::ArrowRight, Orientation::Horizontal) => {
            Some(if rtl { Move::Previous } else { Move::Next })
        }
        (Key::ArrowLeft, Orientation::Horizontal) => {
            Some(if rtl { Move::Next } else { Move::Previous })
        }
        _ => None,
    }
}

/// The index focus moves to from `current`, skipping items `reachable` rejects.
/// `None` when nothing is reachable.
///
/// ```
/// use fc_spec::roving::{target, Move};
/// let enabled = [true, false, true, true];
/// let reachable = |i: usize| enabled.get(i).copied().unwrap_or(false);
/// assert_eq!(target(4, 0, Move::Next, reachable), Some(2));
/// assert_eq!(target(4, 3, Move::Next, reachable), Some(0));
/// assert_eq!(target(4, 0, Move::Previous, reachable), Some(3));
/// assert_eq!(target(4, 2, Move::First, reachable), Some(0));
/// assert_eq!(target(4, 0, Move::Last, reachable), Some(3));
/// assert_eq!(target(0, 0, Move::Next, reachable), None);
/// ```
#[must_use]
pub fn target(
    len: usize,
    current: usize,
    step: Move,
    reachable: impl Fn(usize) -> bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match step {
        Move::First => (0..len).find(|&i| reachable(i)),
        Move::Last => (0..len).rev().find(|&i| reachable(i)),
        Move::Next => (1..=len)
            .map(|n| (current + n) % len)
            .find(|&i| reachable(i)),
        Move::Previous => (1..=len)
            .map(|n| (current + len - n % len) % len)
            .find(|&i| reachable(i)),
    }
}
