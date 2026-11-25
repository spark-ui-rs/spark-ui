//! The one seam layout needs from a font stack.

use crate::geom::Size;

pub trait TextMeasure {
    /// Size of `text` at `size` px, wrapped to `max_width` (`f32::INFINITY` = no wrap).
    fn measure(&mut self, text: &str, size: f32, max_width: f32) -> Size;
}

/// Deterministic fake for tests: every char is `0.5 * size` wide, lines are `1.25 * size`.
#[derive(Debug, Default)]
pub struct MonoMeasure;

impl TextMeasure for MonoMeasure {
    fn measure(&mut self, text: &str, size: f32, max_width: f32) -> Size {
        let cw = size * 0.5;
        let lh = size * 1.25;
        let per_line = if max_width.is_finite() {
            ((max_width / cw).floor() as usize).max(1)
        } else {
            usize::MAX
        };
        let mut lines = 0usize;
        let mut widest = 0usize;
        for raw in text.split('\n') {
            let n = raw.chars().count();
            let wraps = if n == 0 { 1 } else { n.div_ceil(per_line) };
            lines += wraps;
            widest = widest.max(n.min(per_line));
        }
        Size::new(widest as f32 * cw, lines as f32 * lh)
    }
}
