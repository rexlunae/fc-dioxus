//! Canvas drawing and animation primitives for [`crate::components::loading`]
//! (`Skeleton` shimmer, indeterminate `Progress` sweep / reduced-motion hatch,
//! and circular `ProgressRing`).

use crate::Direction;
use gpui::{
    AbsoluteLength, App, Bounds, ElementId, Hsla, IntoElement, LineCap, LineJoin, Path,
    PathBuilder, PathStyle, Pixels, Point, RenderOnce, StrokeOptions, Window, canvas, point,
    prelude::*, px,
};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

fn phase_for_elapsed(elapsed: Duration, duration: Duration) -> f32 {
    let cycle_nanos = duration.as_nanos();
    if cycle_nanos == 0 {
        return 0.0;
    }
    let rem_nanos = elapsed.as_nanos() % cycle_nanos;
    #[allow(
        clippy::cast_precision_loss,
        reason = "rem_nanos < cycle_nanos; ratio in 0.0..1.0 needs only f64->f32 precision"
    )]
    let ratio = (rem_nanos as f64) / (cycle_nanos as f64);
    #[allow(
        clippy::cast_possible_truncation,
        reason = "ratio is bounded in [0.0, 1.0)"
    )]
    let phase = ratio as f32;
    if phase.is_finite() {
        phase.rem_euclid(1.0)
    } else {
        0.0
    }
}

fn px_pt(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn with_alpha(color: Hsla, factor: f32) -> Hsla {
    Hsla {
        a: (color.a * factor).clamp(0.0, 1.0),
        ..color
    }
}

fn build_rect_path(x: f32, y: f32, width: f32, height: f32) -> Option<Path> {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return None;
    }
    let mut builder = PathBuilder::fill();
    builder.move_to(px_pt(x, y));
    builder.line_to(px_pt(x + width, y));
    builder.line_to(px_pt(x + width, y + height));
    builder.line_to(px_pt(x, y + height));
    builder.close();
    builder.build().ok()
}

/// Computes the `(start_x, band_width)` of a sweeping highlight band across `bounds`
/// for `phase` in `[0.0, 1.0)`, sweeping inline-start to inline-end (`direction`).
fn sweep_band(
    origin_x: f32,
    width: f32,
    band_fraction: f32,
    phase: f32,
    direction: Direction,
) -> (f32, f32) {
    let directed_phase = if direction == Direction::Rtl {
        1.0 - phase
    } else {
        phase
    };
    let band_w = width * band_fraction;
    let travel = width + band_w;
    let start_x = origin_x - band_w + travel * directed_phase;
    (start_x, band_w)
}

#[derive(IntoElement)]
struct ShimmerCanvas {
    anim_id: ElementId,
    highlight: Hsla,
    duration: Duration,
    direction: Direction,
}

impl RenderOnce for ShimmerCanvas {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let start = window.use_keyed_state(self.anim_id, cx, |_window, cx| {
            cx.background_executor().now()
        });
        let elapsed = cx
            .background_executor()
            .now()
            .saturating_duration_since(*start.read(cx));
        let phase = phase_for_elapsed(elapsed, self.duration);
        window.request_animation_frame();

        let highlight = self.highlight;
        let direction = self.direction;

        canvas(
            |_, _, _| (),
            move |bounds, (), window, _cx| {
                paint_soft_band(window, bounds, highlight, 0.5, phase, direction);
            },
        )
        .size_full()
    }
}

/// Animated shimmer sweep overlay for [`crate::components::loading::Skeleton`]
/// when reduced motion is off.
pub(crate) fn skeleton_shimmer_canvas(
    anim_id: ElementId,
    highlight: Hsla,
    duration: Duration,
    direction: Direction,
) -> impl IntoElement {
    ShimmerCanvas {
        anim_id,
        highlight,
        duration,
        direction,
    }
}

#[derive(IntoElement)]
struct IndeterminateBarCanvas {
    anim_id: ElementId,
    fill: Hsla,
    duration: Duration,
    direction: Direction,
    reduced_motion: bool,
}

impl RenderOnce for IndeterminateBarCanvas {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phase = if self.reduced_motion {
            0.0
        } else {
            let start = window.use_keyed_state(self.anim_id, cx, |_window, cx| {
                cx.background_executor().now()
            });
            let elapsed = cx
                .background_executor()
                .now()
                .saturating_duration_since(*start.read(cx));
            window.request_animation_frame();
            phase_for_elapsed(elapsed, self.duration)
        };

        let fill = self.fill;
        let direction = self.direction;
        let reduced_motion = self.reduced_motion;

        canvas(
            |_, _, _| (),
            move |bounds, (), window, _cx| {
                if reduced_motion {
                    paint_diagonal_hatch(window, bounds, fill);
                } else {
                    paint_soft_band(window, bounds, fill, 0.4, phase, direction);
                }
            },
        )
        .size_full()
    }
}

/// Indeterminate linear progress overlay: moving accent band normally, or a
/// static full-width diagonal hatch under reduced motion (never frozen at a fake
/// percentage, matching `loading.css`).
pub(crate) fn indeterminate_progress_canvas(
    anim_id: ElementId,
    fill: Hsla,
    duration: Duration,
    direction: Direction,
    reduced_motion: bool,
) -> impl IntoElement {
    IndeterminateBarCanvas {
        anim_id,
        fill,
        duration,
        direction,
        reduced_motion,
    }
}

fn paint_soft_band(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    color: Hsla,
    band_fraction: f32,
    phase: f32,
    direction: Direction,
) {
    // Three-step soft gradient band (soft edges + solid core) clipped to bounds.
    const SLICES: [(f32, f32, f32); 3] = [(0.0, 0.25, 0.35), (0.25, 0.50, 1.0), (0.75, 0.25, 0.35)];

    let width = bounds.size.width.as_f32();
    let height = bounds.size.height.as_f32();
    if !width.is_finite()
        || !height.is_finite()
        || width <= 0.0
        || height <= 0.0
        || color.is_transparent()
    {
        return;
    }
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let (band_x, band_w) = sweep_band(ox, width, band_fraction, phase, direction);

    for (offset_frac, width_frac, alpha_scale) in SLICES {
        let sx = (band_x + band_w * offset_frac).max(ox);
        let ex = (band_x + band_w * (offset_frac + width_frac)).min(ox + width);
        if ex > sx
            && let Some(rect) = build_rect_path(sx, oy, ex - sx, height)
        {
            window.paint_path(rect, with_alpha(color, alpha_scale));
        }
    }
}

/// Static 45° diagonal hatch for reduced-motion indeterminate progress
/// (`repeating-linear-gradient(45deg, accent 0 0.375rem, transparent 0.375rem 0.75rem)`).
fn paint_diagonal_hatch(window: &mut Window, bounds: Bounds<Pixels>, color: Hsla) {
    let width = bounds.size.width.as_f32();
    let height = bounds.size.height.as_f32();
    if !width.is_finite()
        || !height.is_finite()
        || width <= 0.0
        || height <= 0.0
        || color.is_transparent()
    {
        return;
    }
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let stripe = (window.rem_size().as_f32() * 0.375).max(3.0);
    let pitch = stripe * 2.0;
    let total_span = width + height;
    let mut offset = -height;
    while offset < total_span {
        let mut builder = PathBuilder::fill();
        builder.move_to(px_pt(ox + offset, oy + height));
        builder.line_to(px_pt(ox + offset + stripe, oy + height));
        builder.line_to(px_pt(ox + offset + stripe + height, oy));
        builder.line_to(px_pt(ox + offset + height, oy));
        builder.close();
        if let Ok(path) = builder.build() {
            window.paint_path(path, color);
        }
        offset += pitch;
    }
}

fn build_ring_arc(
    cx: f32,
    cy: f32,
    radius: f32,
    start_angle: f32,
    sweep: f32,
    stroke_width: f32,
    segments: usize,
) -> Option<Path> {
    if !radius.is_finite()
        || radius <= 0.0
        || !stroke_width.is_finite()
        || stroke_width <= 0.0
        || sweep <= 0.0
    {
        return None;
    }
    let steps = segments.max(4);
    let mut builder = PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: stroke_width,
        line_cap: LineCap::Butt,
        line_join: LineJoin::Round,
        miter_limit: 4.0,
    }));
    #[allow(
        clippy::cast_precision_loss,
        reason = "segment count is at most 48, exact in f32"
    )]
    let denom = steps as f32;
    for step in 0..=steps {
        #[allow(
            clippy::cast_precision_loss,
            reason = "step index is at most 48, exact in f32"
        )]
        let t = step as f32 / denom;
        let angle = start_angle + sweep * t;
        let pt = px_pt(cx + radius * angle.cos(), cy + radius * angle.sin());
        if step == 0 {
            builder.move_to(pt);
        } else {
            builder.line_to(pt);
        }
    }
    builder.build().ok()
}

/// Clockwise circular progress ring painted over `gpui::canvas`, matching
/// `.fc-progress-ring::before` in `loading.css`.
pub(crate) fn progress_ring_canvas(
    size: AbsoluteLength,
    stroke: AbsoluteLength,
    fraction: f32,
    track_color: Hsla,
    fill_color: Hsla,
) -> impl IntoElement {
    let clamped = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _cx| {
            let width = bounds.size.width.as_f32();
            let height = bounds.size.height.as_f32();
            let extent = width.min(height);
            if !extent.is_finite() || extent <= 0.0 {
                return;
            }
            let stroke_px = stroke
                .to_pixels(window.rem_size())
                .as_f32()
                .clamp(1.0, extent * 0.45);
            let cx = bounds.origin.x.as_f32() + width * 0.5;
            let cy = bounds.origin.y.as_f32() + height * 0.5;
            let radius = (extent - stroke_px) * 0.5;
            if !track_color.is_transparent()
                && let Some(track) = build_ring_arc(cx, cy, radius, 0.0, TAU, stroke_px, 40)
            {
                window.paint_path(track, track_color);
            }
            if clamped > 0.0
                && !fill_color.is_transparent()
                && let Some(arc) =
                    build_ring_arc(cx, cy, radius, -FRAC_PI_2, TAU * clamped, stroke_px, 40)
            {
                window.paint_path(arc, fill_color);
            }
        },
    )
    .w(size)
    .h(size)
    .flex_shrink_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_band_reverses_under_rtl_and_ring_arc_handles_bounds() {
        let (ltr_start, band_w) = sweep_band(0.0, 100.0, 0.4, 0.25, Direction::Ltr);
        let (rtl_start, rtl_w) = sweep_band(0.0, 100.0, 0.4, 0.25, Direction::Rtl);
        assert!((band_w - 40.0).abs() < f32::EPSILON);
        assert!((rtl_w - 40.0).abs() < f32::EPSILON);
        assert!(ltr_start < rtl_start);

        assert!(build_ring_arc(20.0, 20.0, 16.0, -FRAC_PI_2, TAU * 0.5, 4.0, 32).is_some());
        assert!(build_ring_arc(20.0, 20.0, 16.0, -FRAC_PI_2, 0.0, 4.0, 32).is_none());
        assert!(build_ring_arc(20.0, 20.0, 0.0, -FRAC_PI_2, TAU * 0.5, 4.0, 32).is_none());
    }
}
