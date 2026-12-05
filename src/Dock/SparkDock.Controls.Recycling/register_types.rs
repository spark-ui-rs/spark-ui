use crate::{ControlRecycling, ControlRecyclingDataTemplate};
use spark_ui_base::metadata::{MarkupAssembly, XmlnsDefinition, SPARK_XML_NAMESPACE};
use spark_ui_base::{StaticType, TypeInfo};
const NAMESPACES: &[(&str, &str)] =
    &[("sparkdock_controls_recycling", "SparkUI.Controls.Recycling")];
/// The native library identity and source framework namespace mapping.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.Controls.Recycling",
    crate_name: "sparkdock_controls_recycling",
    xmlns_definitions: &[XmlnsDefinition {
        xml_namespace: SPARK_XML_NAMESPACE,
        namespace: "SparkUI.Controls.Recycling",
    }],
    xmlns_prefixes: &[],
    metadata: &[],
};
spark_ui_base::spark_rust_paths! {classes:[crate::ControlRecycling,crate::ControlRecyclingDataTemplate],types:[],contracts:[],generics:[],generic_contracts:[]}
/// Registers native recycling classes and their metadata with the shared framework.
pub fn register_types() {
    spark_ui_controls::register_types();
    sparkdock_controls_recycling_model_ui::register_types();
    sparkdock_runtime::register_value_type::<spark_ui_base::Ref<spark_ui_controls::Control>>();
    TypeInfo::register_namespaces(NAMESPACES);
    TypeInfo::register_table(&[
        <ControlRecycling as StaticType>::TYPE,
        <ControlRecyclingDataTemplate as StaticType>::TYPE,
    ]);
    register_rust_paths();
    MarkupAssembly::register_table(&ASSEMBLY);
}
