//! Skeleton placeholders, busy regions, linear progress, and circular progress
//! rings from `loading.css`.

use crate::{
    AccessibleName, ActiveTheme, Direction, Token,
    core::{
        a11y::{NodeExtras, with_node_extras},
        loading::{indeterminate_progress_canvas, progress_ring_canvas, skeleton_shimmer_canvas},
        styling::{
            PROGRESS_RING_LG_SIZE_REMS, PROGRESS_RING_LG_STROKE_REMS, PROGRESS_RING_MD_SIZE_REMS,
            PROGRESS_RING_MD_STROKE_REMS, PROGRESS_RING_SM_SIZE_REMS, PROGRESS_RING_SM_STROKE_REMS,
            PROGRESS_SWEEP_DURATION_SCALE, SKELETON_BLOCK_REMS, SKELETON_CIRCLE_REMS,
            SKELETON_SHIMMER_DURATION_SCALE, SKELETON_SHIMMER_HIGHLIGHT_MIX,
            SKELETON_TEXT_HEIGHT_RATIO, SKELETON_TEXT_LAST_WIDTH_FRACTION,
            SKELETON_TEXT_MARGIN_RATIO, body_line_box, layout_rems, mix, relative_fraction,
            row_direction, scaled_duration, transparent_color, zero_length,
        },
        surface::active_surface,
    },
};
use gpui::{
    AbsoluteLength, AnyElement, App, ElementId, IntoElement, ParentElement, Refineable, RenderOnce,
    Role, StyleRefinement, Styled, Window, div, prelude::*,
};

/// Shape of the content a [`Skeleton`] stands in for, matching `.fc-skeleton--*`
/// in `loading.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum SkeletonShape {
    /// One full-width line box (`1lh`).
    #[default]
    Default,
    /// A line of text (`0.75lh` with `0.125lh` vertical margin).
    Text,
    /// A circular placeholder such as an avatar (`2.5rem` default, full radius).
    Circle,
    /// A rectangular block such as media or a chart (`8rem` tall default).
    Block,
}

impl SkeletonShape {
    /// Every skeleton shape variant.
    pub const ALL: &'static [Self] = &[Self::Default, Self::Text, Self::Circle, Self::Block];
}

/// A named busy region holding [`Skeleton`] placeholders until content arrives.
///
/// Exposes [`Role::Group`] with its required [`AccessibleName`] and marks the
/// AccessKit node `busy` via `core::a11y`.
#[derive(IntoElement)]
pub struct Loading {
    id: ElementId,
    label: AccessibleName,
    children: Vec<AnyElement>,
    refinement: StyleRefinement,
}

impl Loading {
    /// Creates a named busy loading container.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: AccessibleName) -> Self {
        Self {
            id: id.into(),
            label,
            children: Vec::new(),
            refinement: StyleRefinement::default(),
        }
    }

    pub(crate) const fn node_extras() -> NodeExtras {
        NodeExtras {
            disabled: false,
            invalid: false,
            read_only: false,
            busy: true,
            live: None,
            modal: false,
        }
    }
}

impl ParentElement for Loading {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Loading {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Loading {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let extras = Self::node_extras();
        let mut el = div().flex().flex_col().w_full().min_w(zero_length(theme));
        if let Some(gap) = theme.length(Token::Space2) {
            el = el.gap(gap);
        }
        el.style().refine(&self.refinement);
        el = el.children(self.children);

        let id_for_debug = self.id.clone();
        with_node_extras(
            el.id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .role(Role::Group)
                .aria_label(self.label.to_string()),
            extras,
        )
    }
}

/// A decorative placeholder in the shape of incoming content, matching `.fc-skeleton`
/// in `loading.css`.
///
/// Omitted from the accessibility tree; wrap skeletons in [`Loading`] so assistive
/// technology announces what is loading. Honours `cx.reduce_motion()` by stopping the
/// shimmer animation and rendering a static muted fill.
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    shape: SkeletonShape,
    size: Option<AbsoluteLength>,
    last_line: bool,
    refinement: StyleRefinement,
}

impl Skeleton {
    /// Creates a [`SkeletonShape::Default`] placeholder.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            shape: SkeletonShape::Default,
            size: None,
            last_line: false,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the placeholder shape.
    #[must_use]
    pub fn shape(mut self, shape: SkeletonShape) -> Self {
        self.shape = shape;
        self
    }

    /// Overrides `--fc-skeleton-size` (diameter for [`SkeletonShape::Circle`],
    /// height for [`SkeletonShape::Block`]).
    #[must_use]
    pub fn size(mut self, size: AbsoluteLength) -> Self {
        self.size = Some(size);
        self
    }

    /// Shortens a [`SkeletonShape::Text`] line to `70%` inline width
    /// (`.fc-skeleton--text:last-child`).
    #[must_use]
    pub fn last_line(mut self, last_line: bool) -> Self {
        self.last_line = last_line;
        self
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let reduced_motion = cx.reduce_motion();

        let mut el = div()
            .relative()
            .overflow_hidden()
            .bg(theme.color(Token::ColorBgMuted));

        match self.shape {
            SkeletonShape::Default => {
                el = el.w_full();
                if let Some(h) = body_line_box(theme, 1.0) {
                    el = el.h(h);
                }
                if let Some(radius) = theme.length(Token::RadiusMd) {
                    el = el.rounded(radius);
                }
            }
            SkeletonShape::Text => {
                if self.last_line {
                    el = el.w(relative_fraction(SKELETON_TEXT_LAST_WIDTH_FRACTION));
                    if direction == Direction::Rtl {
                        el = el.self_end();
                    }
                } else {
                    el = el.w_full();
                }
                if let Some(h) = body_line_box(theme, SKELETON_TEXT_HEIGHT_RATIO) {
                    el = el.h(h);
                }
                if let Some(my) = body_line_box(theme, SKELETON_TEXT_MARGIN_RATIO) {
                    el = el.my(my);
                }
                if let Some(radius) = theme.length(Token::RadiusMd) {
                    el = el.rounded(radius);
                }
            }
            SkeletonShape::Circle => {
                if let Some(side) = self
                    .size
                    .or_else(|| layout_rems(theme, SKELETON_CIRCLE_REMS))
                {
                    el = el.w(side).h(side).flex_shrink_0();
                }
                if let Some(radius) = theme.length(Token::RadiusFull) {
                    el = el.rounded(radius);
                }
            }
            SkeletonShape::Block => {
                el = el.w_full();
                if let Some(h) = self
                    .size
                    .or_else(|| layout_rems(theme, SKELETON_BLOCK_REMS))
                {
                    el = el.h(h);
                }
                if let Some(radius) = theme.length(Token::RadiusLg) {
                    el = el.rounded(radius);
                }
            }
        }

        if !reduced_motion {
            let highlight = mix(
                transparent_color(),
                theme.color(Token::ColorBgSurface),
                SKELETON_SHIMMER_HIGHLIGHT_MIX,
            );
            let duration = scaled_duration(
                theme,
                Token::DurationNormal,
                SKELETON_SHIMMER_DURATION_SCALE,
            );
            el = el.child(skeleton_shimmer_canvas(
                (self.id.clone(), "shimmer").into(),
                highlight,
                duration,
                direction,
            ));
        }

        el.style().refine(&self.refinement);
        let id_for_debug = self.id.clone();
        // Omitting `.role(...)` keeps decorative skeletons out of the accessibility tree.
        el.id(self.id)
            .debug_selector(move || id_for_debug.to_string())
    }
}

/// Linear progress bar matching `.fc-progress` in `loading.css`.
///
/// Requires an [`AccessibleName`] by type and exposes [`Role::ProgressIndicator`].
/// When [`Progress::value`] is `Some(v)` with a finite value, exposes
/// `aria_min_numeric_value`, `aria_max_numeric_value`, and `aria_numeric_value`
/// clamped into `min..=max` (defaulting to `0.0..=100.0`). When `None` (or
/// non-finite), omits numeric values to report indeterminate progress and paints
/// a sweeping accent band (or a static diagonal hatch under `cx.reduce_motion()`).
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    label: AccessibleName,
    value: Option<f32>,
    min: f32,
    max: f32,
    small: bool,
    refinement: StyleRefinement,
}

impl Progress {
    /// Creates an indeterminate linear progress bar with a required [`AccessibleName`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: AccessibleName) -> Self {
        Self {
            id: id.into(),
            label,
            value: None,
            min: 0.0,
            max: 100.0,
            small: false,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the completed value (clamped into `min..=max`, defaulting to `0.0..=100.0`),
    /// or `None` for indeterminate progress. Non-finite values are treated as indeterminate.
    #[must_use]
    pub fn value(mut self, value: Option<f32>) -> Self {
        self.value = value;
        self
    }

    /// Sets the minimum bound of the progress range (defaults to `0.0`).
    #[must_use]
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// Sets the maximum bound of the progress range (defaults to `100.0`).
    #[must_use]
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// Renders a slim progress bar (`--fc-space-1`, `.fc-progress--sm`).
    #[must_use]
    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    /// Normalises `(min, max, clamped_value, fraction)` when determinate, or
    /// `None` when indeterminate / non-finite.
    fn determinate_state(&self) -> Option<(f32, f32, f32, f32)> {
        let raw = self.value.filter(|v| v.is_finite())?;
        let (min, max) = if self.min.is_finite() && self.max.is_finite() && self.max > self.min {
            (self.min, self.max)
        } else {
            (0.0, 100.0)
        };
        let clamped = raw.clamp(min, max);
        let fraction = ((clamped - min) / (max - min)).clamp(0.0, 1.0);
        Some((min, max, clamped, fraction))
    }
}

impl Styled for Progress {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for Progress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let reduced_motion = cx.reduce_motion();
        let determinate = self.determinate_state();

        let height_token = if self.small {
            Token::Space1
        } else {
            Token::Space2
        };
        let accent = theme.color(Token::ColorAccentBg);
        let radius = theme.length(Token::RadiusFull);

        let mut track = row_direction(
            div()
                .relative()
                .flex()
                .w_full()
                .overflow_hidden()
                .bg(theme.color(Token::ColorBgMuted)),
            direction,
        );
        if let Some(h) = theme.length(height_token) {
            track = track.h(h);
        }
        if let Some(r) = radius {
            track = track.rounded(r);
        }

        if let Some((_, _, _, fraction)) = determinate {
            let mut fill = div().h_full().w(relative_fraction(fraction)).bg(accent);
            if let Some(r) = radius {
                fill = fill.rounded(r);
            }
            track = track.child(fill);
        } else {
            let duration =
                scaled_duration(theme, Token::DurationNormal, PROGRESS_SWEEP_DURATION_SCALE);
            track = track.child(indeterminate_progress_canvas(
                (self.id.clone(), "sweep").into(),
                accent,
                duration,
                direction,
                reduced_motion,
            ));
        }

        track.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        let mut a11y_el = track
            .id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::ProgressIndicator)
            .aria_label(self.label.to_string());

        if let Some((min, max, clamped, _)) = determinate {
            a11y_el = a11y_el
                .aria_min_numeric_value(f64::from(min))
                .aria_max_numeric_value(f64::from(max))
                .aria_numeric_value(f64::from(clamped));
        }
        a11y_el
    }
}

/// Circular progress ring sizes matching `.fc-progress-ring--*` in `loading.css`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum RingSize {
    /// Small (`1.5rem`, omits inner percentage text).
    Sm,
    /// Default (`2.5rem`).
    #[default]
    Md,
    /// Large (`4rem`).
    Lg,
}

impl RingSize {
    /// Every progress ring size variant.
    pub const ALL: &'static [Self] = &[Self::Sm, Self::Md, Self::Lg];

    const fn dimensions_rems(self) -> (f32, f32) {
        match self {
            Self::Sm => (PROGRESS_RING_SM_SIZE_REMS, PROGRESS_RING_SM_STROKE_REMS),
            Self::Md => (PROGRESS_RING_MD_SIZE_REMS, PROGRESS_RING_MD_STROKE_REMS),
            Self::Lg => (PROGRESS_RING_LG_SIZE_REMS, PROGRESS_RING_LG_STROKE_REMS),
        }
    }

    const fn font_size_token(self) -> Token {
        match self {
            Self::Sm | Self::Md => Token::FontSizeXs,
            Self::Lg => Token::FontSizeSm,
        }
    }
}

/// Circular determinate progress ring matching `.fc-progress-ring` in `loading.css`.
///
/// Always represents a known `0..=100` percentage; for indeterminate work use
/// [`crate::components::spinner::Spinner`] or [`Progress`] with `.value(None)`.
#[derive(IntoElement)]
pub struct ProgressRing {
    id: ElementId,
    label: AccessibleName,
    percent: f32,
    size: RingSize,
    show_label: bool,
    error: bool,
    refinement: StyleRefinement,
}

impl ProgressRing {
    /// Creates a determinate circular progress ring with percentage clamped to `0.0..=100.0`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: AccessibleName, percent: f32) -> Self {
        let clamped = if percent.is_finite() {
            percent.clamp(0.0, 100.0)
        } else {
            0.0
        };
        Self {
            id: id.into(),
            label,
            percent: clamped,
            size: RingSize::Md,
            show_label: false,
            error: false,
            refinement: StyleRefinement::default(),
        }
    }

    /// Sets the ring diameter and stroke scale.
    #[must_use]
    pub fn size(mut self, size: RingSize) -> Self {
        self.size = size;
        self
    }

    /// Shows the rounded percentage centred inside the ring (ignored for [`RingSize::Sm`]).
    #[must_use]
    pub fn show_label(mut self, show_label: bool) -> Self {
        self.show_label = show_label;
        self
    }

    /// Draws the ring in `--fc-color-danger-border` (`.fc-progress-ring--error`).
    #[must_use]
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }
}

impl Styled for ProgressRing {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let (size_rems, stroke_rems) = self.size.dimensions_rems();
        let side = layout_rems(theme, size_rems).unwrap_or_else(|| zero_length(theme));
        let stroke = layout_rems(theme, stroke_rems).unwrap_or_else(|| zero_length(theme));
        let track_color = theme.color(Token::ColorBgMuted);
        let fill_color = if self.error {
            theme.color(Token::ColorDangerBorder)
        } else {
            theme.color(Token::ColorAccentBorder)
        };

        let fg = active_surface(cx, theme).fg;
        #[cfg(feature = "testing")]
        crate::core::surface::record_resolved_text_color(cx, &self.id, fg);

        let mut el = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w(side)
            .h(side)
            .text_color(fg)
            .child(progress_ring_canvas(
                side,
                stroke,
                self.percent / 100.0,
                track_color,
                fill_color,
            ));

        if let Some(font_size) = theme.length(self.size.font_size_token()) {
            el = el.text_size(font_size);
        }

        if self.show_label && self.size != RingSize::Sm {
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "self.percent is clamped into 0.0..=100.0"
            )]
            let whole = self.percent.round() as u8;
            el = el.child(
                div()
                    .absolute()
                    .inset(zero_length(theme))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(format!("{whole}%")),
            );
        }

        el.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        el.id(self.id)
            .debug_selector(move || id_for_debug.to_string())
            .role(Role::ProgressIndicator)
            .aria_label(self.label.to_string())
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(100.0)
            .aria_numeric_value(f64::from(self.percent))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::a11y::apply_node_extras;

    #[test]
    fn loading_region_sets_accesskit_busy_extra() {
        let Some(name) = AccessibleName::try_from("Loading feed").ok() else {
            return;
        };
        let _loading = Loading::new("loading-busy", name);
        let mut node = accesskit::Node::new(accesskit::Role::Group);
        apply_node_extras(&mut node, &Loading::node_extras());
        assert!(node.is_busy());
    }

    #[test]
    fn progress_determinate_state_clamps_and_handles_invalid_ranges() {
        let Some(name) = AccessibleName::try_from("Job").ok() else {
            return;
        };
        let clamped = Progress::new("p1", name.clone()).value(Some(150.0));
        assert_eq!(clamped.determinate_state(), Some((0.0, 100.0, 100.0, 1.0)));

        let nan_val = Progress::new("p2", name.clone()).value(Some(f32::NAN));
        assert_eq!(nan_val.determinate_state(), None);

        let inverted = Progress::new("p3", name)
            .min(50.0)
            .max(10.0)
            .value(Some(25.0));
        assert_eq!(inverted.determinate_state(), Some((0.0, 100.0, 25.0, 0.25)));
    }
}
