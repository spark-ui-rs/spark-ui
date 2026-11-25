//! The display list: the ONLY thing a renderer backend sees.
//!
//! Retained tree → immediate list per frame. A backend (vello in `sgc-shell`, a recorder in
//! tests) replays it. Keeping this boundary data-only is what lets the core stay headless.

use crate::geom::{Color, Rect};

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    FillRect {
        rect: Rect,
        color: Color,
        radius: f32,
    },
    StrokeRect {
        rect: Rect,
        color: Color,
        radius: f32,
        width: f32,
    },
    /// Text laid out into `rect.w` (wrapping), top-left anchored.
    Text {
        rect: Rect,
        text: String,
        size: f32,
        color: Color,
    },
    PushClip(Rect),
    PopClip,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplayList {
    pub cmds: Vec<Cmd>,
}

impl DisplayList {
    pub fn push(&mut self, c: Cmd) {
        self.cmds.push(c);
    }

    /// Every text run, in paint order — handy for assertions.
    pub fn texts(&self) -> Vec<&str> {
        self.cmds
            .iter()
            .filter_map(|c| match c {
                Cmd::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }
}
