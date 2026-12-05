//! The type table of this crate: its namespace, its types and what it states about itself for
//! markup (`Properties/AssemblyInfo.cs` of the reference: the `XmlnsDefinition` that maps its
//! namespace into the default XML namespace of the framework).
//!
//! The namespace of every type of the reference is `SparkUI.Xaml.Interactions.Custom` (the
//! namespace of the custom behaviors, which forward these types), whatever folder of the
//! reference it comes from; every module of the crate maps to it.

use crate::SelectingItemsControlBehavior;
use spark_ui_base::metadata::{MarkupAssembly, XmlnsDefinition, SPARK_XML_NAMESPACE};
use spark_ui_base::{StaticType, TypeInfo};

/// The dotted namespace of the modules of this crate.
const NAMESPACES: &[(&str, &str)] = &[(
    "spark_ui_xaml_behaviors_animations",
    "SparkUI.Xaml.Interactions.Custom",
)];

/// What this crate states about itself for markup: its assembly name and its namespace mapped
/// into the default XML namespace (`[assembly: XmlnsDefinition(.., "..Interactions.Custom")]`).
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkUI.Xaml.Behaviors.Animations",
    crate_name: "spark_ui_xaml_behaviors_animations",
    xmlns_definitions: &[XmlnsDefinition {
        xml_namespace: SPARK_XML_NAMESPACE,
        namespace: "SparkUI.Xaml.Interactions.Custom",
    }],
    xmlns_prefixes: &[],
    metadata: &[],
};

/// The types of the object model: the static owner of the `EnableSelectionAnimation` attached
/// property.
const TYPES: &[&TypeInfo] = &[<SelectingItemsControlBehavior as StaticType>::TYPE];

/// Registers the namespace, the types and the assembly of this crate (and of the crates it is
/// built on). Cheap and idempotent.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        spark_ui_controls::register_types();
        TypeInfo::register_namespaces(NAMESPACES);
        TypeInfo::register_table(TYPES);
        crate::rust_paths::register_rust_paths();
        crate::markup_types::register();
        MarkupAssembly::register_table(&ASSEMBLY);
    });
}
