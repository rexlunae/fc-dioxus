//! The neutral key vocabulary and the roving-focus decisions built on it.
#![forbid(unsafe_code)]

use fc_spec::{
    roving::{intent, Move},
    Direction, Key, Orientation,
};

#[test]
fn dom_key_names_map_to_shared_keys() {
    assert_eq!(Key::from_dom("ArrowLeft"), Some(Key::ArrowLeft));
    assert_eq!(Key::from_dom(" "), Some(Key::Space));
    assert_eq!(Key::from_dom("PageDown"), Some(Key::PageDown));
    assert_eq!(Key::from_dom("a"), None);
}

#[test]
fn arrows_follow_orientation_and_reading_direction() {
    let h = Orientation::Horizontal;
    assert_eq!(intent(Key::ArrowRight, h, Direction::Ltr), Some(Move::Next));
    assert_eq!(
        intent(Key::ArrowRight, h, Direction::Rtl),
        Some(Move::Previous)
    );
    assert_eq!(intent(Key::ArrowDown, h, Direction::Ltr), None);
    assert_eq!(
        intent(Key::ArrowDown, Orientation::Vertical, Direction::Rtl),
        Some(Move::Next)
    );
    assert_eq!(intent(Key::End, h, Direction::Ltr), Some(Move::Last));
}
