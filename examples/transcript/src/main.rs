//! A chat-style transcript built only from spark-ui primitives.
//!
//! `cargo run -p transcript`                    — open a window (layout counters in the title).
//! `cargo run -p transcript -- --snapshot DIR`  — render a scripted session to PNGs, print timings.

use spark_ui::desktop::{self, Config};
use spark_ui::geom::{Color, Insets, Point, Size};
use spark_ui::reactive::{batch, memo, signal, Signal};
use spark_ui::tree::{state, Event, NodeId, Tree};
use spark_ui::vello::{self as backend, vello::Scene, Headless, TextEngine};
use spark_ui::widgets::*;

const BG: Color = Color::hex(0x0b1220);
const SURFACE: Color = Color::hex(0x131c2e);
const BAR: Color = Color::hex(0x1a2133);
const ACCENT: Color = Color::hex(0x5b7bb4);
const INK: Color = Color::hex(0xf2f4f8);

const BUTTON: ButtonLook = ButtonLook {
    rest: Color::hex(0x2a3350),
    hover: Color::hex(0x364266),
    pressed: ACCENT,
    ink: INK,
};

#[derive(Clone)]
struct Msg {
    id: u32,
    body: String,
}

const LINES: [&str; 4] = [
    "Opened src/main.rs — 412 lines.",
    "Only the parts of the tree a signal touches are measured again; everything else keeps its layout.",
    "ok",
    "Rows are keyed: appending, removing or reordering moves nodes instead of rebuilding them.",
];

fn build(t: &mut Tree) -> NodeId {
    let msgs: Signal<Vec<Msg>> = signal(Vec::new());
    let next = signal(0u32);
    let big = signal(false);
    let count = memo(move || msgs.with(Vec::len));

    let push = move |n: usize| {
        batch(|| {
            for _ in 0..n {
                let id = next.get_untracked();
                next.set(id + 1);
                msgs.update(|v| {
                    v.push(Msg {
                        id,
                        body: format!("#{id}  {}", LINES[id as usize % LINES.len()]),
                    })
                });
            }
        })
    };

    let root = t
        .el(Stack)
        .set(&BACKGROUND, BG)
        .set(&FOREGROUND, INK)
        // Inherited: flipping it re-measures every text below, nothing else.
        .bind(&FONT_SIZE, move || if big.get() { 16.0 } else { 13.0 })
        .child(|t| {
            t.el(Border)
                .set(&BACKGROUND, BAR)
                .set(&PADDING, Insets::xy(12.0, 8.0))
                .child(|t| {
                    t.el(Stack)
                        .set(&HORIZONTAL, true)
                        .set(&SPACING, 16.0)
                        .child(|t| label(t, "spark-ui · transcript"))
                        .child(|t| {
                            t.el(Text)
                                .set(&FOREGROUND, INK.with_alpha(128))
                                .bind(&TEXT, move || format!("{} messages", count.get()))
                                .id()
                        })
                        .id()
                })
                .id()
        })
        .child(|t| {
            let s = scroll(t, |t| {
                t.el(Border)
                    .set(&PADDING, Insets::all(12.0))
                    .child(move |t| {
                        t.el(Stack)
                            .set(&SPACING, 6.0)
                            .keyed(
                                move || msgs.get(),
                                |m: &Msg| m.id,
                                |t, m| {
                                    t.el(Border)
                                        .set(&BACKGROUND, SURFACE)
                                        .set(&CORNER_RADIUS, 4.0)
                                        .set(&PADDING, Insets::xy(10.0, 8.0))
                                        .style(state::POINTER_OVER, &BORDER_COLOR, ACCENT)
                                        .child(|t| label(t, m.body.clone()))
                                        .id()
                                },
                            )
                            .id()
                    })
                    .id()
            });
            t.set(s, &GROW, true);
            t.set(s, &STICK_TO_END, true);
            s
        })
        .child(|t| {
            t.el(Border)
                .set(&BACKGROUND, BAR)
                .set(&PADDING, Insets::xy(12.0, 8.0))
                .child(move |t| {
                    t.el(Stack)
                        .set(&HORIZONTAL, true)
                        .set(&SPACING, 8.0)
                        .child(move |t| button(t, "Add message", BUTTON, move || push(1)))
                        .child(move |t| button(t, "Add 1000", BUTTON, move || push(1000)))
                        .child(move |t| {
                            button(t, "Remove first", BUTTON, move || {
                                msgs.update(|v| {
                                    if !v.is_empty() {
                                        v.remove(0);
                                    }
                                })
                            })
                        })
                        .child(move |t| button(t, "Clear", BUTTON, move || msgs.set(Vec::new())))
                        .child(move |t| button(t, "Text size", BUTTON, toggle(big)))
                        .id()
                })
                .id()
        })
        .id();
    push(3);
    root
}

// ── scripted snapshots ───────────────────────────────────────────────────────────────────────

type Res<T> = Result<T, Box<dyn std::error::Error>>;

struct Shooter {
    gpu: Headless,
    text: TextEngine,
}

impl Shooter {
    fn shoot(&mut self, tree: &mut Tree, path: &std::path::Path) -> Res<()> {
        const SCALE: f64 = 2.0;
        let logical = Size::new(820.0, 600.0);
        let (w, h) = (
            (logical.w as f64 * SCALE) as u32,
            (logical.h as f64 * SCALE) as u32,
        );

        let t0 = std::time::Instant::now();
        tree.layout(logical, &mut self.text);
        let t_layout = t0.elapsed();
        let stats = tree.stats;
        let dl = tree.paint();
        let mut scene = Scene::new();
        backend::encode(&dl, &mut scene, &mut self.text, SCALE);
        let t_cpu = t0.elapsed();

        let pixels = self.gpu.render_rgba(&scene, BG, w, h)?;
        let file = std::io::BufWriter::new(std::fs::File::create(path)?);
        let mut png = png::Encoder::new(file, w, h);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.write_header()?.write_image_data(&pixels)?;

        println!(
            "{:<22} measures {:>5}  arranges {:>5}  cmds {:>4}  layout {:>7.2} ms  cpu {:>7.2} ms",
            path.file_name().and_then(|s| s.to_str()).unwrap_or("?"),
            stats.measures,
            stats.arranges,
            dl.cmds.len(),
            t_layout.as_secs_f64() * 1e3,
            t_cpu.as_secs_f64() * 1e3,
        );
        Ok(())
    }
}

fn click(t: &mut Tree, n: NodeId) {
    let r = t.rect(n);
    let p = Point::new(r.x + r.w / 2.0, r.y + r.h / 2.0);
    t.dispatch(Event::PointerMove(p));
    t.dispatch(Event::PointerDown(p));
    t.dispatch(Event::PointerUp(p));
}

fn snapshots(dir: &std::path::Path) -> Res<()> {
    std::fs::create_dir_all(dir)?;
    let mut s = Shooter {
        gpu: Headless::new()?,
        text: TextEngine::new(),
    };
    let mut tree = Tree::new();
    let root = build(&mut tree);
    tree.set_root(root);

    s.shoot(&mut tree, &dir.join("1-initial.png"))?;
    // root → [header, scroll, footer]; footer → stack → buttons
    let footer = tree.children(root)[2];
    let buttons = tree.children(tree.children(footer)[0]).to_vec();
    click(&mut tree, buttons[1]);
    s.shoot(&mut tree, &dir.join("2-after-add-1000.png"))?;
    click(&mut tree, buttons[0]);
    s.shoot(&mut tree, &dir.join("3-after-add-1.png"))?;
    let mid = Point::new(400.0, 300.0);
    tree.dispatch(Event::Wheel {
        at: mid,
        dy: -400.0,
    });
    tree.dispatch(Event::PointerMove(mid));
    s.shoot(&mut tree, &dir.join("4-scrolled-hover.png"))?;
    s.shoot(&mut tree, &dir.join("5-idle.png"))?;
    click(&mut tree, buttons[4]);
    s.shoot(&mut tree, &dir.join("6-big-text.png"))?;
    Ok(())
}

fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().collect();
    if let [_, flag, dir] = args.as_slice() {
        if flag == "--snapshot" {
            return snapshots(std::path::Path::new(dir));
        }
    }
    desktop::run(
        Config {
            title: "spark-ui · transcript".into(),
            size: Size::new(820.0, 600.0),
            clear: BG,
            show_stats: true,
        },
        build,
    )
}
