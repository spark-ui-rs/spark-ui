//! The retained element tree.
//!
//! - **Arena** of nodes addressed by `NodeId` — no `Rc<RefCell<Node>>` graph, so the tree is
//!   one `&mut` and parent links are plain ids.
//! - **Property store** per node, Avalonia-style precedence: local > style > inherited > default.
//!   Each property declares what it invalidates (`Affects`), so a colour change never re-measures.
//! - **Layout**: two passes (measure → arrange) with per-node dirty flags; a clean node with the
//!   same constraint is skipped.
//! - **Routed events**: tunnel (root→target) then bubble (target→root); hover/pressed are node
//!   state bits that drive state styles (`:pointerover`, `:pressed`).
//! - **Reactivity bridge**: a binding is an effect that *queues* a property write; the tree drains
//!   the queue (`apply_pending`) at frame/event boundaries, so effects never borrow the tree.

use crate::geom::{Point, Rect, Size};
use crate::paint::{Cmd, DisplayList};
use crate::reactive::{self, EffectId};
use crate::text::TextMeasure;
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Affects(u8);

impl Affects {
    pub const NONE: Affects = Affects(0);
    pub const MEASURE: Affects = Affects(1);
    pub const ARRANGE: Affects = Affects(2);
    pub const RENDER: Affects = Affects(4);

    fn has(self, o: Affects) -> bool {
        self.0 & o.0 != 0
    }
}

/// A typed property key. Declared as a `static`; identity is its `name`.
pub struct Property<T: 'static> {
    pub name: &'static str,
    pub default: fn() -> T,
    pub affects: Affects,
    pub inherits: bool,
}

/// Node state bits that state styles match on.
pub mod state {
    pub const POINTER_OVER: u8 = 1;
    pub const PRESSED: u8 = 2;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    PointerDown,
    PointerUp,
    PointerMove,
    Wheel,
    /// Synthesised: down and up on the same element.
    Click,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Tunnel,
    Bubble,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    PointerMove(Point),
    PointerDown(Point),
    PointerUp(Point),
    Wheel { at: Point, dy: f32 },
    PointerLeave,
}

pub struct EventCx<'a> {
    pub tree: &'a mut Tree,
    pub kind: EventKind,
    pub phase: Phase,
    pub target: NodeId,
    pub current: NodeId,
    pub pos: Point,
    pub wheel_dy: f32,
    pub handled: bool,
}

pub type Handler = Rc<dyn Fn(&mut EventCx)>;

/// Behaviour of one node kind. Stateless: all state lives in the node's properties,
/// which is what lets bindings, styles and inheritance reach it uniformly.
pub trait Widget {
    fn measure(&self, t: &mut Tree, n: NodeId, avail: Size, tm: &mut dyn TextMeasure) -> Size;

    fn arrange(&self, t: &mut Tree, n: NodeId, rect: Rect) {
        for c in t.children(n).to_vec() {
            t.arrange(c, rect);
        }
    }

    fn paint(&self, _t: &Tree, _n: NodeId, _rect: Rect, _out: &mut DisplayList) {}

    fn clips(&self) -> bool {
        false
    }
}

#[derive(Default)]
struct Slot {
    local: Option<Rc<dyn Any>>,
    style: Option<Rc<dyn Any>>,
}

impl Slot {
    fn effective(&self) -> Option<&Rc<dyn Any>> {
        self.local.as_ref().or(self.style.as_ref())
    }
}

struct StyleRule {
    when: u8,
    prop: &'static str,
    affects: Affects,
    inherits: bool,
    value: Rc<dyn Any>,
}

struct LayoutState {
    desired: Size,
    avail: Option<Size>,
    rect: Rect,
    measure_dirty: bool,
    arrange_dirty: bool,
}

struct Node {
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    widget: Rc<dyn Widget>,
    props: HashMap<&'static str, Slot>,
    layout: LayoutState,
    state: u8,
    styles: Vec<StyleRule>,
    handlers: Vec<(EventKind, Phase, Handler)>,
    effects: Vec<EffectId>,
}

/// Work counters for one `layout` call — the probe tests use to prove invalidation is narrow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub measures: usize,
    pub arranges: usize,
}

type Pending = Box<dyn FnOnce(&mut Tree)>;

thread_local! {
    static PENDING: RefCell<Vec<Pending>> = const { RefCell::new(Vec::new()) };
}

fn queue(f: impl FnOnce(&mut Tree) + 'static) {
    PENDING.with(|q| q.borrow_mut().push(Box::new(f)));
}

#[derive(Default)]
pub struct Tree {
    nodes: Vec<Option<Node>>,
    free: Vec<u32>,
    root: Option<NodeId>,
    render_dirty: bool,
    hover: Vec<NodeId>,
    pressed: Vec<NodeId>,
    pub stats: Stats,
}

impl Tree {
    pub fn new() -> Self {
        Self::default()
    }

    // ── structure ───────────────────────────────────────────────────────────────────────────

    pub fn create(&mut self, widget: impl Widget + 'static) -> NodeId {
        let node = Node {
            parent: None,
            children: Vec::new(),
            widget: Rc::new(widget),
            props: HashMap::new(),
            layout: LayoutState {
                desired: Size::default(),
                avail: None,
                rect: Rect::default(),
                measure_dirty: true,
                arrange_dirty: true,
            },
            state: 0,
            styles: Vec::new(),
            handlers: Vec::new(),
            effects: Vec::new(),
        };
        match self.free.pop() {
            Some(i) => {
                self.nodes[i as usize] = Some(node);
                NodeId(i)
            }
            None => {
                self.nodes.push(Some(node));
                NodeId(self.nodes.len() as u32 - 1)
            }
        }
    }

    fn node(&self, n: NodeId) -> &Node {
        self.nodes[n.0 as usize].as_ref().expect("live NodeId")
    }

    fn node_mut(&mut self, n: NodeId) -> &mut Node {
        self.nodes[n.0 as usize].as_mut().expect("live NodeId")
    }

    pub fn is_live(&self, n: NodeId) -> bool {
        self.nodes.get(n.0 as usize).is_some_and(Option::is_some)
    }

    pub fn live_count(&self) -> usize {
        self.nodes.iter().filter(|n| n.is_some()).count()
    }

    pub fn set_root(&mut self, n: NodeId) {
        self.root = Some(n);
        self.invalidate(n, Affects::MEASURE);
    }

    pub fn root(&self) -> Option<NodeId> {
        self.root
    }

    pub fn parent(&self, n: NodeId) -> Option<NodeId> {
        self.node(n).parent
    }

    pub fn children(&self, n: NodeId) -> &[NodeId] {
        &self.node(n).children
    }

    pub fn append(&mut self, parent: NodeId, child: NodeId) {
        self.node_mut(child).parent = Some(parent);
        self.node_mut(parent).children.push(child);
        self.invalidate(parent, Affects::MEASURE);
    }

    /// Replace `parent`'s children wholesale (used by keyed reconciliation).
    pub fn set_children(&mut self, parent: NodeId, children: Vec<NodeId>) {
        for &c in &children {
            self.node_mut(c).parent = Some(parent);
        }
        self.node_mut(parent).children = children;
        self.invalidate(parent, Affects::MEASURE);
    }

    /// Detach and free `n` and its subtree, disposing every binding it owns.
    pub fn remove(&mut self, n: NodeId) {
        if let Some(p) = self.node(n).parent {
            self.node_mut(p).children.retain(|&c| c != n);
            self.invalidate(p, Affects::MEASURE);
        }
        self.free_subtree(n);
    }

    fn free_subtree(&mut self, n: NodeId) {
        let node = self.nodes[n.0 as usize].take().expect("live NodeId");
        for e in node.effects {
            reactive::dispose(e);
        }
        self.hover.retain(|&h| h != n);
        self.pressed.retain(|&h| h != n);
        if self.root == Some(n) {
            self.root = None;
        }
        self.free.push(n.0);
        for c in node.children {
            self.free_subtree(c);
        }
    }

    // ── properties ──────────────────────────────────────────────────────────────────────────

    pub fn get<T: Clone + 'static>(&self, n: NodeId, p: &Property<T>) -> T {
        let mut cur = Some(n);
        while let Some(id) = cur {
            let node = self.node(id);
            if let Some(v) = node.props.get(p.name).and_then(Slot::effective) {
                if let Some(v) = v.downcast_ref::<T>() {
                    return v.clone();
                }
            }
            if !p.inherits {
                break;
            }
            cur = node.parent;
        }
        (p.default)()
    }

    /// Set the LOCAL value. Invalidates only if the effective value changed.
    pub fn set<T: Clone + PartialEq + 'static>(&mut self, n: NodeId, p: &Property<T>, v: T) {
        let changed = self.get(n, p) != v;
        self.node_mut(n).props.entry(p.name).or_default().local = Some(Rc::new(v));
        if changed {
            self.invalidate_prop(n, p.affects, p.inherits);
        }
    }

    pub fn clear<T: Clone + PartialEq + 'static>(&mut self, n: NodeId, p: &Property<T>) {
        let before = self.get(n, p);
        if let Some(s) = self.node_mut(n).props.get_mut(p.name) {
            s.local = None;
        }
        if self.get(n, p) != before {
            self.invalidate_prop(n, p.affects, p.inherits);
        }
    }

    /// Write without invalidating — for a widget's own layout bookkeeping during arrange.
    pub fn set_silent<T: 'static>(&mut self, n: NodeId, p: &Property<T>, v: T) {
        self.node_mut(n).props.entry(p.name).or_default().local = Some(Rc::new(v));
    }

    /// Style-layer value applied while every bit of `when` is set in the node's state
    /// (`when == 0` = always). Later rules win. A local value still beats any style.
    pub fn add_style<T: 'static>(&mut self, n: NodeId, when: u8, p: &Property<T>, v: T) {
        self.node_mut(n).styles.push(StyleRule {
            when,
            prop: p.name,
            affects: p.affects,
            inherits: p.inherits,
            value: Rc::new(v),
        });
        self.recompute_styles(n);
    }

    fn recompute_styles(&mut self, n: NodeId) {
        let node = self.node_mut(n);
        let st = node.state;
        // (prop, winning value, affects, inherits)
        type Winner = (&'static str, Option<Rc<dyn Any>>, Affects, bool);
        let mut winners: Vec<Winner> = Vec::new();
        for r in &node.styles {
            let hit = r.when & st == r.when;
            match winners.iter_mut().find(|w| w.0 == r.prop) {
                Some(w) if hit => w.1 = Some(r.value.clone()),
                Some(_) => {}
                None => winners.push((r.prop, hit.then(|| r.value.clone()), r.affects, r.inherits)),
            }
        }
        let mut touched = Vec::new();
        for (prop, value, affects, inherits) in winners {
            let slot = node.props.entry(prop).or_default();
            let same = match (&slot.style, &value) {
                (None, None) => true,
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                _ => false,
            };
            if !same {
                slot.style = value;
                touched.push((affects, inherits));
            }
        }
        for (a, i) in touched {
            self.invalidate_prop(n, a, i);
        }
    }

    pub fn state(&self, n: NodeId) -> u8 {
        self.node(n).state
    }

    fn set_state(&mut self, n: NodeId, bit: u8, on: bool) {
        let node = self.node_mut(n);
        let next = if on {
            node.state | bit
        } else {
            node.state & !bit
        };
        if next != node.state {
            node.state = next;
            self.recompute_styles(n);
        }
    }

    // ── invalidation ────────────────────────────────────────────────────────────────────────

    pub fn invalidate(&mut self, n: NodeId, a: Affects) {
        if a == Affects::NONE {
            return;
        }
        self.render_dirty = true;
        let mut cur = Some(n);
        while let Some(id) = cur {
            let node = self.node_mut(id);
            if a.has(Affects::MEASURE) {
                node.layout.measure_dirty = true;
            }
            if a.has(Affects::MEASURE) || a.has(Affects::ARRANGE) {
                node.layout.arrange_dirty = true;
            } else {
                break; // render-only: no layout flags to propagate
            }
            cur = node.parent;
        }
    }

    fn invalidate_prop(&mut self, n: NodeId, a: Affects, inherits: bool) {
        self.invalidate(n, a);
        if inherits {
            let mut stack = self.node(n).children.clone();
            while let Some(c) = stack.pop() {
                self.invalidate(c, a);
                stack.extend_from_slice(&self.node(c).children);
            }
        }
    }

    pub fn needs_frame(&self) -> bool {
        self.render_dirty
            || PENDING.with(|q| !q.borrow().is_empty())
            || self.root.is_some_and(|r| {
                let l = &self.node(r).layout;
                l.measure_dirty || l.arrange_dirty
            })
    }

    // ── reactivity bridge ───────────────────────────────────────────────────────────────────

    /// Drive a property from signals: `f` re-runs when what it read changes, and the new value
    /// is written at the next `apply_pending`. Disposed with the node.
    pub fn bind<T: Clone + PartialEq + 'static>(
        &mut self,
        n: NodeId,
        p: &'static Property<T>,
        f: impl Fn() -> T + 'static,
    ) {
        let e = reactive::effect(move || {
            let v = f();
            queue(move |t| {
                if t.is_live(n) {
                    t.set(n, p, v);
                }
            });
        });
        self.node_mut(n).effects.push(e);
        self.apply_pending();
    }

    /// Keyed children: `items` is tracked; existing keys keep their node (and its state),
    /// new keys are built, vanished keys are removed. `parent`'s children are wholly owned.
    pub fn bind_children<I, K>(
        &mut self,
        parent: NodeId,
        items: impl Fn() -> Vec<I> + 'static,
        key: impl Fn(&I) -> K + 'static,
        build: impl Fn(&mut Tree, &I) -> NodeId + 'static,
    ) where
        I: 'static,
        K: Eq + Hash + 'static,
    {
        let map: Rc<RefCell<HashMap<K, NodeId>>> = Rc::default();
        let key = Rc::new(key);
        let build = Rc::new(build);
        let e = reactive::effect(move || {
            let list = items();
            let (map, key, build) = (map.clone(), key.clone(), build.clone());
            queue(move |t| {
                if !t.is_live(parent) {
                    return;
                }
                let mut old = map.borrow_mut();
                let mut next = HashMap::with_capacity(list.len());
                let mut order = Vec::with_capacity(list.len());
                for it in &list {
                    let k = key(it);
                    let id = match old.remove(&k) {
                        Some(id) => id,
                        None => build(t, it),
                    };
                    order.push(id);
                    next.insert(k, id);
                }
                for (_, gone) in old.drain() {
                    t.remove(gone);
                }
                if t.children(parent) != order.as_slice() {
                    t.set_children(parent, order);
                }
                *old = next;
            });
        });
        self.node_mut(parent).effects.push(e);
        self.apply_pending();
    }

    /// Drain queued binding writes. Writes may queue more (a new child binding), so loop.
    pub fn apply_pending(&mut self) {
        loop {
            let batch = PENDING.with(|q| std::mem::take(&mut *q.borrow_mut()));
            if batch.is_empty() {
                break;
            }
            for f in batch {
                f(self);
            }
        }
    }

    // ── layout ──────────────────────────────────────────────────────────────────────────────

    pub fn layout(&mut self, viewport: Size, tm: &mut dyn TextMeasure) {
        self.apply_pending();
        self.stats = Stats::default();
        if let Some(r) = self.root {
            self.measure(r, viewport, tm);
            self.arrange(r, Rect::new(0.0, 0.0, viewport.w, viewport.h));
        }
    }

    pub fn measure(&mut self, n: NodeId, avail: Size, tm: &mut dyn TextMeasure) -> Size {
        let l = &self.node(n).layout;
        if !l.measure_dirty && l.avail == Some(avail) {
            return l.desired;
        }
        self.stats.measures += 1;
        let w = self.node(n).widget.clone();
        let s = w.measure(self, n, avail, tm);
        let l = &mut self.node_mut(n).layout;
        l.desired = s;
        l.avail = Some(avail);
        l.measure_dirty = false;
        l.arrange_dirty = true;
        s
    }

    pub fn arrange(&mut self, n: NodeId, rect: Rect) {
        let l = &self.node(n).layout;
        if !l.arrange_dirty && l.rect == rect {
            return;
        }
        self.stats.arranges += 1;
        let l = &mut self.node_mut(n).layout;
        l.rect = rect;
        l.arrange_dirty = false;
        self.render_dirty = true;
        let w = self.node(n).widget.clone();
        w.arrange(self, n, rect);
    }

    pub fn desired(&self, n: NodeId) -> Size {
        self.node(n).layout.desired
    }

    pub fn rect(&self, n: NodeId) -> Rect {
        self.node(n).layout.rect
    }

    // ── paint ───────────────────────────────────────────────────────────────────────────────

    pub fn paint(&mut self) -> DisplayList {
        let mut out = DisplayList::default();
        if let Some(r) = self.root {
            let all = self.node(r).layout.rect;
            self.paint_node(r, all, &mut out);
        }
        self.render_dirty = false;
        out
    }

    fn paint_node(&self, n: NodeId, clip: Rect, out: &mut DisplayList) {
        let node = self.node(n);
        let r = node.layout.rect;
        if !r.intersects(&clip) && r.w > 0.0 {
            return; // culled: fully outside the active clip
        }
        node.widget.paint(self, n, r, out);
        let clips = node.widget.clips();
        let inner = if clips { clip.intersect(&r) } else { clip };
        if clips {
            out.push(Cmd::PushClip(r));
        }
        for &c in &node.children {
            self.paint_node(c, inner, out);
        }
        if clips {
            out.push(Cmd::PopClip);
        }
    }

    // ── input ───────────────────────────────────────────────────────────────────────────────

    pub fn on(
        &mut self,
        n: NodeId,
        kind: EventKind,
        phase: Phase,
        h: impl Fn(&mut EventCx) + 'static,
    ) {
        self.node_mut(n).handlers.push((kind, phase, Rc::new(h)));
    }

    /// Topmost node under `p`, honouring clipping ancestors.
    pub fn hit_test(&self, p: Point) -> Option<NodeId> {
        self.root.and_then(|r| self.hit(r, p))
    }

    fn hit(&self, n: NodeId, p: Point) -> Option<NodeId> {
        let node = self.node(n);
        let inside = node.layout.rect.contains(p);
        if node.widget.clips() && !inside {
            return None;
        }
        for &c in node.children.iter().rev() {
            if let Some(h) = self.hit(c, p) {
                return Some(h);
            }
        }
        inside.then_some(n)
    }

    /// target → root
    pub fn route(&self, target: NodeId) -> Vec<NodeId> {
        let mut out = vec![target];
        let mut cur = self.node(target).parent;
        while let Some(p) = cur {
            out.push(p);
            cur = self.node(p).parent;
        }
        out
    }

    pub fn dispatch(&mut self, ev: Event) {
        match ev {
            Event::PointerMove(p) => {
                let route = self.hit_test(p).map(|t| self.route(t)).unwrap_or_default();
                self.set_hover(route.clone());
                if let Some(&t) = route.first() {
                    self.raise(EventKind::PointerMove, &route, t, p, 0.0, true);
                }
            }
            Event::PointerLeave => self.set_hover(Vec::new()),
            Event::PointerDown(p) => {
                if let Some(t) = self.hit_test(p) {
                    let route = self.route(t);
                    for &n in &route {
                        self.set_state(n, state::PRESSED, true);
                    }
                    self.pressed = route.clone();
                    self.raise(EventKind::PointerDown, &route, t, p, 0.0, true);
                }
            }
            Event::PointerUp(p) => {
                let pressed = std::mem::take(&mut self.pressed);
                for &n in &pressed {
                    if self.is_live(n) {
                        self.set_state(n, state::PRESSED, false);
                    }
                }
                if let Some(t) = self.hit_test(p) {
                    let route = self.route(t);
                    self.raise(EventKind::PointerUp, &route, t, p, 0.0, true);
                    let click: Vec<NodeId> =
                        route.into_iter().filter(|n| pressed.contains(n)).collect();
                    if let Some(&ct) = click.first() {
                        self.raise(EventKind::Click, &click, ct, p, 0.0, false);
                    }
                }
            }
            Event::Wheel { at, dy } => {
                if let Some(t) = self.hit_test(at) {
                    let route = self.route(t);
                    self.raise(EventKind::Wheel, &route, t, at, dy, true);
                }
            }
        }
        self.apply_pending();
    }

    fn set_hover(&mut self, next: Vec<NodeId>) {
        let prev = std::mem::take(&mut self.hover);
        for &n in prev.iter().filter(|n| !next.contains(n)) {
            if self.is_live(n) {
                self.set_state(n, state::POINTER_OVER, false);
            }
        }
        for &n in next.iter().filter(|n| !prev.contains(n)) {
            self.set_state(n, state::POINTER_OVER, true);
        }
        self.hover = next;
    }

    fn raise(
        &mut self,
        kind: EventKind,
        route: &[NodeId],
        target: NodeId,
        pos: Point,
        dy: f32,
        tunnel: bool,
    ) {
        let mut handled = false;
        let tunnel_order: Vec<NodeId> = if tunnel {
            route.iter().rev().copied().collect()
        } else {
            Vec::new()
        };
        let passes = [
            (Phase::Tunnel, tunnel_order),
            (Phase::Bubble, route.to_vec()),
        ];
        for (phase, order) in passes {
            for n in order {
                if handled || !self.is_live(n) {
                    continue;
                }
                let hs: Vec<Handler> = self
                    .node(n)
                    .handlers
                    .iter()
                    .filter(|(k, ph, _)| *k == kind && *ph == phase)
                    .map(|(_, _, h)| h.clone())
                    .collect();
                for h in hs {
                    let mut cx = EventCx {
                        tree: self,
                        kind,
                        phase,
                        target,
                        current: n,
                        pos,
                        wheel_dy: dy,
                        handled,
                    };
                    h(&mut cx);
                    handled = cx.handled;
                }
            }
        }
    }
}
