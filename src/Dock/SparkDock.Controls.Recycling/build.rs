//! Exports native class/property/contract metadata for downstream markup.
fn main() {
    spark_ui_build_scan::export::Export::from_env().run();
}
