//! future-css components for [gpui](https://gpui.rs), kept in parity with fc-dioxus.
//!
//! gpui has no CSS engine, so each component here restates its upstream stylesheet as
//! gpui style calls. Every colour, length and duration comes from [`fc_tokens`]
//! through the [`Theme`], never a literal, so a token change upstream reaches both
//! renderers from one sync. The roles and states each component exposes to assistive
//! technology match what fc-dioxus renders for the same props; the parity tests in
//! `tests/` compare them.
//!
//! ```no_run
//! use future_css_gpui::{Theme, components::Divider};
//! # fn setup(cx: &mut gpui::App) {
//! Theme::install(cx, fc_tokens::Scheme::Light);
//! let _rule = Divider::new("section-break");
//! # }
//! ```
#![forbid(unsafe_code)]

pub mod components;
#[cfg(feature = "testing")]
pub mod testing;
mod theme;

pub use fc_spec::{Direction, Orientation};
pub use fc_tokens::{Scheme, Token};
pub use theme::{ActiveTheme, Theme};
