//! The utility classes from utilities.css, as a typed list.
//!
//! Utilities are upstream's escape hatch: spacing, alignment and colour on an element
//! no component owns. The enum keeps them typo-proof without making them a styling API.
//! Layout primitives and [`Text`](crate::prelude::Text) take `utilities: Vec<Utility>`;
//! a plain element takes `class: utility_classes(&[..])`.
//! `.fc-u-visually-hidden` is not here: hidden text is a component concern, rendered by
//! the components that need it.
use crate::core::class::Bem;
use std::fmt;

macro_rules! utilities {
    ($($(#[$doc:meta])* $variant:ident => $bem:expr),* $(,)?) => {
        /// One utility class from upstream's utilities.css.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Utility {
            $($(#[$doc])* $variant),*
        }
        impl Utility {
            /// Every utility, for coverage checks.
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
            /// The upstream class.
            #[must_use]
            pub const fn class(self) -> &'static str {
                match self { $(Self::$variant => $bem.block()),* }
            }
        }
    };
}

utilities! {
    /// Body text colour, following the surface's content context.
    TextDefault => Bem::new("fc-u-text-default"),
    /// Secondary text colour, following the surface's content context.
    TextMuted => Bem::new("fc-u-text-muted"),
    /// Accent text colour.
    TextAccent => Bem::new("fc-u-text-accent"),
    /// Danger text colour.
    TextDanger => Bem::new("fc-u-text-danger"),
    /// Align text to the start edge.
    TextStart => Bem::new("fc-u-text-start"),
    /// Centre text.
    TextCenter => Bem::new("fc-u-text-center"),
    /// Align text to the end edge.
    TextEnd => Bem::new("fc-u-text-end"),
    /// A small, tracked, upper-case kicker. Write the text in sentence case.
    Overline => Bem::new("fc-u-overline"),
    /// Monospace family outside a code block.
    Mono => Bem::new("fc-u-mono"),
    /// Tabular figures for numbers that are compared.
    Tabular => Bem::new("fc-u-tabular"),
    /// Preserve white space and line breaks.
    Prewrap => Bem::new("fc-u-prewrap"),
    /// Let ids, hashes, paths and URLs wrap anywhere instead of widening the column.
    BreakAnywhere => Bem::new("fc-u-break-anywhere"),
    /// Select the whole value on one click, for something copied exactly.
    SelectAll => Bem::new("fc-u-select-all"),
    /// Isolate a value of unknown direction; prefer `<bdi>` where possible.
    Bidi => Bem::new("fc-u-bidi"),
    /// Canvas background.
    BgCanvas => Bem::new("fc-u-bg-canvas"),
    /// Surface background.
    BgSurface => Bem::new("fc-u-bg-surface"),
    /// Subtle background.
    BgSubtle => Bem::new("fc-u-bg-subtle"),
    /// Raised shadow.
    ShadowRaised => Bem::new("fc-u-shadow-raised"),
    /// Escape a container's inline padding to the viewport edges.
    FullBleed => Bem::new("fc-u-full-bleed"),
    /// Smooth scrolling, which upstream turns off under reduced motion.
    ScrollSmooth => Bem::new("fc-u-scroll-smooth"),
    /// Remove from rendering and the accessibility tree.
    Hidden => Bem::new("fc-u-hidden"),
    /// No margin.
    M0 => Bem::new("fc-u-m-0"),
    /// Block-start margin of `--fc-space-4`.
    Mt4 => Bem::new("fc-u-mt-4"),
    /// Block-end margin of `--fc-space-4`.
    Mb4 => Bem::new("fc-u-mb-4"),
    /// No padding.
    P0 => Bem::new("fc-u-p-0"),
    /// Padding of `--fc-space-2`.
    P2 => Bem::new("fc-u-p-2"),
    /// Padding of `--fc-space-4`.
    P4 => Bem::new("fc-u-p-4"),
    /// Padding of `--fc-space-6`.
    P6 => Bem::new("fc-u-p-6"),
    /// Inline padding of `--fc-space-4`.
    Px4 => Bem::new("fc-u-px-4"),
    /// Block padding of `--fc-space-2`.
    Py2 => Bem::new("fc-u-py-2"),
}

/// A list of utilities, displayed as their space-separated classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtilityList<'a>(pub &'a [Utility]);

impl fmt::Display for UtilityList<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, utility) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str(" ")?;
            }
            f.write_str(utility.class())?;
        }
        Ok(())
    }
}

/// The class attribute for a plain element that only needs utilities.
///
/// ```
/// use fc_dioxus::prelude::*;
/// assert_eq!(
///     utility_classes(&[Utility::Mono, Utility::BreakAnywhere]),
///     format!("{} {}", Utility::Mono.class(), Utility::BreakAnywhere.class())
/// );
/// ```
#[must_use]
pub fn utility_classes(utilities: &[Utility]) -> String {
    UtilityList(utilities).to_string()
}
