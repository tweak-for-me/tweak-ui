use std::time::Duration;

use gpui_kit::{App, Hsla, Svg, TimedTransformation, Transformation};

use crate::{motion, widgets::icon};

/// One turn of the glyph.
const TURN: Duration = Duration::from_millis(1200);

/// `path` as an icon of `size` px that turns while something works: once in 1.2 s, painted once and moved by the window
/// (no frame of ours per turn). Still where motion is not full.
pub fn spinner(path: &'static str, size: f32, color: impl Into<Hsla>, cx: &App) -> Svg {
    let glyph = icon(path, size, color);
    if motion::full(cx) { glyph.with_timed_transformation(TimedTransformation::rotation(TURN, Transformation::default())) } else { glyph }
}
