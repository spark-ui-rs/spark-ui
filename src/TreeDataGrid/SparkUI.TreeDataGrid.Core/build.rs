//! Exports the type model of the crate for the markup compiler of the crates built on it.

fn main() {
    spark_ui_build_scan::export::Export::from_env().run();
}
