//! Native class and namespace discovery for derived markup views.
use crate::controls::DockReactiveUserControlBase;
use spark_ui_base::metadata::MarkupAssembly;
use spark_ui_base::{StaticType, TypeInfo};
const NAMESPACES: &[(&str, &str)] = &[(
    "sparkdock_model_reactiveui_services_ui::controls",
    "SparkDock.Model.ReactiveUI.Services.UI.Controls",
)];
/// Source library identity for native markup and dependent metadata export.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.Model.ReactiveUI.Services.UI",
    crate_name: "sparkdock_model_reactiveui_services_ui",
    xmlns_definitions: &[],
    xmlns_prefixes: &[],
    metadata: &[],
};
spark_ui_base::spark_rust_paths! {
    classes: [crate::controls::DockReactiveUserControlBase],
    types: [], contracts: [], generics: [], generic_contracts: [],
}

/// Registers the shared framework and this library's immutable type descriptor.
/// Class metadata intentionally exposes no default constructor for the abstract base.
pub fn register_types() {
    spark_ui_reactiveui_controls::register_types();
    TypeInfo::register_namespaces(NAMESPACES);
    TypeInfo::register_table(&[<DockReactiveUserControlBase as StaticType>::TYPE]);
    register_rust_paths();
    MarkupAssembly::register_table(&ASSEMBLY);
}
