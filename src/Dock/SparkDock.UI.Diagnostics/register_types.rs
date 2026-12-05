use spark_ui_base::{
    metadata::{MarkupAssembly, XmlnsDefinition},
    TypeInfo,
};
spark_ui_base::spark_rust_paths! {classes:[crate::controls::RootDockDebug,crate::controls::DockableDebugView,crate::controls::DockDebugView,crate::controls::DockWindowDebugView,crate::controls::RootDockInfoDebugView,crate::controls::DockDockDebugView,crate::controls::GridDockDebugView,crate::controls::GridDockSplitterDebugView,crate::controls::ProportionalDockDebugView,crate::controls::ProportionalDockSplitterDebugView,crate::controls::StackDockDebugView,crate::controls::WrapDockDebugView,crate::controls::UniformGridDockDebugView,crate::controls::DocumentDockDebugView,crate::controls::ToolDockDebugView,crate::controls::DocumentContentDebugView,crate::controls::ToolContentDebugView,crate::controls::DocumentTemplateDebugView,crate::controls::DocumentDockContentDebugView], types:[crate::controls::RootDockDebugExtensions,crate::behaviors::RootDockDebugBehavior,crate::DockDebugOverlayExtensions], contracts:[], generics:[], generic_contracts:[]}

const NAMESPACES: &[(&str, &str)] = &[
    (
        "sparkdock_ui_diagnostics::behaviors",
        "SparkDock.UI.Diagnostics.Behaviors",
    ),
    (
        "sparkdock_ui_diagnostics::controls",
        "SparkDock.UI.Diagnostics.Controls",
    ),
];
/// Original diagnostic assembly identity and XML namespaces.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.UI.Diagnostics",
    crate_name: "sparkdock_ui_diagnostics",
    xmlns_definitions: &[
        XmlnsDefinition {
            xml_namespace: "https://github.com/spark-ui-rs",
            namespace: "SparkDock.UI.Diagnostics",
        },
        XmlnsDefinition {
            xml_namespace: "https://github.com/spark-ui-rs",
            namespace: "SparkDock.UI.Diagnostics.Controls",
        },
    ],
    xmlns_prefixes: &[],
    metadata: &[],
};
/// Registers the original native diagnostics implemented so far.
pub fn register_types() {
    sparkdock_ui::register_types();
    spark_ui_base::data::core::ValueTypes::register_nullable::<spark_ui_base::input::KeyGesture>();
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<spark_ui_base::metadata::MarkupDelegate>,
    >();

    TypeInfo::register_namespaces(NAMESPACES);
    TypeInfo::register_table(&[crate::controls::RootDockDebugExtensions::TYPE]);
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::controls::RootDockDebugExtensions as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);

    crate::behaviors::root_dock_debug_behavior::register_items();
    crate::behaviors::RootDockDebugBehavior::TYPE.ensure_class_init();
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::behaviors::RootDockDebugBehavior as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);

    spark_ui_base::metadata::MarkupAssembly::register_table(&ASSEMBLY);
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::DockDebugOverlayExtensions as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    TypeInfo::register_namespaces(&[(
        "sparkdock_ui_diagnostics::dock_debug_overlay_extensions",
        "SparkDock.UI.Diagnostics",
    )]);
    TypeInfo::register_table(&[crate::DockDebugOverlayExtensions::TYPE]);
    crate::compiled_markup::register();
    TypeInfo::register_table(&[
        crate::controls::RootDockDebug::TYPE,
        crate::controls::DockableDebugView::TYPE,
        crate::controls::DockDebugView::TYPE,
        crate::controls::DockWindowDebugView::TYPE,
        crate::controls::RootDockInfoDebugView::TYPE,
        crate::controls::DockDockDebugView::TYPE,
        crate::controls::GridDockDebugView::TYPE,
        crate::controls::GridDockSplitterDebugView::TYPE,
        crate::controls::ProportionalDockDebugView::TYPE,
        crate::controls::ProportionalDockSplitterDebugView::TYPE,
        crate::controls::StackDockDebugView::TYPE,
        crate::controls::WrapDockDebugView::TYPE,
        crate::controls::UniformGridDockDebugView::TYPE,
        crate::controls::DocumentDockDebugView::TYPE,
        crate::controls::ToolDockDebugView::TYPE,
        crate::controls::DocumentContentDebugView::TYPE,
        crate::controls::ToolContentDebugView::TYPE,
        crate::controls::DocumentTemplateDebugView::TYPE,
        crate::controls::DocumentDockContentDebugView::TYPE,
    ]);
    register_rust_paths();
    TypeInfo::register_namespaces(&[(
        "sparkdock_ui_diagnostics::controls::selection_overlay_adorner",
        "SparkDock.UI.Diagnostics.Controls",
    )]);
    TypeInfo::register_namespaces(&[(
        "sparkdock_ui_diagnostics::controls::debug_overlay_adorner",
        "SparkDock.UI.Diagnostics.Controls",
    )]);
    TypeInfo::register_table(&[
        crate::controls::SelectionOverlayAdorner::TYPE,
        crate::controls::DebugOverlayAdorner::TYPE,
    ]);
}
