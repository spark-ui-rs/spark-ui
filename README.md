# spark-ui

A small, fine-grained reactive GUI framework for Rust.

> **Status: pre-alpha.** The API will change. Not yet on crates.io.

- **Fine-grained reactivity.** Signals, memos and effects bind straight to element
  properties, so a change re-lays-out only the nodes it touches, with no virtual-DOM diff.
- **Retained element tree.** An arena of nodes with a property store (local > style > inherited > default).
  Every property declares whether it affects measure, arrange or only render.
- **Measure/arrange layout**, tunnel/bubble routed events, hover/pressed state styles, keyed lists.
- **Headless core.** `spark-ui-core` has **zero dependencies**, builds for `wasm32-unknown-unknown`,
  and emits a plain display list. Renderers and hosts are separate crates.
- **GPU rendering** with [vello](https://github.com/linebender/vello), and text with
  [parley](https://github.com/linebender/parley).

## Crates

| Crate | What it is |
|---|---|
| `spark-ui` | Facade: re-exports the core, plus backends behind features (`vello`, `desktop`) |
| `spark-ui-core` | Signals, tree, properties, layout, events, widgets, display list. No dependencies. |
| `spark-ui-vello` | parley text measuring, display list → `vello::Scene`, headless rendering |
| `spark-ui-winit` | Desktop host: a winit window driving the vello backend |

## Example

```sh
cargo run -p transcript                       # window; layout counters in the title bar
cargo run -p transcript -- --snapshot out/    # scripted session → PNGs + timings
```

```rust
use spark_ui::reactive::signal;
use spark_ui::widgets::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    spark_ui::desktop::run(Default::default(), |t| {
        let clicks = signal(0);
        t.el(Stack)
            .set(&SPACING, 8.0)
            .child(move |t| dyn_label(t, move || format!("clicked {} times", clicks.get())))
            .child(move |t| button(t, "Click", ButtonLook {
                rest: spark_ui::geom::Color::hex(0x2a3350),
                hover: spark_ui::geom::Color::hex(0x364266),
                pressed: spark_ui::geom::Color::hex(0x5b7bb4),
                ink: spark_ui::geom::Color::hex(0xffffff),
            }, move || clicks.update(|c| *c += 1)))
            .id()
    })
}
```

## Roadmap

- Parent-relative layout offsets, a text layout cache, re-hit-testing after layout
- Keyboard input, focus, pointer capture, text input / IME
- Accessibility via [AccessKit](https://github.com/AccessKit/accesskit)
- Web host (WebGPU)

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
