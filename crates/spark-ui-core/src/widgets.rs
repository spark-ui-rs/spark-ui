//! Primitive widgets + shared properties + a small builder.
//!
//! Every widget is stateless; what it shows comes from properties, so a signal, a state
//! style or an inherited value all reach it the same way.

use crate::geom::{Color, Insets, Rect, Size};
use crate::paint::{Cmd, DisplayList};
use crate::reactive::Signal;
use crate::text::TextMeasure;
use crate::tree::{state, Affects, EventCx, EventKind, NodeId, Phase, Property, Tree, Widget};
use std::hash::Hash;

// ── properties ──────────────────────────────────────────────────────────────────────────────

pub static BACKGROUND: Property<Color> = Property {
    name: "background",
    default: || Color::TRANSPARENT,
    affects: Affects::RENDER,
    inherits: false,
};
pub static BORDER_COLOR: Property<Color> = Property {
    name: "border_color",
    default: || Color::TRANSPARENT,
    affects: Affects::RENDER,
    inherits: false,
};
pub static CORNER_RADIUS: Property<f32> = Property {
    name: "corner_radius",
    default: || 0.0,
    affects: Affects::RENDER,
    inherits: false,
};
/// Inherited, like CSS `color`.
pub static FOREGROUND: Property<Color> = Property {
    name: "foreground",
    default: || Color::hex(0xffffff),
    affects: Affects::RENDER,
    inherits: true,
};
/// Inherited; changing it re-measures every text below.
pub static FONT_SIZE: Property<f32> = Property {
    name: "font_size",
    default: || 13.0,
    affects: Affects::MEASURE,
    inherits: true,
};
pub static TEXT: Property<String> = Property {
    name: "text",
    default: String::new,
    affects: Affects::MEASURE,
    inherits: false,
};
pub static PADDING: Property<Insets> = Property {
    name: "padding",
    default: Insets::default,
    affects: Affects::MEASURE,
    inherits: false,
};
pub static SPACING: Property<f32> = Property {
    name: "spacing",
    default: || 0.0,
    affects: Affects::MEASURE,
    inherits: false,
};
pub static HORIZONTAL: Property<bool> = Property {
    name: "horizontal",
    default: || false,
    affects: Affects::MEASURE,
    inherits: false,
};
/// On a stack child: take the stack's leftover main-axis space.
pub static GROW: Property<bool> = Property {
    name: "grow",
    default: || false,
    affects: Affects::MEASURE,
    inherits: false,
};
pub static SCROLL_OFFSET: Property<f32> = Property {
    name: "scroll_offset",
    default: || 0.0,
    affects: Affects::ARRANGE,
    inherits: false,
};
/// Keep the view pinned to the end while it is already at the end (transcript behaviour).
pub static STICK_TO_END: Property<bool> = Property {
    name: "stick_to_end",
    default: || false,
    affects: Affects::NONE,
    inherits: false,
};
static SCROLL_MAX: Property<f32> = Property {
    name: "scroll_max",
    default: || 0.0,
    affects: Affects::NONE,
    inherits: false,
};

fn fill_and_stroke(t: &Tree, n: NodeId, rect: Rect, out: &mut DisplayList) {
    let radius = t.get(n, &CORNER_RADIUS);
    let bg = t.get(n, &BACKGROUND);
    if bg.is_visible() {
        out.push(Cmd::FillRect {
            rect,
            color: bg,
            radius,
        });
    }
    let bc = t.get(n, &BORDER_COLOR);
    if bc.is_visible() {
        out.push(Cmd::StrokeRect {
            rect,
            color: bc,
            radius,
            width: 1.0,
        });
    }
}

// ── widgets ─────────────────────────────────────────────────────────────────────────────────

pub struct Text;

impl Widget for Text {
    fn measure(&self, t: &mut Tree, n: NodeId, avail: Size, tm: &mut dyn TextMeasure) -> Size {
        tm.measure(&t.get(n, &TEXT), t.get(n, &FONT_SIZE), avail.w)
    }

    fn paint(&self, t: &Tree, n: NodeId, rect: Rect, out: &mut DisplayList) {
        out.push(Cmd::Text {
            rect,
            text: t.get(n, &TEXT),
            size: t.get(n, &FONT_SIZE),
            color: t.get(n, &FOREGROUND),
        });
    }
}

/// Background, border, padding around at most one child.
pub struct Border;

impl Widget for Border {
    fn measure(&self, t: &mut Tree, n: NodeId, avail: Size, tm: &mut dyn TextMeasure) -> Size {
        let pad = t.get(n, &PADDING);
        let inner = Size::new(
            (avail.w - pad.horizontal()).max(0.0),
            (avail.h - pad.vertical()).max(0.0),
        );
        let child = t.children(n).first().copied();
        let cs = child.map(|c| t.measure(c, inner, tm)).unwrap_or_default();
        Size::new(cs.w + pad.horizontal(), cs.h + pad.vertical())
    }

    fn arrange(&self, t: &mut Tree, n: NodeId, rect: Rect) {
        let inner = rect.deflate(t.get(n, &PADDING));
        if let Some(c) = t.children(n).first().copied() {
            t.arrange(c, inner);
        }
    }

    fn paint(&self, t: &Tree, n: NodeId, rect: Rect, out: &mut DisplayList) {
        fill_and_stroke(t, n, rect, out);
    }
}

/// Vertical (default) or horizontal stack. Children marked `GROW` share the leftover space.
pub struct Stack;

impl Widget for Stack {
    fn measure(&self, t: &mut Tree, n: NodeId, avail: Size, tm: &mut dyn TextMeasure) -> Size {
        let horiz = t.get(n, &HORIZONTAL);
        let gap = t.get(n, &SPACING);
        let kids = t.children(n).to_vec();
        let main_avail = if horiz { avail.w } else { avail.h };
        let gaps = gap * kids.len().saturating_sub(1) as f32;
        let (mut main, mut cross) = (gaps, 0.0f32);
        let mut growers = Vec::new();
        // Fixed children first, at their natural main-axis size…
        for &c in &kids {
            if t.get(c, &GROW) {
                growers.push(c);
                continue;
            }
            let s = if horiz {
                t.measure(c, Size::new(f32::INFINITY, avail.h), tm)
            } else {
                t.measure(c, Size::new(avail.w, f32::INFINITY), tm)
            };
            main += if horiz { s.w } else { s.h };
            cross = cross.max(if horiz { s.h } else { s.w });
        }
        // …then growers split what is left (so a scroller gets a FINITE viewport).
        let share = if growers.is_empty() {
            0.0
        } else {
            ((main_avail - main).max(0.0)) / growers.len() as f32
        };
        for c in growers {
            let s = if horiz {
                t.measure(c, Size::new(share, avail.h), tm)
            } else {
                t.measure(c, Size::new(avail.w, share), tm)
            };
            main += if horiz { s.w } else { s.h };
            cross = cross.max(if horiz { s.h } else { s.w });
        }
        if horiz {
            Size::new(main, cross)
        } else {
            Size::new(cross, main)
        }
    }

    fn arrange(&self, t: &mut Tree, n: NodeId, rect: Rect) {
        let horiz = t.get(n, &HORIZONTAL);
        let gap = t.get(n, &SPACING);
        let kids = t.children(n).to_vec();
        let used: f32 = kids
            .iter()
            .map(|&c| {
                let d = t.desired(c);
                if horiz {
                    d.w
                } else {
                    d.h
                }
            })
            .sum::<f32>()
            + gap * kids.len().saturating_sub(1) as f32;
        let growers = kids.iter().filter(|&&c| t.get(c, &GROW)).count();
        let extra = if growers == 0 {
            0.0
        } else {
            ((if horiz { rect.w } else { rect.h }) - used).max(0.0) / growers as f32
        };
        let mut at = if horiz { rect.x } else { rect.y };
        for c in kids {
            let d = t.desired(c);
            let bonus = if t.get(c, &GROW) { extra } else { 0.0 };
            if horiz {
                let w = d.w + bonus;
                t.arrange(c, Rect::new(at, rect.y, w, rect.h));
                at += w + gap;
            } else {
                let h = d.h + bonus;
                t.arrange(c, Rect::new(rect.x, at, rect.w, h));
                at += h + gap;
            }
        }
    }

    fn paint(&self, t: &Tree, n: NodeId, rect: Rect, out: &mut DisplayList) {
        fill_and_stroke(t, n, rect, out);
    }
}

/// Vertical scroller over one child. Clips; consumes wheel events.
pub struct Scroll;

impl Widget for Scroll {
    fn measure(&self, t: &mut Tree, n: NodeId, avail: Size, tm: &mut dyn TextMeasure) -> Size {
        let child = t.children(n).first().copied();
        let cs = child
            .map(|c| t.measure(c, Size::new(avail.w, f32::INFINITY), tm))
            .unwrap_or_default();
        Size::new(cs.w.min(avail.w), cs.h.min(avail.h))
    }

    fn arrange(&self, t: &mut Tree, n: NodeId, rect: Rect) {
        let Some(c) = t.children(n).first().copied() else {
            return;
        };
        let content_h = t.desired(c).h;
        let max = (content_h - rect.h).max(0.0);
        let prev_max = t.get(n, &SCROLL_MAX);
        let mut off = t.get(n, &SCROLL_OFFSET);
        if t.get(n, &STICK_TO_END) && prev_max - off <= 1.0 {
            off = max;
        }
        let off = off.clamp(0.0, max);
        t.set_silent(n, &SCROLL_OFFSET, off);
        t.set_silent(n, &SCROLL_MAX, max);
        t.arrange(
            c,
            Rect::new(rect.x, rect.y - off, rect.w, content_h.max(rect.h)),
        );
    }

    fn paint(&self, t: &Tree, n: NodeId, rect: Rect, out: &mut DisplayList) {
        fill_and_stroke(t, n, rect, out);
    }

    fn clips(&self) -> bool {
        true
    }
}

// ── builder ─────────────────────────────────────────────────────────────────────────────────

/// Fluent construction: `tree.el(Border).set(&PADDING, ..).child(|t| ..).id()`.
pub struct El<'t> {
    pub tree: &'t mut Tree,
    pub id: NodeId,
}

impl Tree {
    pub fn el(&mut self, w: impl Widget + 'static) -> El<'_> {
        let id = self.create(w);
        El { tree: self, id }
    }
}

impl El<'_> {
    pub fn set<T: Clone + PartialEq + 'static>(self, p: &Property<T>, v: T) -> Self {
        self.tree.set(self.id, p, v);
        self
    }

    pub fn bind<T: Clone + PartialEq + 'static>(
        self,
        p: &'static Property<T>,
        f: impl Fn() -> T + 'static,
    ) -> Self {
        self.tree.bind(self.id, p, f);
        self
    }

    pub fn style<T: 'static>(self, when: u8, p: &Property<T>, v: T) -> Self {
        self.tree.add_style(self.id, when, p, v);
        self
    }

    pub fn on(self, kind: EventKind, h: impl Fn(&mut EventCx) + 'static) -> Self {
        self.tree.on(self.id, kind, Phase::Bubble, h);
        self
    }

    pub fn child(self, f: impl FnOnce(&mut Tree) -> NodeId) -> Self {
        let c = f(self.tree);
        self.tree.append(self.id, c);
        self
    }

    pub fn keyed<I: 'static, K: Eq + Hash + 'static>(
        self,
        items: impl Fn() -> Vec<I> + 'static,
        key: impl Fn(&I) -> K + 'static,
        build: impl Fn(&mut Tree, &I) -> NodeId + 'static,
    ) -> Self {
        self.tree.bind_children(self.id, items, key, build);
        self
    }

    pub fn id(self) -> NodeId {
        self.id
    }
}

// ── composites ──────────────────────────────────────────────────────────────────────────────

pub fn label(t: &mut Tree, text: impl Into<String>) -> NodeId {
    t.el(Text).set(&TEXT, text.into()).id()
}

pub fn dyn_label(t: &mut Tree, f: impl Fn() -> String + 'static) -> NodeId {
    t.el(Text).bind(&TEXT, f).id()
}

/// Colours for a button's three visual states.
#[derive(Clone, Copy, Debug)]
pub struct ButtonLook {
    pub rest: Color,
    pub hover: Color,
    pub pressed: Color,
    pub ink: Color,
}

pub fn button(
    t: &mut Tree,
    text: impl Into<String>,
    look: ButtonLook,
    on_click: impl Fn() + 'static,
) -> NodeId {
    let text = text.into();
    t.el(Border)
        .set(&PADDING, Insets::xy(12.0, 6.0))
        .set(&CORNER_RADIUS, 4.0)
        .set(&FOREGROUND, look.ink)
        .style(0, &BACKGROUND, look.rest)
        .style(state::POINTER_OVER, &BACKGROUND, look.hover)
        .style(state::PRESSED, &BACKGROUND, look.pressed)
        .on(EventKind::Click, move |cx| {
            on_click();
            cx.handled = true;
        })
        .child(|t| label(t, text))
        .id()
}

pub fn scroll(t: &mut Tree, content: impl FnOnce(&mut Tree) -> NodeId) -> NodeId {
    t.el(Scroll)
        .on(EventKind::Wheel, |cx| {
            let off = cx.tree.get(cx.current, &SCROLL_OFFSET) + cx.wheel_dy;
            let max = cx.tree.get(cx.current, &SCROLL_MAX);
            cx.tree.set(cx.current, &SCROLL_OFFSET, off.clamp(0.0, max));
            cx.handled = true;
        })
        .child(content)
        .id()
}

/// Convenience for a handler that only needs to flip a signal.
pub fn toggle(s: Signal<bool>) -> impl Fn() {
    move || s.update(|v| *v = !*v)
}
