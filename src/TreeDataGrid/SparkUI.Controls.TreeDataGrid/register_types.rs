//! The type table of this crate: its namespaces, its classes, what it states about itself for
//! markup, its embedded assets and its compiled markup.

use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::metadata::{MarkupAssembly, XmlnsDefinition, SPARK_XML_NAMESPACE};
use spark_ui_base::{StaticType, TypeInfo};

/// The dotted namespaces of the modules of this crate (the reference's namespaces).
const NAMESPACES: &[(&str, &str)] = &[
    ("spark_ui_controls_treedatagrid", "SparkUI.Controls"),
    (
        "spark_ui_controls_treedatagrid::automation::peers",
        "SparkUI.Automation.Peers",
    ),
    (
        "spark_ui_controls_treedatagrid::converters",
        "SparkUI.Controls.Converters",
    ),
    (
        "spark_ui_controls_treedatagrid::models",
        "SparkUI.Controls.Models.TreeDataGrid",
    ),
    (
        "spark_ui_controls_treedatagrid::presentation",
        "SparkUI.Controls.Presentation",
    ),
    (
        "spark_ui_controls_treedatagrid::primitives",
        "SparkUI.Controls.Primitives",
    ),
    (
        "spark_ui_controls_treedatagrid::selection",
        "SparkUI.Controls.Selection",
    ),
];

/// What this crate states about itself for markup: its assembly name and the namespaces the XML
/// namespace of the framework maps to (the `XmlnsDefinition` attributes of the reference project).
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkUI.Controls.TreeDataGrid",
    crate_name: "spark_ui_controls_treedatagrid",
    xmlns_definitions: &[
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls",
        },
        XmlnsDefinition {
            xml_namespace: SPARK_XML_NAMESPACE,
            namespace: "SparkUI.Controls.Primitives",
        },
    ],
    xmlns_prefixes: &[],
    metadata: &[],
};

macro_rules! types {
    ($($type_:ty),* $(,)?) => {
        &[$(<$type_ as StaticType>::TYPE),*]
    };
}

const TYPES: &[&TypeInfo] = types![
    // SparkUI.Automation.Peers
    crate::automation::peers::TreeDataGridAutomationPeer,
    crate::automation::peers::TreeDataGridCellAutomationPeer,
    crate::automation::peers::TreeDataGridCheckBoxCellAutomationPeer,
    crate::automation::peers::TreeDataGridColumnHeaderAutomationPeer,
    crate::automation::peers::TreeDataGridColumnHeadersPresenterAutomationPeer,
    crate::automation::peers::TreeDataGridRowAutomationPeer,
    // SparkUI.Controls
    crate::TreeDataGrid,
    crate::TreeDataGridBindingProbe,
    // SparkUI.Controls.Primitives
    crate::primitives::TreeDataGridCell,
    crate::primitives::TreeDataGridCellsPresenter,
    crate::primitives::TreeDataGridCheckBoxCell,
    crate::primitives::TreeDataGridColumnHeader,
    crate::primitives::TreeDataGridColumnHeadersPresenter,
    crate::primitives::TreeDataGridExpanderCell,
    crate::primitives::TreeDataGridRow,
    crate::primitives::TreeDataGridRowsPresenter,
    crate::primitives::TreeDataGridTemplateCell,
    crate::primitives::TreeDataGridTextCell,
];

/// Registers the namespaces, the types, the assembly and the compiled markup of this crate (and of
/// the crates it is built on), and with the feature `document-assets` the theme documents as
/// assets. Cheap and idempotent.
pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        spark_ui_markup_xaml::register_types();
        spark_ui_treedatagrid_core::register_types();
        TypeInfo::register_namespaces(NAMESPACES);
        TypeInfo::register_table(TYPES);
        crate::rust_paths::register_rust_paths();
        MarkupAssembly::register_table(&ASSEMBLY);
        crate::markup_types::register();
        ValueTypes::register_global(register_value_types);
        #[cfg(any(test, feature = "document-assets"))]
        crate::assets::register();
        crate::compiled_markup::register();
    });
}

/// What the untyped value conversions must know about the types of this crate: a source handle
/// a view model exposes binds to the nullable `Source` of the control.
fn register_value_types() {
    ValueTypes::register_nullable::<crate::TreeDataGridSourceRef>();
}
