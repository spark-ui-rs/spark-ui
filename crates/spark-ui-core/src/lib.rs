//! `spark-ui-core` — the headless, renderer-agnostic core of spark-ui.
//!
//! Layers (one direction only):
//! - [`reactive`] — fine-grained signals / memos / effects (single-threaded, wasm-friendly).
//! - [`tree`] — arena element tree + Avalonia-style property store
//!   (local > style > inherited > default), measure/arrange with dirty flags, routed events.
//! - [`widgets`] — a handful of primitives built only on `tree`.
//! - [`paint`] — the display list the tree emits; a backend (vello, tests) consumes it.
//!
//! The core never names a renderer, a window system or a font stack: text measuring
//! goes through [`text::TextMeasure`], output through [`paint::DisplayList`].

pub mod geom;
pub mod paint;
pub mod reactive;
pub mod text;
pub mod tree;
pub mod widgets;
