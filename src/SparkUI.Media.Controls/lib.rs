//! Ordinary spark-ui composition for leased external textures.
#![forbid(unsafe_code)]
mod renderer_host;
mod texture_presenter;
pub use renderer_host::RendererHost;
pub use texture_presenter::*;
// Shared by runtime registration and the build-time XAML metadata scanner.
const NAMESPACES: &[(&str, &str)] = &[
    ("spark_ui_media", "SparkUI.Media"),
    ("spark_ui_media_controls", "SparkUI.Media.Controls"),
];
const TYPES: &[&spark_ui_base::TypeInfo] = &[TexturePresenter::TYPE, RendererHost::TYPE];
/// Registers the namespaces and the table of types of this crate (and of the crates it is built
/// on). Cheap and idempotent. The table is trimmed as that of every crate of the framework
/// (`TypeInfo::register_table`): a class is known once it is used, and by name where the tables
/// of types are kept.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        spark_ui_controls::register_types();
        spark_ui_base::TypeInfo::register_namespaces(NAMESPACES);
        spark_ui_base::TypeInfo::register_table(TYPES);
    });
}
