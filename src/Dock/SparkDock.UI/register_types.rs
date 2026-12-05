use crate::behaviors::VisualTreeLifecycleBehavior;
use crate::controls::overlays::{
    BusyOverlayControl, ConfirmationDialogControl, ConfirmationOverlayControl,
    DialogOverlayControl, DialogShellControl, OverlayHost, OverlayLayer, OverlayLayerStyleKeys,
};
use crate::controls::{
    DockAdornerWindow, DockTarget, DockTargetBase, GlobalDockTarget, MdiLayoutPanel,
    RootDockControl,
};
use spark_ui_base::metadata::{MarkupAssembly, XmlnsDefinition};
use spark_ui_base::{StaticType, TypeInfo};
const NAMESPACES: &[(&str, &str)] = &[
    ("sparkdock_ui::commands", "SparkDock.UI.Commands"),
    ("sparkdock_ui::mdi", "SparkDock.UI.Mdi"),
    ("sparkdock_ui::controls", "SparkDock.UI.Controls"),
    (
        "sparkdock_ui::controls::overlays",
        "SparkDock.UI.Controls.Overlays",
    ),
    ("sparkdock_ui::behaviors", "SparkDock.UI.Behaviors"),
];
/// Native docking assembly identity.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.UI",
    crate_name: "sparkdock_ui",
    xmlns_definitions: &[
        XmlnsDefinition {
            xml_namespace: "https://github.com/spark-ui-rs",
            namespace: "SparkDock.UI",
        },
        XmlnsDefinition {
            xml_namespace: "https://github.com/spark-ui-rs",
            namespace: "SparkDock.UI.Controls",
        },
        XmlnsDefinition {
            xml_namespace: "https://github.com/spark-ui-rs",
            namespace: "SparkDock.UI.Controls.Overlays",
        },
        XmlnsDefinition {
            xml_namespace: "https://github.com/spark-ui-rs",
            namespace: "SparkDock.UI.Behaviors",
        },
        XmlnsDefinition {
            xml_namespace: "https://github.com/spark-ui-rs",
            namespace: "SparkDock.UI.Converters",
        },
        XmlnsDefinition {
            xml_namespace: "https://github.com/spark-ui-rs",
            namespace: "SparkDock.UI.MarkupExtension",
        },
        XmlnsDefinition {
            xml_namespace: "https://github.com/spark-ui-rs",
            namespace: "SparkDock.UI.Themes",
        },
    ],
    xmlns_prefixes: &[],
    metadata: &[],
};
spark_ui_base::spark_rust_paths! {classes:[crate::controls::DelayedUniformTabPanel,crate::controls::HostWindowTitleBar,crate::controls::PinnedDockHostPanel,crate::controls::PinnedDockControl,crate::controls::DocumentControl,crate::controls::ToolControl,crate::controls::DockableControl,crate::controls::DockControl,crate::controls::HostWindow,crate::controls::ToolChromeControl,crate::controls::ToolPinItemControl,crate::controls::ToolPinnedControl,crate::controls::DocumentTabStrip,crate::controls::DocumentTabStripItem,crate::controls::ToolTabStrip,crate::controls::ToolTabStripItem,crate::controls::ManagedWindowLayer,crate::controls::MdiDocumentControl,crate::controls::MdiDocumentWindow,crate::controls::PinnedDockWindow,crate::controls::DockCommandBarHost,crate::controls::DockSelectorOverlay,crate::controls::DragPreviewControl,crate::controls::DragPreviewWindow,crate::controls::ToolDockControl,crate::controls::SplitViewDockControl,crate::controls::GridDockControl,crate::controls::DocumentDockControl,crate::controls::DockDockControl,crate::controls::StackDockControl,crate::controls::WrapDockControl,crate::controls::UniformGridDockControl,crate::controls::ProportionalDockControl,crate::controls::DocumentContentControl,crate::controls::ToolContentControl,crate::controls::MdiLayoutPanel,crate::controls::DockAdornerWindow,crate::controls::DockTargetBase,crate::controls::DockTarget,crate::controls::GlobalDockTarget,crate::controls::RootDockControl,crate::controls::overlays::OverlayHost,crate::controls::overlays::OverlayLayer,crate::controls::overlays::BusyOverlayControl,crate::controls::overlays::DialogOverlayControl,crate::controls::overlays::ConfirmationOverlayControl,crate::controls::overlays::DialogShellControl,crate::controls::overlays::ConfirmationDialogControl],types:[crate::converters::TitleOrTypeNameConverter,crate::themes::DockDensityStyle,crate::converters::IntLessThanConverter,crate::converters::EitherNotNullConverter,crate::converters::SplitViewPanePlacementConverter,crate::converters::SplitViewDisplayModeConverter,crate::converters::OrientationConverter,crate::converters::DockModeConverter,crate::converters::AlignmentConverter,crate::converters::GripModeConverters,crate::converters::ReferenceEqualsMultiConverter,crate::converters::DocumentLayoutModeMatchConverter,crate::converters::DocumentTabDockConverter,crate::converters::DocumentTabOrientationConverter,crate::converters::IsMaximizedConverter,crate::commands::ScrollViewerLineCommand,crate::commands::ScrollViewerLineDirection,crate::converters::ScrollViewerScrollButtonVisibilityConverter,crate::converters::BorderFillMarginConverter,crate::converters::DockCapabilityConverters,crate::converters::CanRemoveDockableConverter,crate::converters::DocumentCloseButtonVisibilityConverter,crate::converters::ManagedDockableIsToolWindowConverter,crate::converters::ManagedDockableToolDockConverter,crate::controls::ManagedDockWindowDocument,crate::controls::ManagedWindowDock,crate::command_bars::DefaultDockCommandBarAdapter,crate::command_bars::DockCommandBarManager,crate::selectors::DockSelectorItem,crate::selectors::DockSelectorMode,crate::converters::NotNullConverter,crate::controls::ManagedDockableBase,crate::mdi::MdiLayoutEntry,crate::mdi::ClassicMdiLayoutManager,crate::mdi::MdiResizeDirection,crate::behaviors::VisualTreeLifecycleBehavior,crate::controls::overlays::OverlayLayerCollection,crate::controls::overlays::OverlayControlList,crate::controls::overlays::OverlayLayerStyleKeys],contracts:[crate::command_bars::IDockCommandBarAdapter,crate::command_bars::DockCommandBarDefinitionMetadata,crate::command_bars::DockCommandBarItemMetadata,crate::command_bars::IDockCommandBarProviderMetadata,crate::selectors::IDockSelectorService,crate::mdi::IMdiLayoutManager,crate::controls::IDockAdornerWindowFactory,crate::controls::IDockTarget,crate::controls::IDockAdornerHostProvider,crate::controls::overlays::IOverlayLayer,crate::IDockBusyServiceMetadata,crate::IDockGlobalBusyServiceMetadata,crate::IDockDialogServiceMetadata,crate::IDockGlobalDialogServiceMetadata,crate::IDockConfirmationServiceMetadata,crate::IDockGlobalConfirmationServiceMetadata,crate::IVisualTreeLifecycleMetadata,crate::ICommandMetadata,crate::DialogRequestCollectionMetadata,crate::ConfirmationRequestCollectionMetadata,crate::DialogRequestMetadata,crate::ConfirmationRequestMetadata,crate::IHostOverlayServicesMetadata],generics:[],generic_contracts:[]}
/// Registers the native docking class/contract descriptors currently implemented.
pub fn register_types() {
    sparkdock_model_ui::register_types();
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<dyn sparkdock_model::core::IHostWindow>,
    >();
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::TitleOrTypeNameConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::TitleOrTypeNameConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|converter| converter.clone());

    TypeInfo::register_table(&[crate::controls::DelayedUniformTabPanel::TYPE]);
    spark_ui_base::TypeInfo::register_table(&[crate::controls::HostWindowTitleBar::TYPE]);
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::themes::DockDensityStyle as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <crate::converters::IntLessThanConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::data::core::ValueTypes::register_nullable::<crate::themes::DockDensityStyle>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::IntLessThanConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::converters::EitherNotNullConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::EitherNotNullConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IMultiValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::SplitViewPanePlacementConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::SplitViewPanePlacementConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::SplitViewDisplayModeConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::SplitViewDisplayModeConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::converters::OrientationConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::OrientationConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::converters::DockModeConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::DockModeConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::converters::AlignmentConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::AlignmentConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::TypeInfo::register_table(&[crate::controls::PinnedDockHostPanel::TYPE]);
    spark_ui_base::TypeInfo::register_table(&[crate::controls::PinnedDockControl::TYPE]);
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::GripModeConverters as spark_ui_base::metadata::MarkupTyped>::MARKUP,<crate::converters::ReferenceEqualsMultiConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::ReferenceEqualsMultiConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IMultiValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::DocumentLayoutModeMatchConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::DocumentLayoutModeMatchConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::DocumentTabDockConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::DocumentTabDockConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::DocumentTabOrientationConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::DocumentTabOrientationConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::converters::IsMaximizedConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::IsMaximizedConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    use spark_ui_base::{
        data::core::ValueTypes,
        metadata::{MarkupType, MarkupTyped},
    };
    MarkupType::register_table(&[
        crate::commands::ScrollViewerLineCommand::MARKUP,
        crate::commands::ScrollViewerLineDirection::MARKUP,
        crate::converters::ScrollViewerScrollButtonVisibilityConverter::MARKUP,
    ]);
    ValueTypes::register_cast::<
        std::rc::Rc<crate::commands::ScrollViewerLineCommand>,
        std::rc::Rc<dyn spark_ui_base::input::ICommand>,
    >(|c| c.clone());
    ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::ScrollViewerScrollButtonVisibilityConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IMultiValueConverter>,
    >(|c| c.clone());
    spark_ui_base::TypeInfo::register_table(&[
        crate::controls::DocumentControl::TYPE,
        crate::controls::ToolControl::TYPE,
    ]);
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::OwnerIsToolDockConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::OwnerIsToolDockConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::DocumentTabLayoutMatchConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::DocumentTabLayoutMatchConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|c| c.clone());
    spark_ui_base::metadata::MarkupType::register_table(&[<crate::converters::BorderFillMarginConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::BorderFillMarginConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IMultiValueConverter>,
    >(|c| c.clone());
    spark_ui_base::TypeInfo::register_table(&[crate::controls::DockableControl::TYPE]);
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::converters::DockCapabilityConverters as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <crate::converters::CanRemoveDockableConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <crate::converters::DocumentCloseButtonVisibilityConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::CanRemoveDockableConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IMultiValueConverter>,
    >(|c| c.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::DocumentCloseButtonVisibilityConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IMultiValueConverter>,
    >(|c| c.clone());
    crate::dock_model_registration::register();
    crate::controls::register_managed_models();
    crate::selectors::register_types();
    spark_ui_base::metadata::MarkupType::register_table(&[
        <dyn crate::contract::IExternalDockSurface as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    crate::command_bars::register_types();
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::selectors::DockSelectorItem as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <crate::selectors::DockSelectorMode as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::selectors::IDockSelectorService as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::converters::NotNullConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<crate::converters::NotNullConverter>,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::NotNullConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|value| value.clone());

    spark_ui_base::metadata::MarkupType::register_table(&[
        <crate::converters::ManagedDockableIsToolWindowConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <crate::converters::ManagedDockableToolDockConverter as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<crate::converters::ManagedDockableIsToolWindowConverter>,
    >();
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<crate::converters::ManagedDockableToolDockConverter>,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::ManagedDockableIsToolWindowConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|value| value.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::converters::ManagedDockableToolDockConverter>,
        std::rc::Rc<dyn spark_ui_base::data::converters::IValueConverter>,
    >(|value| value.clone());

    spark_ui_controls::register_types();
    sparkdock_settings::register_types();
    sparkdock_controls_deferred_content_control::register_types();
    TypeInfo::register_namespaces(NAMESPACES);
    TypeInfo::register_table(&[
        <crate::controls::DockControl as StaticType>::TYPE,
        <crate::controls::HostWindow as StaticType>::TYPE,
        <crate::controls::ToolChromeControl as StaticType>::TYPE,
        <crate::controls::ToolPinItemControl as StaticType>::TYPE,
        <crate::controls::ToolPinnedControl as StaticType>::TYPE,
        <crate::controls::DocumentTabStrip as StaticType>::TYPE,
        <crate::controls::DocumentTabStripItem as StaticType>::TYPE,
        <crate::controls::ToolTabStrip as StaticType>::TYPE,
        <crate::controls::ToolTabStripItem as StaticType>::TYPE,
        <crate::controls::ManagedWindowLayer as StaticType>::TYPE,
        <crate::controls::MdiDocumentControl as StaticType>::TYPE,
        <crate::controls::MdiDocumentWindow as StaticType>::TYPE,
        <crate::controls::PinnedDockWindow as StaticType>::TYPE,
        <crate::controls::DockCommandBarHost as StaticType>::TYPE,
        <crate::controls::DockSelectorOverlay as StaticType>::TYPE,
        <crate::controls::ToolDockControl as StaticType>::TYPE,
        <crate::controls::SplitViewDockControl as StaticType>::TYPE,
        <crate::controls::GridDockControl as StaticType>::TYPE,
        <crate::controls::DocumentDockControl as StaticType>::TYPE,
        <crate::controls::DockDockControl as StaticType>::TYPE,
        <crate::controls::StackDockControl as StaticType>::TYPE,
        <crate::controls::WrapDockControl as StaticType>::TYPE,
        <crate::controls::UniformGridDockControl as StaticType>::TYPE,
        <crate::controls::ProportionalDockControl as StaticType>::TYPE,
        <crate::controls::DocumentContentControl as StaticType>::TYPE,
        <crate::controls::ToolContentControl as StaticType>::TYPE,
        <RootDockControl as StaticType>::TYPE,
        <MdiLayoutPanel as StaticType>::TYPE,
        <DockTargetBase as StaticType>::TYPE,
        <DockTarget as StaticType>::TYPE,
        <DockAdornerWindow as StaticType>::TYPE,
        <crate::controls::DragPreviewControl as StaticType>::TYPE,
        <crate::controls::DragPreviewWindow as StaticType>::TYPE,
        <GlobalDockTarget as StaticType>::TYPE,
        <VisualTreeLifecycleBehavior as StaticType>::TYPE,
        <OverlayHost as StaticType>::TYPE,
        <OverlayLayer as StaticType>::TYPE,
        <OverlayLayerStyleKeys as StaticType>::TYPE,
        <BusyOverlayControl as StaticType>::TYPE,
        <DialogOverlayControl as StaticType>::TYPE,
        <ConfirmationOverlayControl as StaticType>::TYPE,
        <DialogShellControl as StaticType>::TYPE,
        <ConfirmationDialogControl as StaticType>::TYPE,
    ]);
    register_rust_paths();
    sparkdock_controls_recycling::register_types();
    crate::contract_metadata::register_command_bridge();
    crate::contract_metadata::register_service_handles();
    crate::request_items::register_types();
    crate::mutable_items_list::register_types();
    register_mdi_types();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<dyn crate::controls::ManagedDockableBaseImpl>,
        crate::controls::ManagedDockableBaseReference,
    >(|model| crate::controls::ManagedDockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<dyn crate::controls::ManagedDockableBaseImpl>,
    >();
    spark_ui_base::metadata::MarkupType::register_table(&[
        <dyn crate::IHostOverlayServicesMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::controls::IDockTarget as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <crate::controls::ManagedDockableBase as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <crate::mdi::MdiLayoutEntry as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <crate::mdi::ClassicMdiLayoutManager as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <crate::mdi::MdiResizeDirection as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::mdi::IMdiLayoutManager as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::controls::IDockAdornerWindowFactory as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::controls::IDockAdornerHostProvider as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::DialogRequestMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::ConfirmationRequestMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::IDockBusyServiceMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::IDockGlobalBusyServiceMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::IDockDialogServiceMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::IDockGlobalDialogServiceMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::IDockConfirmationServiceMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::IDockGlobalConfirmationServiceMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::IVisualTreeLifecycleMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::ICommandMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::DialogRequestCollectionMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
        <dyn crate::ConfirmationRequestCollectionMetadata as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    ]);
    spark_ui_base::metadata::MarkupAssembly::register_table(&ASSEMBLY);
}

fn register_mdi_types() {
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<dyn crate::mdi::IMdiLayoutManager>,
    >();
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<crate::mdi::ClassicMdiLayoutManager>,
    >();
    spark_ui_base::data::core::ValueTypes::register_nullable::<crate::mdi::MdiLayoutEntry>();
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<dyn sparkdock_model::controls::IMdiDocument>,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        std::rc::Rc<crate::mdi::ClassicMdiLayoutManager>,
        std::rc::Rc<dyn crate::mdi::IMdiLayoutManager>,
    >(|manager| manager.clone());
}
