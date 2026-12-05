//! Compiles the markup of the crate and embeds its assets
//! (docs/porting/xaml.md, 9.5.13 and 9.6).
//!
//! Everything under `Assets/` is embedded as an asset of the assembly.
//!
//! The compiler reads the types from the type models: the one of this crate,
//! scanned from its sources, and the ones of the crates it is built on, which
//! Cargo hands to this script as `DEP_<CRATE>_XAML_XAMLMETA`. The script links
//! the compiler and no crate for its types. The build also writes the
//! `.xamlmeta` of the crate, with its type model,
//! and Cargo hands the path of the file to the build scripts of the crates
//! that depend on this one (`DEP_SPARK_UI_DIALOGS_XAML_XAMLMETA`): the themes,
//! whose documents name the types of the dialogs.

use spark_ui_build::{Build, TypeSystem};

fn main() {
    Build::from_env()
        .type_system(TypeSystem::Model)
        .embed_assets(&["Assets"])
        .run();
}
