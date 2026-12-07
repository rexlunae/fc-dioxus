//! Text with a type role and the text utilities, from type.css and utilities.css.
use crate::{
    components::{
        layout::{tagged, HtmlTag},
        utilities::{Utility, UtilityList},
    },
    core::attrs::component_attributes,
    prelude::*,
};

/// A named type role from type.css. It changes appearance only: a heading stays a
/// heading, and a paragraph styled as a title is still a paragraph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TypeRole {
    /// Body copy.
    Body,
    /// Smaller body copy.
    BodySmall,
    /// A page or panel title.
    Title,
    /// A control or field label.
    Label,
    /// Inline code.
    Code,
    /// Heading level 1 appearance.
    Heading1,
    /// Heading level 2 appearance.
    Heading2,
    /// Heading level 3 appearance.
    Heading3,
    /// Heading level 4 appearance.
    Heading4,
    /// Heading level 5 appearance.
    Heading5,
    /// Heading level 6 appearance.
    Heading6,
}

impl TypeRole {
    /// Every role, for coverage checks.
    pub const ALL: &'static [Self] = &[
        Self::Body,
        Self::BodySmall,
        Self::Title,
        Self::Label,
        Self::Code,
        Self::Heading1,
        Self::Heading2,
        Self::Heading3,
        Self::Heading4,
        Self::Heading5,
        Self::Heading6,
    ];
    /// The upstream class.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::Body => Bem::new("fc-type-body").block(),
            Self::BodySmall => Bem::new("fc-type-body-small").block(),
            Self::Title => Bem::new("fc-type-title").block(),
            Self::Label => Bem::new("fc-type-label").block(),
            Self::Code => Bem::new("fc-type-code").block(),
            Self::Heading1 => Bem::new("fc-type-heading-1").block(),
            Self::Heading2 => Bem::new("fc-type-heading-2").block(),
            Self::Heading3 => Bem::new("fc-type-heading-3").block(),
            Self::Heading4 => Bem::new("fc-type-heading-4").block(),
            Self::Heading5 => Bem::new("fc-type-heading-5").block(),
            Self::Heading6 => Bem::new("fc-type-heading-6").block(),
        }
    }
}

/// The text colour, from the colour utilities. Every tone reads the surface's content
/// context first, so it stays readable on a feature card or an alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum TextTone {
    /// Inherit the surrounding colour.
    #[default]
    Inherit,
    /// Body text colour.
    Default,
    /// Secondary text.
    Muted,
    /// Accent text.
    Accent,
    /// Danger text.
    Danger,
}

impl TextTone {
    const fn utility(self) -> Option<Utility> {
        match self {
            Self::Inherit => None,
            Self::Default => Some(Utility::TextDefault),
            Self::Muted => Some(Utility::TextMuted),
            Self::Accent => Some(Utility::TextAccent),
            Self::Danger => Some(Utility::TextDanger),
        }
    }
}

/// A run of text: a paragraph by default, or any [`HtmlTag`].
///
/// The flags are the text utilities upstream ships, typed so a misspelt class cannot
/// compile. `overline` is a kicker above a heading or group; write its text in sentence
/// case, since the case change is presentation only.
#[component]
pub fn Text(
    /// The element to render.
    #[props(default = HtmlTag::P)]
    tag: HtmlTag,
    /// A named type role. Not `role`, which stays the ARIA attribute.
    #[props(default)]
    type_role: Option<TypeRole>,
    /// Text colour.
    #[props(default)]
    tone: TextTone,
    /// Small, tracked, upper-case kicker.
    #[props(default)]
    overline: bool,
    /// Monospace family.
    #[props(default)]
    mono: bool,
    /// Tabular figures.
    #[props(default)]
    tabular: bool,
    /// Preserve white space and line breaks.
    #[props(default)]
    prewrap: bool,
    /// Wrap ids, hashes, paths and URLs anywhere.
    #[props(default)]
    break_anywhere: bool,
    /// Select the whole value on one click.
    #[props(default)]
    select_all: bool,
    /// Further utilities.
    #[props(default)]
    utilities: Vec<Utility>,
    /// Additional consumer classes.
    #[props(default)]
    class: Option<String>,
    /// Additional global attributes.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut list: Vec<Utility> = Vec::new();
    list.extend(tone.utility());
    for (on, utility) in [
        (overline, Utility::Overline),
        (mono, Utility::Mono),
        (tabular, Utility::Tabular),
        (prewrap, Utility::Prewrap),
        (break_anywhere, Utility::BreakAnywhere),
        (select_all, Utility::SelectAll),
    ] {
        if on {
            list.push(utility);
        }
    }
    list.extend(utilities);
    let classes = ClassList::new(type_role.map_or("", TypeRole::class))
        .with(UtilityList(&list).to_string())
        .extend(class.as_deref());
    let attributes = component_attributes(attributes, classes, &[]);
    tagged(tag, attributes, children)
}
