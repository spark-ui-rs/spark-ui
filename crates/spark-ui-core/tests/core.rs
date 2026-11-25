//! Headless behaviour of the core: properties, invalidation, layout, events, keyed lists.

use spark_ui_core::geom::{Color, Insets, Point, Rect, Size};
use spark_ui_core::paint::Cmd;
use spark_ui_core::reactive::{signal, Signal};
use spark_ui_core::text::MonoMeasure;
use spark_ui_core::tree::{state, Event, EventKind, NodeId, Phase, Tree};
use spark_ui_core::widgets::*;
use std::cell::RefCell;
use std::rc::Rc;

const VIEW: Size = Size::new(200.0, 100.0);
const LOOK: ButtonLook = ButtonLook {
    rest: Color::hex(0x111111),
    hover: Color::hex(0x222222),
    pressed: Color::hex(0x333333),
    ink: Color::hex(0xeeeeee),
};

fn frame(t: &mut Tree) {
    t.layout(VIEW, &mut MonoMeasure);
}

#[test]
fn local_beats_style_beats_inherited_beats_default() {
    let mut t = Tree::new();
    let parent = t.el(Border).set(&FOREGROUND, Color::hex(0x00ff00)).id();
    let child = t.el(Text).id();
    t.append(parent, child);

    assert_eq!(t.get(child, &FOREGROUND), Color::hex(0x00ff00), "inherited");
    assert_eq!(
        t.get(child, &CORNER_RADIUS),
        0.0,
        "non-inherited falls to default"
    );

    t.add_style(child, 0, &FOREGROUND, Color::hex(0x0000ff));
    assert_eq!(
        t.get(child, &FOREGROUND),
        Color::hex(0x0000ff),
        "style beats inherited"
    );

    t.set(child, &FOREGROUND, Color::hex(0xff0000));
    assert_eq!(
        t.get(child, &FOREGROUND),
        Color::hex(0xff0000),
        "local beats style"
    );

    t.clear(child, &FOREGROUND);
    assert_eq!(
        t.get(child, &FOREGROUND),
        Color::hex(0x0000ff),
        "clearing local reveals style"
    );
}

#[test]
fn render_only_change_does_no_layout_work() {
    let mut t = Tree::new();
    let root = t
        .el(Border)
        .set(&PADDING, Insets::all(4.0))
        .child(|t| label(t, "hello"))
        .id();
    t.set_root(root);
    frame(&mut t);
    assert!(t.stats.measures > 0);

    t.set(root, &BACKGROUND, Color::hex(0x123456));
    assert!(t.needs_frame());
    frame(&mut t);
    assert_eq!(t.stats.measures, 0, "background is RENDER-only");
    assert_eq!(t.stats.arranges, 0);
}

#[test]
fn text_change_remeasures_only_its_ancestor_path() {
    let mut t = Tree::new();
    let msg = signal(String::from("a"));
    let root = t
        .el(Stack)
        .child(|t| label(t, "static 1"))
        .child(|t| label(t, "static 2"))
        .child(move |t| dyn_label(t, move || msg.get()))
        .id();
    t.set_root(root);
    frame(&mut t);

    msg.set("changed".into());
    frame(&mut t);
    // root + the bound label; the two static siblings are clean with an unchanged constraint.
    assert_eq!(t.stats.measures, 2);
}

#[test]
fn setting_an_equal_value_invalidates_nothing() {
    let mut t = Tree::new();
    let root = t.el(Text).set(&TEXT, "same".into()).id();
    t.set_root(root);
    frame(&mut t);
    t.paint();
    t.set(root, &TEXT, "same".into());
    assert!(!t.needs_frame());
}

#[test]
fn stack_gives_leftover_to_growers_and_scroll_gets_a_finite_viewport() {
    let mut t = Tree::new();
    let header = t.el(Text).set(&TEXT, "head".into()).id(); // 13px * 1.25 = 16.25 tall
    let body = scroll(&mut t, |t| {
        let s = t.create(Stack);
        for i in 0..20 {
            let l = label(t, format!("line {i}"));
            t.append(s, l);
        }
        s
    });
    t.set(body, &GROW, true);
    let root = t.el(Stack).id();
    t.append(root, header);
    t.append(root, body);
    t.set_root(root);
    frame(&mut t);

    assert_eq!(t.rect(header).h, 16.25);
    assert_eq!(t.rect(body), Rect::new(0.0, 16.25, 200.0, 100.0 - 16.25));
    // Only the visible lines are painted (culling inside the clip).
    let painted = t.paint().texts().len();
    assert!(painted < 20, "painted {painted} of 20 — culling failed");
}

#[test]
fn wheel_scrolls_and_clamps() {
    let mut t = Tree::new();
    let body = scroll(&mut t, |t| {
        let s = t.create(Stack);
        for i in 0..20 {
            let l = label(t, format!("line {i}"));
            t.append(s, l);
        }
        s
    });
    t.set_root(body);
    frame(&mut t);

    t.dispatch(Event::Wheel {
        at: Point::new(5.0, 5.0),
        dy: 30.0,
    });
    frame(&mut t);
    assert_eq!(t.get(body, &SCROLL_OFFSET), 30.0);

    t.dispatch(Event::Wheel {
        at: Point::new(5.0, 5.0),
        dy: 10_000.0,
    });
    frame(&mut t);
    let content = 20.0 * 16.25;
    assert_eq!(t.get(body, &SCROLL_OFFSET), content - VIEW.h);
}

#[test]
fn routed_events_tunnel_then_bubble_and_stop_when_handled() {
    let mut t = Tree::new();
    let log: Rc<RefCell<Vec<String>>> = Rc::default();
    let leaf = t.el(Text).set(&TEXT, "x".into()).id();
    let mid = t.el(Border).id();
    let root = t.el(Border).id();
    t.append(mid, leaf);
    t.append(root, mid);
    t.set_root(root);
    for (n, name) in [(root, "root"), (mid, "mid"), (leaf, "leaf")] {
        for ph in [Phase::Tunnel, Phase::Bubble] {
            let log = log.clone();
            t.on(n, EventKind::PointerDown, ph, move |cx| {
                log.borrow_mut().push(format!("{name}:{:?}", cx.phase));
                if name == "mid" && cx.phase == Phase::Bubble {
                    cx.handled = true;
                }
            });
        }
    }
    frame(&mut t);
    t.dispatch(Event::PointerDown(Point::new(1.0, 1.0)));
    assert_eq!(
        *log.borrow(),
        [
            "root:Tunnel",
            "mid:Tunnel",
            "leaf:Tunnel",
            "leaf:Bubble",
            "mid:Bubble"
        ]
    );
}

fn bg_of(t: &mut Tree, n: NodeId) -> Color {
    t.get(n, &BACKGROUND)
}

#[test]
fn button_states_drive_styles_and_click_fires_once() {
    let mut t = Tree::new();
    let clicks = signal(0);
    let b = button(&mut t, "Send", LOOK, move || clicks.update(|c| *c += 1));
    t.set_root(b);
    frame(&mut t);
    let inside = Point::new(3.0, 3.0);

    assert_eq!(bg_of(&mut t, b), LOOK.rest);
    t.dispatch(Event::PointerMove(inside));
    assert_eq!(bg_of(&mut t, b), LOOK.hover);
    t.dispatch(Event::PointerDown(inside));
    assert_ne!(t.state(b) & state::PRESSED, 0);
    assert_eq!(
        bg_of(&mut t, b),
        LOOK.pressed,
        "later rule wins while both states hold"
    );
    t.dispatch(Event::PointerUp(inside));
    assert_eq!(bg_of(&mut t, b), LOOK.hover);
    assert_eq!(clicks.get(), 1);

    // Press inside, release outside → no click.
    t.dispatch(Event::PointerDown(inside));
    t.dispatch(Event::PointerUp(Point::new(500.0, 500.0)));
    assert_eq!(clicks.get(), 1);

    t.dispatch(Event::PointerLeave);
    assert_eq!(bg_of(&mut t, b), LOOK.rest);
}

#[derive(Clone)]
struct Msg {
    id: u32,
    body: String,
}

fn transcript(t: &mut Tree, msgs: Signal<Vec<Msg>>) -> NodeId {
    t.el(Stack)
        .keyed(
            move || msgs.get(),
            |m: &Msg| m.id,
            |t, m| label(t, m.body.clone()),
        )
        .id()
}

#[test]
fn keyed_children_reuse_nodes_and_free_removed_ones() {
    let mut t = Tree::new();
    let msgs = signal(vec![
        Msg {
            id: 1,
            body: "one".into(),
        },
        Msg {
            id: 2,
            body: "two".into(),
        },
    ]);
    let list = transcript(&mut t, msgs);
    t.set_root(list);
    frame(&mut t);
    let before = t.children(list).to_vec();
    let live = t.live_count();

    msgs.update(|v| {
        v.push(Msg {
            id: 3,
            body: "three".into(),
        })
    });
    frame(&mut t);
    let after = t.children(list).to_vec();
    assert_eq!(
        &after[..2],
        &before[..],
        "existing rows keep their node ids"
    );
    assert_eq!(t.live_count(), live + 1);
    // Appending one row measures: the list + the new row only.
    assert_eq!(t.stats.measures, 2);

    msgs.update(|v| v.retain(|m| m.id != 1));
    frame(&mut t);
    assert!(!t.is_live(before[0]), "removed row is freed");
    assert_eq!(t.paint().texts(), ["two", "three"]);

    msgs.update(|v| v.reverse());
    frame(&mut t);
    assert_eq!(
        t.paint().texts(),
        ["three", "two"],
        "reorder moves, no rebuild"
    );
    assert_eq!(t.live_count(), live);
}

#[test]
fn removing_a_node_disposes_its_bindings() {
    let mut t = Tree::new();
    let s = signal(String::from("a"));
    let root = t.el(Stack).id();
    let l = dyn_label(&mut t, move || s.get());
    t.append(root, l);
    t.set_root(root);
    frame(&mut t);
    t.remove(l);
    let runs = spark_ui_core::reactive::effect_runs();
    s.set("b".into());
    assert_eq!(
        spark_ui_core::reactive::effect_runs(),
        runs,
        "binding died with its node"
    );
}

#[test]
fn display_list_has_clip_pairs_and_rounded_fills() {
    let mut t = Tree::new();
    let root = t
        .el(Border)
        .set(&BACKGROUND, Color::hex(0x202020))
        .set(&CORNER_RADIUS, 6.0)
        .child(|t| scroll(t, |t| label(t, "x")))
        .id();
    t.set_root(root);
    frame(&mut t);
    let dl = t.paint();
    assert!(matches!(dl.cmds[0], Cmd::FillRect { radius, .. } if radius == 6.0));
    let push = dl
        .cmds
        .iter()
        .filter(|c| matches!(c, Cmd::PushClip(_)))
        .count();
    let pop = dl.cmds.iter().filter(|c| matches!(c, Cmd::PopClip)).count();
    assert_eq!((push, pop), (1, 1));
}
