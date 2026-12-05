//! The type table of this crate: its namespace, its classes and what it
//! states about itself for markup, so that XAML names `ComponentHost`
//! (`using:SparkUI.View`), at run time and to the markup compiler.

use crate::ComponentHost;
use spark_ui_base::metadata::MarkupAssembly;
use spark_ui_base::TypeInfo;

/// The dotted namespace of the modules of this crate.
const NAMESPACES: &[(&str, &str)] = &[("spark_ui_view", "SparkUI.View")];

/// What this crate states about itself for markup: its assembly name. It
/// maps no XML namespace; documents name it with `using:SparkUI.View`.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkUI.View",
    crate_name: "spark_ui_view",
    xmlns_definitions: &[],
    xmlns_prefixes: &[],
    metadata: &[],
};

const TYPES: &[&TypeInfo] = &[ComponentHost::TYPE];

/// Registers the types of this crate for markup: XAML then names
/// `ComponentHost` as `using:SparkUI.View` (or
/// `clr-namespace:SparkUI.View;assembly=SparkUI.View`). Cheap and
/// idempotent.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        TypeInfo::register_namespaces(NAMESPACES);
        TypeInfo::register_table(TYPES);
        MarkupAssembly::register_table(&ASSEMBLY);
    });
}
