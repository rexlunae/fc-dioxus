//! Calendar arithmetic for the date picker, ported from upstream's `datepicker.ts`.
//! Shared with future-css-gpui through [`fc_spec::date`]; this adds the Dioxus key
//! adapter.

pub use fc_spec::date::{days_in_month, leading_blanks, Date, InvalidDate};

/// Where a key moves focus from `current`, as upstream's date grid does: arrows by a day
/// (swapped in RTL) or a week, Home and End to the ends of the week, Page Up and Down by
/// a month, or a year with Shift.
#[must_use]
pub fn key_target(
    key: &dioxus::prelude::Key,
    shift: bool,
    rtl: bool,
    current: Date,
    first_day_of_week: u8,
) -> Option<Date> {
    fc_spec::date::key_target(
        super::spec_key(key)?,
        shift,
        rtl,
        current,
        first_day_of_week,
    )
}
