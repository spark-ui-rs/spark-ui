//! Class, namespace and compiled resource registration for this library.
use crate::{ProportionalStackPanel, ProportionalStackPanelSplitter};
use spark_ui_base::metadata::{MarkupAssembly, XmlnsDefinition, SPARK_XML_NAMESPACE};
use spark_ui_base::{StaticType, TypeInfo};
const NAMESPACES: &[(&str, &str)] = &[(
    "sparkdock_controls_proportional_stack_panel",
    "SparkDock.Controls.ProportionalStackPanel",
)];
/// The source library identity and framework XML namespace mapping.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.Controls.ProportionalStackPanel",
    crate_name: "sparkdock_controls_proportional_stack_panel",
    xmlns_definitions: &[XmlnsDefinition {
        xml_namespace: SPARK_XML_NAMESPACE,
        namespace: "SparkDock.Controls.ProportionalStackPanel",
    }],
    xmlns_prefixes: &[],
    metadata: &[("SparkUseCompiledBindingsByDefault", "True")],
};
spark_ui_base::spark_rust_paths! {classes:[crate::ProportionalStackPanel,crate::ProportionalStackPanelSplitter],types:[],contracts:[],generics:[],generic_contracts:[]}
/// Registers the native classes and the library's compiled splitter resource.
pub fn register_types() {
    spark_ui_controls::register_types();
    spark_ui_markup_xaml::register_types();
    TypeInfo::register_namespaces(NAMESPACES);
    TypeInfo::register_table(&[
        <ProportionalStackPanel as StaticType>::TYPE,
        <ProportionalStackPanelSplitter as StaticType>::TYPE,
    ]);
    register_rust_paths();
    MarkupAssembly::register_table(&ASSEMBLY);
    crate::compiled_markup::register();
}
