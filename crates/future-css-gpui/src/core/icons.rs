//! Safe SVG-path icon renderer over `gpui::canvas` and `gpui::PathBuilder`.

#![allow(dead_code, reason = "used by Icon and Button components in Tasks 5-8")]

use crate::{Direction, IconName};
use fc_tokens::{ICON_STROKE_WIDTH, ICON_VIEWBOX};
use gpui::{
    AbsoluteLength, Hsla, IntoElement, LineCap, LineJoin, Path, PathBuilder, PathStyle, Pixels,
    Point, StrokeOptions, Transform, canvas, point, prelude::*, px,
};

const DEFAULT_VIEWBOX_SIZE: f32 = 24.0;
const DEFAULT_STROKE_WIDTH: f32 = 2.0;

fn viewbox_size() -> f32 {
    ICON_VIEWBOX
        .split_ascii_whitespace()
        .nth(2)
        .and_then(|part| part.parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(DEFAULT_VIEWBOX_SIZE)
}

fn stroke_width() -> f32 {
    ICON_STROKE_WIDTH
        .trim()
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(DEFAULT_STROKE_WIDTH)
}

/// Renders an upstream icon from [`IconName`] into a square canvas of `size`
/// using `color`, flipping horizontally when `name.mirrored()` and `direction`
/// is [`Direction::Rtl`].
pub(crate) fn icon_svg(
    name: IconName,
    size: AbsoluteLength,
    color: Hsla,
    direction: Direction,
) -> impl IntoElement {
    icon_svg_colored(name, size, Some(color), direction)
}

/// Renders an upstream icon from [`IconName`] into a square canvas of `size`,
/// using `color` when provided or inheriting `window.text_style().color`
/// (`currentColor`) when `None`.
pub(crate) fn icon_svg_colored(
    name: IconName,
    size: AbsoluteLength,
    color: Option<Hsla>,
    direction: Direction,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _cx| {
            let paint_color = color.unwrap_or_else(|| window.text_style().color);
            let width = bounds.size.width.as_f32();
            let height = bounds.size.height.as_f32();
            let extent = width.min(height);
            if !extent.is_finite() || extent <= 0.0 || paint_color.is_transparent() {
                return;
            }
            let origin_x = bounds.origin.x.as_f32() + (width - extent) * 0.5;
            let origin_y = bounds.origin.y.as_f32() + (height - extent) * 0.5;
            if let Some(path) = build_icon_path(name, direction, origin_x, origin_y, extent) {
                window.paint_path(path, paint_color);
            }
        },
    )
    .w(size)
    .h(size)
    .flex_shrink_0()
}

pub(crate) fn icon_transform(
    name: IconName,
    direction: Direction,
    origin_x: f32,
    origin_y: f32,
    side: f32,
) -> Transform {
    let viewbox = viewbox_size();
    let scale = side / viewbox;
    if name.mirrored() && direction == Direction::Rtl {
        Transform::new(-scale, 0.0, 0.0, scale, origin_x + side, origin_y)
    } else {
        Transform::new(scale, 0.0, 0.0, scale, origin_x, origin_y)
    }
}

pub(crate) fn build_icon_path(
    name: IconName,
    direction: Direction,
    origin_x: f32,
    origin_y: f32,
    side: f32,
) -> Option<Path> {
    if !side.is_finite() || side <= 0.0 {
        return None;
    }
    let scale = side / viewbox_size();
    let mut builder = PathBuilder::fill().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: stroke_width() * scale,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        miter_limit: 4.0,
    }));
    let segments = parse_svg_path(name.path(), &mut builder)?;
    if segments == 0 {
        return None;
    }
    builder.transform(icon_transform(name, direction, origin_x, origin_y, side));
    builder.build().ok()
}

struct PathParser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> PathParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    fn skip_separators(&mut self) {
        while let Some(byte) = self.bytes.get(self.pos).copied() {
            if byte.is_ascii_whitespace() || byte == b',' {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn next_command(&mut self) -> Option<u8> {
        self.skip_separators();
        let byte = self.bytes.get(self.pos).copied()?;
        if matches!(
            byte,
            b'M' | b'm'
                | b'L'
                | b'l'
                | b'H'
                | b'h'
                | b'V'
                | b'v'
                | b'C'
                | b'c'
                | b'S'
                | b's'
                | b'Q'
                | b'q'
                | b'T'
                | b't'
                | b'A'
                | b'a'
                | b'Z'
                | b'z'
        ) {
            self.pos += 1;
            Some(byte)
        } else {
            None
        }
    }

    fn next_number(&mut self) -> Option<f32> {
        self.skip_separators();
        let start = self.pos;
        if matches!(self.bytes.get(self.pos).copied(), Some(b'+' | b'-')) {
            self.pos += 1;
        }
        let mut has_digits = false;
        while matches!(self.bytes.get(self.pos).copied(), Some(b'0'..=b'9')) {
            has_digits = true;
            self.pos += 1;
        }
        if self.bytes.get(self.pos).copied() == Some(b'.') {
            self.pos += 1;
            while matches!(self.bytes.get(self.pos).copied(), Some(b'0'..=b'9')) {
                has_digits = true;
                self.pos += 1;
            }
        }
        if !has_digits {
            self.pos = start;
            return None;
        }
        if matches!(self.bytes.get(self.pos).copied(), Some(b'e' | b'E')) {
            let exp_start = self.pos;
            let mut exp_pos = self.pos + 1;
            if matches!(self.bytes.get(exp_pos).copied(), Some(b'+' | b'-')) {
                exp_pos += 1;
            }
            let mut exp_digits = false;
            while matches!(self.bytes.get(exp_pos).copied(), Some(b'0'..=b'9')) {
                exp_digits = true;
                exp_pos += 1;
            }
            if exp_digits {
                self.pos = exp_pos;
            } else {
                self.pos = exp_start;
            }
        }
        self.src
            .get(start..self.pos)?
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite())
    }

    fn next_flag(&mut self) -> Option<bool> {
        self.skip_separators();
        match self.bytes.get(self.pos).copied() {
            Some(b'0') => {
                self.pos += 1;
                Some(false)
            }
            Some(b'1') => {
                self.pos += 1;
                Some(true)
            }
            _ => None,
        }
    }
}

fn px_point(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn reflect(current: (f32, f32), prev_ctrl: Option<(f32, f32)>) -> (f32, f32) {
    match prev_ctrl {
        Some((cx, cy)) => (2.0 * current.0 - cx, 2.0 * current.1 - cy),
        None => current,
    }
}

#[derive(Default)]
struct PathCursor {
    current: (f32, f32),
    subpath_start: (f32, f32),
    last_cubic_ctrl: Option<(f32, f32)>,
    last_quad_ctrl: Option<(f32, f32)>,
}

impl PathCursor {
    fn resolve(&self, relative: bool, x: f32, y: f32) -> (f32, f32) {
        if relative {
            (self.current.0 + x, self.current.1 + y)
        } else {
            (x, y)
        }
    }

    fn move_point(&mut self, to: (f32, f32), builder: &mut PathBuilder, is_move: bool) {
        if is_move {
            builder.move_to(px_point(to.0, to.1));
            self.subpath_start = to;
        } else {
            builder.line_to(px_point(to.0, to.1));
        }
        self.current = to;
        self.last_cubic_ctrl = None;
        self.last_quad_ctrl = None;
    }

    fn cubic_to(
        &mut self,
        c1: (f32, f32),
        c2: (f32, f32),
        to: (f32, f32),
        builder: &mut PathBuilder,
    ) {
        builder.cubic_bezier_to(
            px_point(to.0, to.1),
            px_point(c1.0, c1.1),
            px_point(c2.0, c2.1),
        );
        self.current = to;
        self.last_cubic_ctrl = Some(c2);
        self.last_quad_ctrl = None;
    }

    fn quad_to(&mut self, ctrl: (f32, f32), to: (f32, f32), builder: &mut PathBuilder) {
        builder.curve_to(px_point(to.0, to.1), px_point(ctrl.0, ctrl.1));
        self.current = to;
        self.last_quad_ctrl = Some(ctrl);
        self.last_cubic_ctrl = None;
    }

    fn step(
        &mut self,
        cmd: &mut Option<u8>,
        parser: &mut PathParser<'_>,
        builder: &mut PathBuilder,
    ) -> Option<bool> {
        let active = (*cmd)?;
        match active {
            b'M' | b'm' => {
                let to = self.resolve(active == b'm', parser.next_number()?, parser.next_number()?);
                self.move_point(to, builder, true);
                *cmd = Some(if active == b'm' { b'l' } else { b'L' });
                Some(true)
            }
            b'L' | b'l' => {
                let to = self.resolve(active == b'l', parser.next_number()?, parser.next_number()?);
                self.move_point(to, builder, false);
                Some(true)
            }
            b'H' | b'h' => {
                let x = parser.next_number()?;
                let to_x = if active == b'h' {
                    self.current.0 + x
                } else {
                    x
                };
                self.move_point((to_x, self.current.1), builder, false);
                Some(true)
            }
            b'V' | b'v' => {
                let y = parser.next_number()?;
                let to_y = if active == b'v' {
                    self.current.1 + y
                } else {
                    y
                };
                self.move_point((self.current.0, to_y), builder, false);
                Some(true)
            }
            b'C' | b'c' => {
                let rel = active == b'c';
                let c1 = self.resolve(rel, parser.next_number()?, parser.next_number()?);
                let c2 = self.resolve(rel, parser.next_number()?, parser.next_number()?);
                let to = self.resolve(rel, parser.next_number()?, parser.next_number()?);
                self.cubic_to(c1, c2, to, builder);
                Some(true)
            }
            b'S' | b's' => {
                let rel = active == b's';
                let c1 = reflect(self.current, self.last_cubic_ctrl);
                let c2 = self.resolve(rel, parser.next_number()?, parser.next_number()?);
                let to = self.resolve(rel, parser.next_number()?, parser.next_number()?);
                self.cubic_to(c1, c2, to, builder);
                Some(true)
            }
            b'Q' | b'q' => {
                let rel = active == b'q';
                let ctrl = self.resolve(rel, parser.next_number()?, parser.next_number()?);
                let to = self.resolve(rel, parser.next_number()?, parser.next_number()?);
                self.quad_to(ctrl, to, builder);
                Some(true)
            }
            b'T' | b't' => {
                let ctrl = reflect(self.current, self.last_quad_ctrl);
                let to = self.resolve(active == b't', parser.next_number()?, parser.next_number()?);
                self.quad_to(ctrl, to, builder);
                Some(true)
            }
            b'A' | b'a' => {
                let (rx, ry, rot) = (
                    parser.next_number()?,
                    parser.next_number()?,
                    parser.next_number()?,
                );
                let (large_arc, sweep) = (parser.next_flag()?, parser.next_flag()?);
                let to = self.resolve(active == b'a', parser.next_number()?, parser.next_number()?);
                builder.arc_to(
                    px_point(rx, ry),
                    px(rot),
                    large_arc,
                    sweep,
                    px_point(to.0, to.1),
                );
                self.current = to;
                self.last_cubic_ctrl = None;
                self.last_quad_ctrl = None;
                Some(true)
            }
            b'Z' | b'z' => {
                builder.close();
                self.current = self.subpath_start;
                self.last_cubic_ctrl = None;
                self.last_quad_ctrl = None;
                *cmd = None;
                Some(true)
            }
            _ => Some(false),
        }
    }
}

fn parse_svg_path(path_data: &str, builder: &mut PathBuilder) -> Option<usize> {
    let mut parser = PathParser::new(path_data);
    let mut cursor = PathCursor::default();
    let mut cmd: Option<u8> = None;
    let mut segments = 0_usize;

    loop {
        if let Some(next) = parser.next_command() {
            cmd = Some(next);
        }
        if cmd.is_none() {
            break;
        }
        match cursor.step(&mut cmd, &mut parser, builder) {
            Some(true) => segments += 1,
            Some(false) | None => break,
        }
    }

    parser.skip_separators();
    if parser.pos < parser.bytes.len() {
        return None;
    }
    Some(segments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, Window, div, px};

    #[test]
    fn constants_parse_upstream_viewbox_and_stroke() {
        assert!((viewbox_size() - 24.0).abs() < f32::EPSILON);
        assert!((stroke_width() - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn icon_transform_mirrors_only_mirrored_icons_in_rtl() {
        let ltr = icon_transform(IconName::ArrowEnd, Direction::Ltr, 0.0, 0.0, 24.0);
        assert!((ltr.m11 - 1.0).abs() < f32::EPSILON);
        assert!((ltr.m31 - 0.0).abs() < f32::EPSILON);

        let rtl_mirrored = icon_transform(IconName::ArrowEnd, Direction::Rtl, 10.0, 5.0, 24.0);
        assert!((rtl_mirrored.m11 - (-1.0)).abs() < f32::EPSILON);
        assert!((rtl_mirrored.m31 - 34.0).abs() < f32::EPSILON);
        assert!((rtl_mirrored.m32 - 5.0).abs() < f32::EPSILON);

        let rtl_fixed = icon_transform(IconName::Copy, Direction::Rtl, 10.0, 5.0, 24.0);
        assert!((rtl_fixed.m11 - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn all_upstream_icons_parse_and_build_in_ltr_and_rtl() {
        for icon in IconName::ALL {
            for direction in [Direction::Ltr, Direction::Rtl] {
                let built = build_icon_path(*icon, direction, 0.0, 0.0, 20.0);
                assert!(built.is_some(), "failed to build icon {}", icon.as_str());
            }
        }
    }

    #[test]
    fn svg_parser_handles_compact_numbers_and_packed_arc_flags() {
        let mut builder = PathBuilder::fill();
        let segments = parse_svg_path(
            "m1 2 3 4H8V10h1v1C10 11 11 12 12 12c1 0 2 1 2 2s1 2 3 2S20 14 20 12Q18 10 16 10q-1 0-2 1t2 0T18 8A2 2 1e-2 0 1 20 8a2 2 0 012 2z",
            &mut builder,
        );
        assert_eq!(segments, Some(17));

        let mut bad = PathBuilder::fill();
        assert_eq!(parse_svg_path("M1 2X3 4", &mut bad), None);
    }

    struct AllIconsProbe;

    impl Render for AllIconsProbe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .child(icon_svg(
                    IconName::ArrowEnd,
                    px(20.0).into(),
                    gpui::black(),
                    Direction::Ltr,
                ))
                .child(icon_svg(
                    IconName::ArrowEnd,
                    px(20.0).into(),
                    gpui::black(),
                    Direction::Rtl,
                ))
                .children(
                    IconName::ALL
                        .iter()
                        .copied()
                        .map(|icon| icon_svg(icon, px(16.0).into(), gpui::black(), Direction::Rtl)),
                )
        }
    }

    #[gpui::test]
    fn renders_all_icons_in_ltr_and_rtl_without_panicking(cx: &mut TestAppContext) {
        let (_view, cx) = cx.add_window_view(|_, _| AllIconsProbe);
        cx.run_until_parked();
    }
}
