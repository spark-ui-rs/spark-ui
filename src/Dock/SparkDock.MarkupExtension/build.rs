//! Exports the original markup extension metadata for independent consumers.
fn main() {
    spark_ui_build_scan::export::Export::from_env().run();
}
