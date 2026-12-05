//! Theme assembly and compiled markup registration.
use crate::DockSimpleTheme;
use spark_ui_base::metadata::{MarkupAssembly, XmlnsDefinition, SPARK_XML_NAMESPACE};
use spark_ui_base::TypeInfo;
const NAMESPACES: &[(&str, &str)] = &[(
    "sparkdock_ui_themes_simple::dock_simple_theme",
    "SparkDock.UI.Themes.Simple",
)];
/// Source theme assembly identity and default framework XML namespace.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.UI.Themes.Simple",
    crate_name: "sparkdock_ui_themes_simple",
    xmlns_definitions: &[XmlnsDefinition {
        xml_namespace: SPARK_XML_NAMESPACE,
        namespace: "SparkDock.UI.Themes.Simple",
    }],
    xmlns_prefixes: &[],
    metadata: &[],
};
spark_ui_base::spark_rust_paths! {classes:[crate::DockSimpleTheme],types:[],contracts:[],generics:[],generic_contracts:[]}
/// Registers native docking types, this theme and its compiled resources.
pub fn register_types() {
    spark_ui_markup_xaml::register_types();
    sparkdock_ui::register_types();
    TypeInfo::register_namespaces(NAMESPACES);
    TypeInfo::register_table(&[DockSimpleTheme::TYPE]);
    register_rust_paths();
    MarkupAssembly::register_table(&ASSEMBLY);
    crate::compiled_markup::register();
}
