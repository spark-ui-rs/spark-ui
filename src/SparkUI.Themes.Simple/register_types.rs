//! The type table of this crate: its namespaces, its classes, what it
//! states about itself for markup, its embedded documents and the loader
//! of the documents with a class.

use crate::simple_theme::SimpleTheme;
use spark_ui_base::metadata::{MarkupAssembly, XmlnsDefinition, SPARK_XML_NAMESPACE};
use spark_ui_base::TypeInfo;
use spark_ui_markup_xaml::SparkXamlLoader;

/// The dotted namespaces of the modules of this crate.
const NAMESPACES: &[(&str, &str)] = &[("spark_ui_themes_simple", "SparkUI.Themes.Simple")];

/// What this crate states about itself for markup: its assembly name and
/// the namespace the XML namespace of the framework maps to.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkUI.Themes.Simple",
    crate_name: "spark_ui_themes_simple",
    xmlns_definitions: &[XmlnsDefinition {
        xml_namespace: SPARK_XML_NAMESPACE,
        namespace: "SparkUI.Themes.Simple",
    }],
    xmlns_prefixes: &[],
    metadata: &[],
};

const TYPES: &[&TypeInfo] = &[SimpleTheme::TYPE];

/// Registers the namespaces, the types, the assembly, the embedded
/// documents and the document loader of this crate (and of the crates it is
/// built on). Cheap and idempotent.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        spark_ui_markup_xaml::register_types();
        spark_ui_dialogs::register_types();
        TypeInfo::register_namespaces(NAMESPACES);
        TypeInfo::register_table(TYPES);
        crate::rust_paths::register_rust_paths();
        MarkupAssembly::register_table(&ASSEMBLY);
        crate::assets::register();
        SparkXamlLoader::register_compiled_xaml(ASSEMBLY.name, crate::compiled_xaml::try_load);
    });
}
