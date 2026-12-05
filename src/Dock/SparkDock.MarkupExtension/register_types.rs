use crate::{LoadExtension, ReferenceExtension};
use spark_ui_base::metadata::{
    MarkupAssembly, MarkupType, MarkupTyped, XmlnsDefinition, SPARK_XML_NAMESPACE,
};
/// Original default-framework XML namespace mapping for this assembly.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.MarkupExtension",
    crate_name: "sparkdock_markup_extension",
    xmlns_definitions: &[XmlnsDefinition {
        xml_namespace: SPARK_XML_NAMESPACE,
        namespace: "SparkUI.MarkupExtension",
    }],
    xmlns_prefixes: &[],
    metadata: &[],
};
spark_ui_base::spark_rust_paths! {classes:[],types:[crate::LoadExtension,crate::ReferenceExtension],contracts:[],generics:[],generic_contracts:[]}
/// Registers both original extensions with the native markup metadata system.
pub fn register_types() {
    spark_ui_markup_xaml::register_types();
    register_rust_paths();
    MarkupType::register_table(&[LoadExtension::MARKUP, ReferenceExtension::MARKUP]);
    MarkupAssembly::register_table(&ASSEMBLY);
}
