//! Exports native dependency metadata using the shared scanner.
fn main() {
    spark_ui_build_scan::export::Export::from_env().run();
}
