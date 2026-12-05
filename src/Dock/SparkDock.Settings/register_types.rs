//! Original settings assembly identity and shared native metadata registration.
use crate::*;
use spark_ui_base::metadata::{
    MarkupAssembly, MarkupType, MarkupTyped, XmlnsDefinition, SPARK_XML_NAMESPACE,
};
use spark_ui_base::{StaticType, TypeInfo};
const NAMESPACES: &[(&str, &str)] = &[("sparkdock_settings", "SparkDock.Settings")];
/// Original framework XML namespace mapping for the native settings assembly.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.Settings",
    crate_name: "sparkdock_settings",
    xmlns_definitions: &[XmlnsDefinition {
        xml_namespace: SPARK_XML_NAMESPACE,
        namespace: "SparkDock.Settings",
    }],
    xmlns_prefixes: &[],
    metadata: &[],
};
spark_ui_base::spark_rust_paths! {classes:[crate::DockProperties],types:[crate::DockSettings,crate::DockSettingsOptions,crate::DockFloatingWindowOwnerPolicy,crate::DockGlobalDockingPreset,crate::DockCommandBarMergingScope,crate::WindowDragDockScope],contracts:[],generics:[],generic_contracts:[]}
/// Registers original settings/property metadata without initializing an application.
pub fn register_types() {
    sparkdock_model_ui::register_types();
    spark_ui_controls::register_types();
    TypeInfo::register_namespaces(NAMESPACES);
    TypeInfo::register_table(&[<DockProperties as StaticType>::TYPE]);
    register_rust_paths();
    MarkupType::register_table(&[
        DockSettings::MARKUP,
        DockSettingsOptions::MARKUP,
        DockFloatingWindowOwnerPolicy::MARKUP,
        DockGlobalDockingPreset::MARKUP,
        DockCommandBarMergingScope::MARKUP,
        WindowDragDockScope::MARKUP,
    ]);
    MarkupAssembly::register_table(&ASSEMBLY);
}
