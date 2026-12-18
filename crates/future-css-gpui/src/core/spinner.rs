//! Canvas drawing and animation primitives for [`crate::components::spinner::Spinner`].

use crate::Direction;
use crate::core::styling::mix;
use gpui::{
    AbsoluteLength, App, Bounds, ElementId, Hsla, IntoElement, LineCap, LineJoin, Path,
    PathBuilder, PathStyle, Pixels, Point, RenderOnce, StrokeOptions, Window, canvas, point,
    prelude::*, px,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::time::Duration;

/// Drawing style matching upstream's `.fc-spinner--*` variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SpinnerDrawing {
    Ring,
    Arc,
    Dots,
    Pulse,
    Bars,
    Orbit,
    Sparkle,
}

#[derive(IntoElement)]
struct SpinnerCanvas {
    anim_id: ElementId,
    drawing: SpinnerDrawing,
    width: AbsoluteLength,
    height: AbsoluteLength,
    min_stroke: AbsoluteLength,
    color: Option<Hsla>,
    sparkle_start: Hsla,
    sparkle_end: Hsla,
    duration: Duration,
    direction: Direction,
    reduced_motion: bool,
}

impl RenderOnce for SpinnerCanvas {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Per `spinner.css`, a spinner never freezes under reduced motion because it
        // is the only visual cue that work is in progress: rotating spinners slow to
        // 3x duration and bouncing/scaling/rippling spinners switch to an opacity
        // fade. Drive phase from `BackgroundExecutor::now()` rather than
        // `AnimationExt::with_animation`, which freezes repeating animations at 0.0
        // when `App::reduce_motion()` is set.
        let start = window.use_keyed_state(self.anim_id, cx, |_window, cx| {
            cx.background_executor().now()
        });
        let elapsed = cx
            .background_executor()
            .now()
            .saturating_duration_since(*start.read(cx));
        let phase = phase_for_elapsed(elapsed, self.duration);
        window.request_animation_frame();

        let drawing = self.drawing;
        let min_stroke = self.min_stroke;
        let explicit_color = self.color;
        let sparkle_start = self.sparkle_start;
        let sparkle_end = self.sparkle_end;
        let direction = self.direction;
        let reduced_motion = self.reduced_motion;

        canvas(
            |_, _, _| (),
            move |bounds, (), window, _cx| {
                let color = explicit_color.unwrap_or_else(|| window.text_style().color);
                let min_stroke_px = stroke_to_pixels(min_stroke, window.rem_size());
                paint_spinner(
                    window,
                    bounds,
                    drawing,
                    min_stroke_px,
                    color,
                    sparkle_start,
                    sparkle_end,
                    direction,
                    phase,
                    reduced_motion,
                );
            },
        )
        .w(self.width)
        .h(self.height)
        .flex_shrink_0()
    }
}

/// Builds an animated spinner canvas element whose dimensions, colours, and
/// cycle duration come from theme tokens.
#[allow(
    clippy::too_many_arguments,
    reason = "internal helper passing resolved theme tokens into the spinner canvas"
)]
pub(crate) fn spinner_canvas(
    anim_id: ElementId,
    drawing: SpinnerDrawing,
    width: AbsoluteLength,
    height: AbsoluteLength,
    min_stroke: AbsoluteLength,
    color: Option<Hsla>,
    sparkle_start: Hsla,
    sparkle_end: Hsla,
    duration: Duration,
    direction: Direction,
    reduced_motion: bool,
) -> impl IntoElement {
    SpinnerCanvas {
        anim_id,
        drawing,
        width,
        height,
        min_stroke,
        color,
        sparkle_start,
        sparkle_end,
        duration,
        direction,
        reduced_motion,
    }
}

fn stroke_to_pixels(length: AbsoluteLength, rem_size: Pixels) -> f32 {
    length.to_pixels(rem_size).as_f32()
}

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

/// Reduced-motion opacity fade (`@keyframes fc-spinner-fade` in `spinner.css`:
/// `0.35` at `0%`/`100%`, `1.0` at `50%`).
fn fade_opacity(local_phase: f32) -> f32 {
    0.35 + 0.65 * (local_phase * PI).sin().abs()
}

const DOT_DELAYS: [f32; 3] = [0.0, 0.125, 0.25];
const BAR_OFFSETS: [f32; 4] = [0.0, 0.2, 0.4, 0.6];

/// Computes `(vertical_lift_fraction, alpha)` for dot `index` at `phase`.
fn dot_state(phase: f32, index: usize, reduced_motion: bool) -> (f32, f32) {
    let delay = DOT_DELAYS.get(index).copied().unwrap_or(0.0);
    let local = (phase - delay).rem_euclid(1.0);
    if reduced_motion {
        (0.0, fade_opacity(local))
    } else {
        // Peaks at 0.35 like fc-spinner-bounce in spinner.css.
        let lift = if local < 0.7 {
            ((local / 0.7) * PI).sin()
        } else {
            0.0
        };
        (lift, 0.35 + 0.65 * lift)
    }
}

/// Computes `(height_fraction, alpha)` for bar `index` at `phase`.
///
/// Mirrors `spinner.css:174-184`, where delays `-0.8s, -0.6s, -0.4s` on a `1.0s`
/// cycle lag each bar behind the previous one (`phase - offset (mod 1.0)`),
/// moving the wave forward in the active reading direction.
fn bar_state(phase: f32, index: usize, reduced_motion: bool) -> (f32, f32) {
    let offset = BAR_OFFSETS.get(index).copied().unwrap_or(0.0);
    let local = (phase - offset).rem_euclid(1.0);
    if reduced_motion {
        // `.fc-spinner--bars > *` sets `scale: none; animation-name: fc-spinner-fade;`.
        (1.0, fade_opacity(local))
    } else {
        let wave = (local * PI).sin().abs();
        (0.35 + 0.65 * wave, 1.0)
    }
}

/// Computes `(core_scale, alpha, ripple: Option<(radius_fraction, alpha)>)` for pulse.
fn pulse_state(phase: f32, reduced_motion: bool) -> (f32, f32, Option<(f32, f32)>) {
    if reduced_motion {
        // `.fc-spinner--pulse` fixes `scale: 0.5` and fades opacity without ripple.
        (0.5, fade_opacity(phase), None)
    } else {
        let core_scale = if phase < 0.6 {
            0.45 + 0.1 * (phase / 0.6)
        } else {
            0.55 - 0.1 * ((phase - 0.6) / 0.4)
        };
        let ripple = (phase < 0.6).then(|| {
            let ripple_t = phase / 0.6;
            (0.45 * ripple_t, 0.5 * (1.0 - ripple_t))
        });
        (core_scale, 1.0, ripple)
    }
}

/// Computes `(angle_radians, scale, alpha, color_mix_t)` for sparkle.
fn sparkle_state(phase: f32, reduced_motion: bool) -> (f32, f32, f32, f32) {
    if reduced_motion {
        // `.fc-spinner--sparkle` fixes `scale: 0.85` with no rotation and fades opacity.
        (0.0, 0.85, fade_opacity(phase), 0.5)
    } else {
        let angle = phase * FRAC_PI_2;
        let breath = (phase * PI).sin();
        (angle, 0.7 + 0.3 * breath, 1.0, breath)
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

fn build_arc_path(
    cx: f32,
    cy: f32,
    radius: f32,
    start_angle: f32,
    sweep: f32,
    stroke_width: f32,
    segments: usize,
) -> Option<Path> {
    if !radius.is_finite() || radius <= 0.0 || !stroke_width.is_finite() || stroke_width <= 0.0 {
        return None;
    }
    let steps = segments.max(4);
    let mut builder = PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: stroke_width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        miter_limit: 4.0,
    }));
    #[allow(
        clippy::cast_precision_loss,
        reason = "segment count is at most 36, exact in f32"
    )]
    let denom = steps as f32;
    for step in 0..=steps {
        #[allow(
            clippy::cast_precision_loss,
            reason = "step index is at most 36, exact in f32"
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

fn build_circle_path(cx: f32, cy: f32, radius: f32) -> Option<Path> {
    if !radius.is_finite() || radius <= 0.0 {
        return None;
    }
    let steps: usize = 20;
    let mut builder = PathBuilder::fill();
    #[allow(clippy::cast_precision_loss, reason = "20 steps is exact in f32")]
    let denom = steps as f32;
    for step in 0..steps {
        #[allow(
            clippy::cast_precision_loss,
            reason = "step index is under 20, exact in f32"
        )]
        let angle = TAU * (step as f32 / denom);
        let pt = px_pt(cx + radius * angle.cos(), cy + radius * angle.sin());
        if step == 0 {
            builder.move_to(pt);
        } else {
            builder.line_to(pt);
        }
    }
    builder.close();
    builder.build().ok()
}

fn build_bar_path(x: f32, y: f32, width: f32, height: f32) -> Option<Path> {
    if !width.is_finite() || width <= 0.0 || !height.is_finite() || height <= 0.0 {
        return None;
    }
    let half_w = width * 0.5;
    let cx = x + half_w;
    let top_y = y + half_w.min(height * 0.5);
    let bottom_y = (y + height - half_w.min(height * 0.5)).max(top_y);
    let mut builder = PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        miter_limit: 4.0,
    }));
    builder.move_to(px_pt(cx, top_y));
    builder.line_to(px_pt(cx, bottom_y + 0.01));
    builder.build().ok()
}

fn build_sparkle_path(cx: f32, cy: f32, half: f32, angle: f32, scale: f32) -> Option<Path> {
    // Four-point star polygon from spinner.css:
    // 50% 0%, 61% 39%, 100% 50%, 61% 61%, 50% 100%, 39% 61%, 0% 50%, 39% 39%
    const VERTICES: [(f32, f32); 8] = [
        (0.0, -1.0),
        (0.22, -0.22),
        (1.0, 0.0),
        (0.22, 0.22),
        (0.0, 1.0),
        (-0.22, 0.22),
        (-1.0, 0.0),
        (-0.22, -0.22),
    ];
    if !half.is_finite() || half <= 0.0 || !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let (sin_a, cos_a) = angle.sin_cos();
    let r = half * scale;
    let mut builder = PathBuilder::fill();
    for (index, &(vx, vy)) in VERTICES.iter().enumerate() {
        let rx = (vx * cos_a - vy * sin_a) * r + cx;
        let ry = (vx * sin_a + vy * cos_a) * r + cy;
        if index == 0 {
            builder.move_to(px_pt(rx, ry));
        } else {
            builder.line_to(px_pt(rx, ry));
        }
    }
    builder.close();
    builder.build().ok()
}

struct SpinnerFrame {
    ox: f32,
    cx: f32,
    cy: f32,
    width: f32,
    height: f32,
    extent: f32,
    stroke: f32,
    ring_radius: f32,
    phase: f32,
    reduced_motion: bool,
}

fn paint_ring(window: &mut Window, frame: &SpinnerFrame, color: Hsla) {
    if let Some(track) = build_arc_path(
        frame.cx,
        frame.cy,
        frame.ring_radius,
        0.0,
        TAU,
        frame.stroke,
        28,
    ) {
        window.paint_path(track, with_alpha(color, 0.2));
    }
    let start = frame.phase * TAU - FRAC_PI_2;
    if let Some(quarter) = build_arc_path(
        frame.cx,
        frame.cy,
        frame.ring_radius,
        start,
        FRAC_PI_2,
        frame.stroke,
        12,
    ) {
        window.paint_path(quarter, color);
    }
}

fn paint_arc(window: &mut Window, frame: &SpinnerFrame, color: Hsla) {
    const SEGMENTS: u8 = 6;
    let base = frame.phase * TAU - FRAC_PI_2;
    let seg_sweep = (TAU * 0.85) / f32::from(SEGMENTS);
    for seg in 0..SEGMENTS {
        let seg_f = f32::from(seg);
        let frac = (seg_f + 1.0) / f32::from(SEGMENTS);
        let seg_start = base + seg_sweep * seg_f;
        if let Some(arc) = build_arc_path(
            frame.cx,
            frame.cy,
            frame.ring_radius,
            seg_start,
            seg_sweep * 1.05,
            frame.stroke,
            6,
        ) {
            window.paint_path(arc, with_alpha(color, frac));
        }
    }
}

fn paint_dots(window: &mut Window, frame: &SpinnerFrame, color: Hsla, direction: Direction) {
    let dot_diameter = frame.height * 0.32;
    let dot_radius = dot_diameter * 0.5;
    let span = (frame.width - dot_diameter).max(0.0);
    for index in 0..DOT_DELAYS.len() {
        let visual_idx = if direction == Direction::Rtl {
            2 - index
        } else {
            index
        };
        #[allow(clippy::cast_precision_loss, reason = "visual_idx is 0..=2")]
        let x = frame.ox + dot_radius + span * (visual_idx as f32 * 0.5);
        let (lift, alpha) = dot_state(frame.phase, index, frame.reduced_motion);
        let y = frame.cy - lift * dot_diameter * 0.45;
        if let Some(dot) = build_circle_path(x, y, dot_radius) {
            window.paint_path(dot, with_alpha(color, alpha));
        }
    }
}

fn paint_pulse(window: &mut Window, frame: &SpinnerFrame, color: Hsla) {
    let (core_scale, alpha, ripple) = pulse_state(frame.phase, frame.reduced_motion);
    let core_radius = frame.extent * 0.5 * core_scale;
    if let Some((ripple_frac, ripple_alpha)) = ripple {
        let ripple_radius = core_radius + frame.extent * ripple_frac;
        if let Some(ring) = build_circle_path(frame.cx, frame.cy, ripple_radius) {
            window.paint_path(ring, with_alpha(color, ripple_alpha));
        }
    }
    if let Some(core) = build_circle_path(frame.cx, frame.cy, core_radius) {
        window.paint_path(core, with_alpha(color, alpha));
    }
}

fn paint_bars(window: &mut Window, frame: &SpinnerFrame, color: Hsla, direction: Direction) {
    let bar_w = frame.width * 0.18;
    let gap = ((frame.width - bar_w * 4.0) / 3.0).max(0.0);
    for index in 0..BAR_OFFSETS.len() {
        let visual_idx = if direction == Direction::Rtl {
            3 - index
        } else {
            index
        };
        #[allow(clippy::cast_precision_loss, reason = "visual_idx is 0..=3")]
        let x = frame.ox + visual_idx as f32 * (bar_w + gap);
        let (height_frac, alpha) = bar_state(frame.phase, index, frame.reduced_motion);
        let bar_h = frame.height * height_frac;
        let y = frame.cy - bar_h * 0.5;
        if let Some(bar) = build_bar_path(x, y, bar_w, bar_h) {
            window.paint_path(bar, with_alpha(color, alpha));
        }
    }
}

fn paint_orbit(window: &mut Window, frame: &SpinnerFrame, color: Hsla) {
    let orbit_r = frame.extent * 0.36;
    if let Some(track) = build_arc_path(
        frame.cx,
        frame.cy,
        orbit_r,
        0.0,
        TAU,
        (frame.extent * 0.05).max(1.0),
        24,
    ) {
        window.paint_path(track, with_alpha(color, 0.15));
    }
    let angle = frame.phase * TAU - FRAC_PI_2;
    let primary_x = frame.cx + orbit_r * angle.cos();
    let primary_y = frame.cy + orbit_r * angle.sin();
    if let Some(sat) = build_circle_path(primary_x, primary_y, frame.extent * 0.13) {
        window.paint_path(sat, color);
    }
    let secondary_x = frame.cx - orbit_r * angle.cos();
    let secondary_y = frame.cy - orbit_r * angle.sin();
    if let Some(sat) = build_circle_path(secondary_x, secondary_y, frame.extent * 0.11) {
        window.paint_path(sat, with_alpha(color, 0.4));
    }
}

fn paint_sparkle(window: &mut Window, frame: &SpinnerFrame, start: Hsla, end: Hsla) {
    let (angle, scale, alpha, mix_t) = sparkle_state(frame.phase, frame.reduced_motion);
    let fill = with_alpha(mix(start, end, mix_t), alpha);
    if !fill.is_transparent()
        && let Some(star) = build_sparkle_path(frame.cx, frame.cy, frame.extent * 0.5, angle, scale)
    {
        window.paint_path(star, fill);
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "paints one frame of any SpinnerDrawing from resolved bounds and colours"
)]
fn paint_spinner(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    drawing: SpinnerDrawing,
    min_stroke_px: f32,
    color: Hsla,
    sparkle_start: Hsla,
    sparkle_end: Hsla,
    direction: Direction,
    phase: f32,
    reduced_motion: bool,
) {
    let width = bounds.size.width.as_f32();
    let height = bounds.size.height.as_f32();
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return;
    }
    let ox = bounds.origin.x.as_f32();
    let oy = bounds.origin.y.as_f32();
    let extent = width.min(height);
    let stroke = min_stroke_px.max(extent / 10.0);
    let frame = SpinnerFrame {
        ox,
        cx: ox + width * 0.5,
        cy: oy + height * 0.5,
        width,
        height,
        extent,
        stroke,
        ring_radius: (extent - stroke) * 0.5,
        phase,
        reduced_motion,
    };

    if drawing == SpinnerDrawing::Sparkle {
        paint_sparkle(window, &frame, sparkle_start, sparkle_end);
        return;
    }
    if color.is_transparent() {
        return;
    }
    match drawing {
        SpinnerDrawing::Ring => paint_ring(window, &frame, color),
        SpinnerDrawing::Arc => paint_arc(window, &frame, color),
        SpinnerDrawing::Dots => paint_dots(window, &frame, color, direction),
        SpinnerDrawing::Pulse => paint_pulse(window, &frame, color),
        SpinnerDrawing::Bars => paint_bars(window, &frame, color, direction),
        SpinnerDrawing::Orbit => paint_orbit(window, &frame, color),
        SpinnerDrawing::Sparkle => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::rems;

    #[test]
    fn spinner_geometry_builders_handle_valid_and_degenerate_inputs() {
        assert!(build_arc_path(10.0, 10.0, 8.0, 0.0, FRAC_PI_2, 2.0, 12).is_some());
        assert!(build_arc_path(10.0, 10.0, 0.0, 0.0, FRAC_PI_2, 2.0, 12).is_none());
        assert!(build_arc_path(10.0, 10.0, 8.0, 0.0, FRAC_PI_2, f32::NAN, 12).is_none());

        assert!(build_circle_path(10.0, 10.0, 4.0).is_some());
        assert!(build_circle_path(10.0, 10.0, -1.0).is_none());

        assert!(build_bar_path(2.0, 2.0, 3.0, 12.0).is_some());
        assert!(build_bar_path(2.0, 2.0, 0.0, 12.0).is_none());

        assert!(build_sparkle_path(10.0, 10.0, 8.0, 0.4, 0.85).is_some());
        assert!(build_sparkle_path(10.0, 10.0, 0.0, 0.4, 0.85).is_none());
    }

    #[test]
    fn bars_wave_propagates_forward_from_bar_zero_to_bar_three() {
        // Each bar peaks when `(phase - offset) mod 1.0 == 0.5`:
        // bar 0 at 0.5, bar 1 at 0.7, bar 2 at 0.9, bar 3 at 0.1.
        let peak_phases = [0.5_f32, 0.7, 0.9, 0.1];
        for (bar_index, &phase) in peak_phases.iter().enumerate() {
            let (peak_h, peak_a) = bar_state(phase, bar_index, false);
            assert!(
                (peak_h - 1.0).abs() < 1e-5,
                "bar {bar_index} should reach full height at phase {phase}, got {peak_h}"
            );
            assert!((peak_a - 1.0).abs() < f32::EPSILON);
            for other in 0..4 {
                if other != bar_index {
                    let (other_h, _) = bar_state(phase, other, false);
                    assert!(
                        other_h < peak_h,
                        "bar {other} ({other_h}) should not tie peak bar {bar_index} ({peak_h}) at phase {phase}"
                    );
                }
            }
        }
    }

    #[test]
    fn reduced_motion_swaps_non_rotating_drawings_to_opacity_fade_without_movement() {
        for phase in [0.0_f32, 0.25, 0.5, 0.75] {
            for idx in 0..3 {
                let (lift, alpha) = dot_state(phase, idx, true);
                assert!((lift - 0.0).abs() < f32::EPSILON);
                assert!((0.35..=1.0).contains(&alpha));
            }
            for idx in 0..4 {
                let (height_frac, alpha) = bar_state(phase, idx, true);
                assert!((height_frac - 1.0).abs() < f32::EPSILON);
                assert!((0.35..=1.0).contains(&alpha));
            }
            let (pulse_scale, pulse_alpha, ripple) = pulse_state(phase, true);
            assert!((pulse_scale - 0.5).abs() < f32::EPSILON);
            assert!((0.35..=1.0).contains(&pulse_alpha));
            assert!(ripple.is_none());

            let (angle, sparkle_scale, sparkle_alpha, _) = sparkle_state(phase, true);
            assert!((angle - 0.0).abs() < f32::EPSILON);
            assert!((sparkle_scale - 0.85).abs() < f32::EPSILON);
            assert!((0.35..=1.0).contains(&sparkle_alpha));
        }

        // Opacity reaches 0.35 at 0.0 and 1.0 at 0.5 (fc-spinner-fade).
        assert!((fade_opacity(0.0) - 0.35).abs() < 1e-5);
        assert!((fade_opacity(0.5) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn min_stroke_scales_with_window_rem_size_and_phase_wraps_cleanly() {
        let rem_stroke: AbsoluteLength = rems(0.25).into();
        assert!((stroke_to_pixels(rem_stroke, px(16.0)) - 4.0).abs() < f32::EPSILON);
        assert!((stroke_to_pixels(rem_stroke, px(24.0)) - 6.0).abs() < f32::EPSILON);
        let px_stroke: AbsoluteLength = px(2.0).into();
        assert!((stroke_to_pixels(px_stroke, px(24.0)) - 2.0).abs() < f32::EPSILON);

        let normal = phase_for_elapsed(Duration::from_millis(350), Duration::from_millis(700));
        let slowed = phase_for_elapsed(Duration::from_millis(350), Duration::from_millis(2100));
        assert!((normal - 0.5).abs() < 1e-5);
        assert!((slowed - (1.0 / 6.0)).abs() < 1e-5);
        assert!(
            (phase_for_elapsed(Duration::from_millis(100), Duration::ZERO) - 0.0).abs()
                < f32::EPSILON
        );
    }
}
