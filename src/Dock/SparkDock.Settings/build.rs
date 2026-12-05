//! Exports the original settings library metadata.
fn main() {
    spark_ui_build_scan::export::Export::from_env().run();
}
