//! **spark-ui** — a small, fine-grained reactive GUI framework for Rust.
//!
//! This facade re-exports the headless core and, behind features, the backends:
//! - `vello` — [`vello`] renderer + parley text ([`spark_ui_vello`]).
//! - `desktop` (default) — the winit host ([`desktop::run`]).

pub use spark_ui_core::*;

#[cfg(feature = "vello")]
pub use spark_ui_vello as vello;

#[cfg(feature = "desktop")]
pub use spark_ui_winit as desktop;
