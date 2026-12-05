//! Exports this library's class metadata to dependent compiled markup builds.
fn main() {
    spark_ui_build_scan::export::Export::from_env().run();
}
