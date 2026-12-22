//! Initials or image avatars, presence badges, and overlapping avatar groups from `avatar.css`.

use crate::{
    AccessibleName, ActiveTheme, Alt, Theme, Token,
    core::styling::{
        AVATAR_FONT_RATIO, AVATAR_GROUP_OVERLAP_RATIO, AVATAR_LG_REMS, AVATAR_MD_REMS,
        AVATAR_SM_REMS, AVATAR_STATUS_MIN_REMS, AVATAR_STATUS_RATIO, AVATAR_XL_REMS,
        AVATAR_XS_REMS, inset_end, layout_rems, margin_start, relative_line_height, row_direction,
        scaled_length, zero_length,
    },
};
use gpui::{
    AbsoluteLength, AnyElement, App, ElementId, Hsla, ImageSource, IntoElement, ObjectFit,
    ParentElement, Refineable, RenderOnce, Role, SharedString, StyleRefinement, Styled, Window,
    div, img, prelude::*,
};

/// Avatar sizes matching `.fc-avatar--xs` through `.fc-avatar--xl` in `avatar.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum AvatarSize {
    /// Extra small (`1.25rem`); defaults to a single derived initial.
    Xs,
    /// Small (`1.5rem`).
    Sm,
    /// Medium (`2rem`, upstream's default).
    #[default]
    Md,
    /// Large (`2.75rem`).
    Lg,
    /// Extra large (`4rem`).
    Xl,
}

impl AvatarSize {
    /// Every avatar size step.
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl];

    const fn rem_units(self) -> f32 {
        match self {
            Self::Xs => AVATAR_XS_REMS,
            Self::Sm => AVATAR_SM_REMS,
            Self::Md => AVATAR_MD_REMS,
            Self::Lg => AVATAR_LG_REMS,
            Self::Xl => AVATAR_XL_REMS,
        }
    }

    /// Resolves the square avatar dimension in `theme`.
    #[must_use]
    pub fn length(self, theme: Theme) -> Option<AbsoluteLength> {
        layout_rems(theme, self.rem_units())
    }

    fn font_size(self, theme: Theme) -> Option<AbsoluteLength> {
        layout_rems(theme, self.rem_units() * AVATAR_FONT_RATIO)
    }

    fn overlap_offset(self, theme: Theme) -> Option<AbsoluteLength> {
        layout_rems(theme, self.rem_units() * AVATAR_GROUP_OVERLAP_RATIO)
    }

    fn status_size(self, theme: Theme) -> Option<AbsoluteLength> {
        let units = (self.rem_units() * AVATAR_STATUS_RATIO).max(AVATAR_STATUS_MIN_REMS);
        layout_rems(theme, units)
    }
}

/// Presence indicator displayed on an [`Avatar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AvatarStatus {
    /// Actively available (`--fc-color-success-bg`).
    Online,
    /// Idle or temporarily away (`--fc-color-warning-bg`).
    Away,
    /// Occupied / do not disturb (`--fc-color-danger-bg`).
    Busy,
    /// Disconnected / offline (`--fc-color-text-subtle`).
    Offline,
}

impl AvatarStatus {
    /// Every presence status variant.
    pub const ALL: &'static [Self] = &[Self::Online, Self::Away, Self::Busy, Self::Offline];

    /// Resolves the indicator colour from `theme`.
    #[must_use]
    pub fn color(self, theme: Theme) -> Hsla {
        let token = match self {
            Self::Online => Token::ColorSuccessBg,
            Self::Away => Token::ColorWarningBg,
            Self::Busy => Token::ColorDangerBg,
            Self::Offline => Token::ColorTextSubtle,
        };
        theme.color(token)
    }

    /// Human-readable status description announced alongside a named avatar.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Away => "Away",
            Self::Busy => "Busy",
            Self::Offline => "Offline",
        }
    }
}

/// Derives uppercase initials from the first and last whitespace-separated words,
/// at most `count` characters, splitting on Unicode scalar values rather than bytes.
#[must_use]
pub fn initials(name: &str, count: usize) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let first = words.first().and_then(|word| word.chars().next());
    let last = if words.len() > 1 {
        words.last().and_then(|word| word.chars().next())
    } else {
        None
    };
    [first, last]
        .into_iter()
        .flatten()
        .take(count)
        .flat_map(char::to_uppercase)
        .collect()
}

/// A person or agent avatar matching `.fc-avatar` in `avatar.css`.
///
/// Requires [`Alt`] by type: [`Alt::Text`] exposes [`Role::Image`] with that
/// name (and announces any [`AvatarStatus`] via `aria_description`), while
/// [`Alt::Decorative`] omits the image node from the accessibility tree so a
/// visible name beside the avatar is not read twice.
#[derive(IntoElement)]
pub struct Avatar {
    id: ElementId,
    alt: Alt,
    initials: Option<SharedString>,
    src: Option<ImageSource>,
    size: AvatarSize,
    status: Option<AvatarStatus>,
    square: bool,
    neutral: bool,
    refinement: StyleRefinement,
}

impl Avatar {
    /// Creates an avatar with an explicit accessibility declaration (`Alt`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, alt: Alt) -> Self {
        Self {
            id: id.into(),
            alt,
            initials: None,
            src: None,
            size: AvatarSize::Md,
            status: None,
            square: false,
            neutral: false,
            refinement: StyleRefinement::default(),
        }
    }

    /// Overrides the derived initials (for example a short label or bot mark).
    #[must_use]
    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// Displays an image inside the avatar instead of initials.
    #[must_use]
    pub fn src(mut self, src: impl Into<ImageSource>) -> Self {
        self.src = Some(src.into());
        self
    }

    /// Sets the avatar size.
    #[must_use]
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Displays a presence status dot at the inline-end bottom corner.
    #[must_use]
    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Renders a rounded square avatar (`.fc-avatar--square`), used for agents or
    /// non-person entities.
    #[must_use]
    pub fn square(mut self, square: bool) -> Self {
        self.square = square;
        self
    }

    /// Uses neutral muted surface/text tokens (`.fc-avatar--neutral`) instead of
    /// the subtle accent surface.
    #[must_use]
    pub fn neutral(mut self, neutral: bool) -> Self {
        self.neutral = neutral;
        self
    }
}

impl Styled for Avatar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

fn render_status_dot(
    id: &ElementId,
    status: AvatarStatus,
    size: AvatarSize,
    theme: Theme,
) -> impl IntoElement {
    let zero = zero_length(theme);
    let status_debug = format!("{id}-status");
    let mut dot = inset_end(
        div()
            .debug_selector(move || status_debug.clone())
            .absolute()
            .bottom(zero),
        theme.direction(),
        zero,
    )
    .bg(status.color(theme))
    .border_color(theme.color(Token::ColorBgSurface));
    if let Some(dot_size) = size.status_size(theme) {
        dot = dot.w(dot_size).h(dot_size);
    }
    if let Some(ring) = theme.length(Token::BorderWidthThick) {
        dot = dot.border(ring);
    }
    if let Some(full) = theme.length(Token::RadiusFull) {
        dot = dot.rounded(full);
    }
    dot
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let (bg, fg) = if self.neutral {
            (
                theme.color(Token::ColorBgMuted),
                theme.color(Token::ColorTextMuted),
            )
        } else {
            (
                theme.color(Token::ColorAccentBgSubtle),
                theme.color(Token::ColorAccentText),
            )
        };
        let radius_token = if self.square {
            Token::RadiusLg
        } else {
            Token::RadiusFull
        };

        let mut frame = div()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .h_full()
            .overflow_hidden()
            .bg(bg)
            .text_color(fg)
            .font_weight(theme.font_weight(Token::FontWeightSemibold))
            .line_height(relative_line_height(1.0));
        if let Some(radius) = theme.length(radius_token) {
            frame = frame.rounded(radius);
        }
        if let Some(font_size) = self.size.font_size(theme) {
            frame = frame.text_size(font_size);
        }

        if let Some(src) = self.src {
            frame = frame.child(img(src).w_full().h_full().object_fit(ObjectFit::Cover));
        } else {
            let max_initials = if self.size == AvatarSize::Xs { 1 } else { 2 };
            let text: SharedString = match self.initials {
                Some(explicit) => explicit.to_uppercase().into(),
                None => match &self.alt {
                    Alt::Text(name) => initials(name.as_str(), max_initials).into(),
                    Alt::Decorative => SharedString::new_static(""),
                },
            };
            frame = frame.child(text);
        }

        let mut wrapper = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(frame);
        if let Some(side) = self.size.length(theme) {
            wrapper = wrapper.w(side).h(side);
        }
        if let Some(status) = self.status {
            wrapper = wrapper.child(render_status_dot(&self.id, status, self.size, theme));
        }

        wrapper.style().refine(&self.refinement);
        let id_for_debug = self.id.clone();
        match self.alt {
            Alt::Text(name) => {
                let mut node = wrapper
                    .id(self.id)
                    .debug_selector(move || id_for_debug.to_string())
                    .role(Role::Image)
                    .aria_label(name.to_string());
                if let Some(status) = self.status {
                    node = node.aria_description(status.label());
                }
                node.into_any_element()
            }
            Alt::Decorative => wrapper
                .id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .into_any_element(),
        }
    }
}

/// Overlapping stack of avatars matching `.fc-avatar-group` in `avatar.css`.
///
/// Mirrors overlap direction automatically in [`crate::Direction::Rtl`], wraps
/// each avatar in a surface-coloured separation ring, and optionally appends a
/// decorative `+{overflow}` counter avatar.
#[derive(IntoElement)]
pub struct AvatarGroup {
    id: ElementId,
    label: Option<AccessibleName>,
    overflow: u32,
    size: AvatarSize,
    square: bool,
    refinement: StyleRefinement,
    children: Vec<AnyElement>,
}

impl AvatarGroup {
    /// Creates an avatar group at [`AvatarSize::Md`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            overflow: 0,
            size: AvatarSize::Md,
            square: false,
            refinement: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Names the group (for example `"Reviewers"`), exposing [`Role::Group`]
    /// to assistive technology.
    #[must_use]
    pub fn label(mut self, label: AccessibleName) -> Self {
        self.label = Some(label);
        self
    }

    /// Appends a decorative neutral `+{overflow}` avatar when `overflow > 0`.
    #[must_use]
    pub fn overflow(mut self, overflow: u32) -> Self {
        self.overflow = overflow;
        self
    }

    /// Sets the avatar size used for overlap spacing and the overflow badge.
    #[must_use]
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Matches the separation ring radius to square avatars.
    #[must_use]
    pub fn square(mut self, square: bool) -> Self {
        self.square = square;
        self
    }
}

impl ParentElement for AvatarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for AvatarGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let surface = theme.color(Token::ColorBgSurface);
        let ring = theme.length(Token::BorderWidthThick);
        let radius = theme.length(if self.square {
            Token::RadiusLg
        } else {
            Token::RadiusFull
        });
        let overlap = self.size.overlap_offset(theme);

        let mut items = self.children;
        if self.overflow > 0 {
            let overflow_id: ElementId = (self.id.clone(), "overflow").into();
            items.push(
                Avatar::new(overflow_id, Alt::Decorative)
                    .initials(format!("+{}", self.overflow))
                    .size(self.size)
                    .square(self.square)
                    .neutral(true)
                    .into_any_element(),
            );
        }

        let mut el = row_direction(div().flex().items_center(), direction);
        let neg_ring = ring.and_then(|_| scaled_length(theme, Token::BorderWidthThick, -1.0));
        for (index, child) in items.into_iter().enumerate() {
            let mut slot = div().relative().flex_shrink_0();
            if let (Some(ring_w), Some(outset)) = (ring, neg_ring) {
                let mut ring_el = div()
                    .absolute()
                    .top(outset)
                    .right(outset)
                    .bottom(outset)
                    .left(outset)
                    .border(ring_w)
                    .border_color(surface);
                if let Some(r) = radius {
                    ring_el = ring_el.rounded(r);
                }
                slot = slot.child(ring_el);
            }
            if index > 0
                && let Some(offset) = overlap
            {
                slot = margin_start(slot, direction, offset);
            }
            el = el.child(slot.child(child));
        }

        el.style().refine(&self.refinement);
        let id_for_debug = self.id.clone();
        if let Some(label) = self.label {
            el.id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .role(Role::Group)
                .aria_label(label.to_string())
                .into_any_element()
        } else {
            el.id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .into_any_element()
        }
    }
}
