//! Key-value metric cards with trend deltas and lifecycle styling from `metric.css`.

use crate::{
    AccessibleName, ActiveTheme, IconName, Lifecycle, Theme, Token,
    components::icon::{Icon, IconSize},
    core::{
        styling::{inset_start, line_height, pad_start, row_direction, text_start, zero_length},
        surface::{SurfaceContext, SurfaceScope},
    },
};
use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, Refineable, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*,
};

/// Direction and semantic tone of a [`Metric`] delta indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum MetricTrend {
    /// Positive / favourable movement (`--fc-color-success-text`, upward arrow).
    Up,
    /// Negative / unfavourable movement (`--fc-color-danger-text`, downward arrow).
    Down,
    /// Unchanged or neutral movement (`--fc-color-text-muted`, horizontal dash).
    #[default]
    Neutral,
}

impl MetricTrend {
    /// Every metric trend variant.
    pub const ALL: &'static [Self] = &[Self::Up, Self::Down, Self::Neutral];

    /// Resolves the semantic foreground colour in `theme`.
    #[must_use]
    pub fn color(self, theme: Theme) -> Hsla {
        let token = match self {
            Self::Up => Token::ColorSuccessText,
            Self::Down => Token::ColorDangerText,
            Self::Neutral => Token::ColorTextMuted,
        };
        theme.color(token)
    }

    /// Decorative icon paired with this trend direction.
    #[must_use]
    pub const fn icon(self) -> IconName {
        match self {
            Self::Up => IconName::ArrowUp,
            Self::Down => IconName::ArrowDown,
            Self::Neutral => IconName::Minus,
        }
    }
}

/// A labelled metric card with primary value, optional trend delta, metadata,
/// lifecycle state treatment, and actions, matching `metric.css`.
///
/// Exposes [`Role::Article`] by default (for one metric in a group) or
/// [`Role::Region`] when `.region(true)` is set for a standalone named section.
#[derive(IntoElement)]
pub struct Metric {
    id: ElementId,
    label: SharedString,
    value: SharedString,
    accessible_label: Option<AccessibleName>,
    delta: Option<(SharedString, MetricTrend)>,
    meta: Option<SharedString>,
    state: Option<Lifecycle>,
    region: bool,
    actions: Vec<AnyElement>,
    refinement: StyleRefinement,
}

impl Metric {
    /// Creates a metric card displaying `label` and `value`.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
            accessible_label: None,
            delta: None,
            meta: None,
            state: None,
            region: false,
            actions: Vec::new(),
            refinement: StyleRefinement::default(),
        }
    }

    /// Overrides the accessible name exposed on the metric container (defaults to `label`).
    #[must_use]
    pub fn accessible_label(mut self, label: AccessibleName) -> Self {
        self.accessible_label = Some(label);
        self
    }

    /// Sets an inline delta badge/value with its semantic [`MetricTrend`].
    #[must_use]
    pub fn delta(mut self, text: impl Into<SharedString>, trend: MetricTrend) -> Self {
        self.delta = Some((text.into(), trend));
        self
    }

    /// Sets supporting metadata text below the metric value (`.fc-metric__meta`).
    #[must_use]
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Applies upstream `[data-fc-state="..."]` border styling for a [`Lifecycle`] state.
    #[must_use]
    pub fn state(mut self, state: Lifecycle) -> Self {
        self.state = Some(state);
        self
    }

    /// Exposes [`Role::Region`] instead of [`Role::Article`] for standalone metric cards.
    #[must_use]
    pub fn region(mut self, region: bool) -> Self {
        self.region = region;
        self
    }

    /// Appends an action control to `.fc-metric__actions`.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    fn state_stripe_color(state: Option<Lifecycle>, theme: Theme) -> Option<Hsla> {
        match state {
            Some(Lifecycle::Error | Lifecycle::Denied) => {
                Some(theme.color(Token::ColorDangerBorder))
            }
            Some(
                Lifecycle::Pending | Lifecycle::Queued | Lifecycle::Running | Lifecycle::Streaming,
            ) => Some(theme.color(Token::ColorAccentBorder)),
            _ => None,
        }
    }
}

impl Styled for Metric {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refinement
    }
}

fn build_metric_shell(
    id: &ElementId,
    state: Option<Lifecycle>,
    stripe_color: Option<Hsla>,
    theme: Theme,
) -> gpui::Div {
    let direction = theme.direction();
    let zero = zero_length(theme);
    let mut shell = div()
        .relative()
        .overflow_hidden()
        .w_full()
        .min_w(zero)
        .bg(theme.color(Token::ColorBgSurface))
        .text_color(theme.color(Token::ColorTextDefault))
        .border_color(theme.color(Token::ColorBorderSubtle));

    // gpui supports solid and dashed borders; approximate upstream's double border
    // for `Lifecycle::Complete` using `--fc-border-width-thick`.
    let border_token = if state == Some(Lifecycle::Complete) {
        Token::BorderWidthThick
    } else {
        Token::BorderWidthThin
    };
    if let Some(border_w) = theme.length(border_token) {
        shell = shell.border(border_w);
    }
    if state == Some(Lifecycle::Aborted) {
        shell = shell.border_dashed();
    }
    if let Some(radius) = theme.length(Token::RadiusLg) {
        shell = shell.rounded(radius);
    }
    if let Some(color) = stripe_color {
        let edge_id: ElementId = (id.clone(), "edge").into();
        let edge_debug = edge_id.clone();
        let mut stripe = inset_start(
            div().absolute().top(zero).bottom(zero).bg(color),
            direction,
            zero,
        );
        if let Some(stripe_w) = theme.length(Token::Space1) {
            stripe = stripe.w(stripe_w);
        }
        shell = shell.child(
            stripe
                .id(edge_id)
                .debug_selector(move || edge_debug.to_string()),
        );
    }
    shell
}

fn build_value_row(
    id: &ElementId,
    value: SharedString,
    delta: Option<(SharedString, MetricTrend)>,
    theme: Theme,
) -> gpui::Div {
    let direction = theme.direction();
    let mut value_row = row_direction(
        div()
            .flex()
            .flex_wrap()
            .items_baseline()
            .min_w(zero_length(theme)),
        direction,
    );
    if let Some(gap) = theme.length(Token::Space2) {
        value_row = value_row.gap(gap);
    }

    let value_id: ElementId = (id.clone(), "value").into();
    let value_debug = value_id.clone();
    let value_a11y = value.clone();
    let mut value_el =
        text_start(div(), direction).font_weight(theme.font_weight(Token::FontWeightBold));
    if let Some(size) = theme.length(Token::FontSize2xl) {
        value_el = value_el.text_size(size);
    }
    if let Some(lh) = line_height(theme, Token::LineHeightTight) {
        value_el = value_el.line_height(lh);
    }
    value_row = value_row.child(
        value_el
            .id(value_id)
            .debug_selector(move || value_debug.to_string())
            .role(Role::Label)
            .aria_label(value_a11y)
            .child(value),
    );

    if let Some((delta_text, trend)) = delta {
        let delta_color = trend.color(theme);
        let delta_id: ElementId = (id.clone(), "delta").into();
        let delta_debug = delta_id.clone();
        let delta_a11y = delta_text.clone();
        let mut delta_el = row_direction(div().flex().items_center(), direction)
            .text_color(delta_color)
            .font_weight(theme.font_weight(Token::FontWeightMedium));
        if let Some(gap) = theme.length(Token::Space1) {
            delta_el = delta_el.gap(gap);
        }
        if let Some(size) = theme.length(Token::FontSizeSm) {
            delta_el = delta_el.text_size(size);
        }
        if let Some(lh) = line_height(theme, Token::LineHeightSnug) {
            delta_el = delta_el.line_height(lh);
        }
        value_row = value_row.child(
            delta_el
                .child(
                    Icon::new((id.clone(), "delta-icon"), trend.icon())
                        .size(IconSize::Sm)
                        .color(delta_color),
                )
                .child(delta_text)
                .id(delta_id)
                .debug_selector(move || delta_debug.to_string())
                .role(Role::Label)
                .aria_label(delta_a11y),
        );
    }

    value_row
}

impl RenderOnce for Metric {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.fc_theme();
        let direction = theme.direction();
        let stripe_color = Self::state_stripe_color(self.state, theme);
        let mut shell = build_metric_shell(&self.id, self.state, stripe_color, theme);

        let mut body = div().flex().flex_col().w_full().min_w(zero_length(theme));
        if let Some(gap) = theme.length(Token::Space3) {
            body = body.gap(gap);
        }
        if let Some(pad) = theme.length(Token::Space4) {
            body = body.p(pad);
        }
        if stripe_color.is_some()
            && let Some(stripe_pad) = theme.length(Token::Space5)
        {
            body = pad_start(body, direction, stripe_pad);
        }

        let container_name: SharedString = self
            .accessible_label
            .map_or_else(|| self.label.clone(), |name| name.to_string().into());

        let title_id: ElementId = (self.id.clone(), "title").into();
        let title_debug = title_id.clone();
        let title_a11y = self.label.clone();
        let mut title_el =
            text_start(div(), direction).font_weight(theme.font_weight(Token::FontWeightSemibold));
        if let Some(size) = theme.length(Token::FontSizeMd) {
            title_el = title_el.text_size(size);
        }
        if let Some(lh) = line_height(theme, Token::LineHeightSnug) {
            title_el = title_el.line_height(lh);
        }
        body = body
            .child(
                title_el
                    .id(title_id)
                    .debug_selector(move || title_debug.to_string())
                    .role(Role::Label)
                    .aria_label(title_a11y)
                    .child(self.label),
            )
            .child(build_value_row(&self.id, self.value, self.delta, theme));

        if let Some(meta) = self.meta {
            let meta_id: ElementId = (self.id.clone(), "meta").into();
            let meta_debug = meta_id.clone();
            let meta_a11y = meta.clone();
            let mut meta_el =
                text_start(div(), direction).text_color(theme.color(Token::ColorTextMuted));
            if let Some(size) = theme.length(Token::FontSizeSm) {
                meta_el = meta_el.text_size(size);
            }
            if let Some(lh) = line_height(theme, Token::LineHeightNormal) {
                meta_el = meta_el.line_height(lh);
            }
            body = body.child(
                meta_el
                    .id(meta_id)
                    .debug_selector(move || meta_debug.to_string())
                    .role(Role::Label)
                    .aria_label(meta_a11y)
                    .child(meta),
            );
        }

        if !self.actions.is_empty() {
            let mut actions_row = row_direction(div().flex().flex_wrap().items_center(), direction);
            if let Some(gap) = theme.length(Token::Space2) {
                actions_row = actions_row.gap(gap);
            }
            body = body.child(actions_row.children(self.actions));
        }

        shell = shell.child(body);
        shell.style().refine(&self.refinement);

        let id_for_debug = self.id.clone();
        let role = if self.region {
            Role::Region
        } else {
            Role::Article
        };
        SurfaceScope::new(
            SurfaceContext::default_for(theme),
            shell
                .id(self.id)
                .debug_selector(move || id_for_debug.to_string())
                .role(role)
                .aria_label(container_name),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scheme;

    #[test]
    fn metric_trend_and_lifecycle_stripe_colors_resolve_from_theme() {
        let theme = Theme::new(Scheme::Light);
        assert_eq!(
            MetricTrend::Up.color(theme),
            theme.color(Token::ColorSuccessText)
        );
        assert_eq!(
            MetricTrend::Down.color(theme),
            theme.color(Token::ColorDangerText)
        );
        assert_eq!(
            MetricTrend::Neutral.color(theme),
            theme.color(Token::ColorTextMuted)
        );
        assert_eq!(
            Metric::state_stripe_color(Some(Lifecycle::Error), theme),
            Some(theme.color(Token::ColorDangerBorder))
        );
        assert_eq!(
            Metric::state_stripe_color(Some(Lifecycle::Running), theme),
            Some(theme.color(Token::ColorAccentBorder))
        );
        assert_eq!(
            Metric::state_stripe_color(Some(Lifecycle::Complete), theme),
            None
        );
    }
}
