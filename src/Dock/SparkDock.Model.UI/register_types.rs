//! Original model assembly identity, factory-base and enum/flags registration.
use crate::*;
use spark_ui_base::{
    data::core::ValueTypes,
    metadata::{MarkupAssembly, MarkupType, MarkupTyped},
};
/// Logical identity of the original Dock model assembly.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.Model",
    crate_name: "sparkdock_model_ui",
    xmlns_definitions: &[],
    xmlns_prefixes: &[],
    metadata: &[],
};
/// Registers original model values and factory-base metadata without loading UI controls.
pub fn register_types() {
    spark_ui_base::register_types();
    sparkdock_controls_recycling_model_ui::register_types();
    register_factory_rust_paths();
    crate::model_handles::register();
    crate::control_contract_registration::register();
    crate::local_target_metadata::register();
    crate::global_target_metadata::register();
    crate::host_contract_metadata::register();
    crate::dock_window_host_factory_metadata::register();
    crate::container_metadata::register();
    crate::dockable_metadata::register();
    crate::dock_metadata::register();
    crate::dockable_list_metadata::register();
    ValueTypes::register_nullable::<
        sparkdock_model::collections::ListHandle<
            Option<std::rc::Rc<dyn sparkdock_model::core::IDockable>>,
        >,
    >();

    sparkdock_runtime::register_value_type::<std::rc::Rc<dyn sparkdock_model::core::IDockable>>();
    sparkdock_runtime::register_value_type::<std::rc::Rc<dyn sparkdock_model::core::IDock>>();
    crate::factory_metadata::register();
    crate::factory_locators::register();
    crate::factory_search::register();
    crate::capability_registration::register();
    crate::dock_window_metadata::register();
    crate::core_options_metadata::register();
    ValueTypes::register_nullable::<sparkdock_model::core::DockCapabilityValueSource>();
    ValueTypes::register_nullable::<std::rc::Rc<dyn sparkdock_model::core::IDockable>>();
    ValueTypes::register_nullable::<std::rc::Rc<dyn sparkdock_model::controls::IRootDock>>();
    ValueTypes::register_nullable::<std::rc::Rc<dyn sparkdock_model::core::IDockWindow>>();
    ValueTypes::register_nullable::<std::rc::Rc<dyn sparkdock_model::core::IHostWindow>>();
    crate::event_metadata::register();
    crate::factory_registry_reference::register();
    crate::factory_base_reference::register();
    ValueTypes::register_nullable::<sparkdock_model::core::DockTrackingChangeReason>();
    ValueTypes::register_nullable::<sparkdock_model::core::Alignment>();
    ValueTypes::register_nullable::<sparkdock_model::core::DockCapability>();
    ValueTypes::register_nullable::<sparkdock_model::command_bars::DockCommandBarKind>();
    ValueTypes::register_nullable::<sparkdock_model::command_bars::DockCommandBarMergeMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::DockFloatingWindowHostMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::DockMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::DockOperation>();
    ValueTypes::register_nullable::<sparkdock_model::core::DockWindowOwnerMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::DockWindowState>();
    ValueTypes::register_nullable::<sparkdock_model::core::DockingWindowState>();
    ValueTypes::register_nullable::<sparkdock_model::core::DocumentCloseButtonShowMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::DocumentLayoutMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::DocumentTabLayout>();
    ValueTypes::register_nullable::<sparkdock_model::core::GridResizeDirection>();
    ValueTypes::register_nullable::<sparkdock_model::core::GripMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::MdiWindowState>();
    ValueTypes::register_nullable::<sparkdock_model::core::Orientation>();
    ValueTypes::register_nullable::<sparkdock_model::core::PinnedDockDisplayMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::TrackingMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::SplitViewDisplayMode>();
    ValueTypes::register_nullable::<sparkdock_model::core::SplitViewPanePlacement>();
    ValueTypes::register_display::<sparkdock_model::core::DockingWindowState>();
    spark_ui_base::__spark_compiler_metadata! {
        spark_ui_base::metadata::register_type_rust_paths(&[
            (||std::any::TypeId::of::<sparkdock_model::core::Alignment>(), "::sparkdock_model::core::Alignment"),
            (||std::any::TypeId::of::<sparkdock_model::core::DockCapability>(), "::sparkdock_model::core::DockCapability"),
            (||std::any::TypeId::of::<sparkdock_model::command_bars::DockCommandBarKind>(), "::sparkdock_model::command_bars::DockCommandBarKind"),
            (||std::any::TypeId::of::<sparkdock_model::command_bars::DockCommandBarMergeMode>(), "::sparkdock_model::command_bars::DockCommandBarMergeMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::DockFloatingWindowHostMode>(), "::sparkdock_model::core::DockFloatingWindowHostMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::DockMode>(), "::sparkdock_model::core::DockMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::DockOperation>(), "::sparkdock_model::core::DockOperation"),
            (||std::any::TypeId::of::<sparkdock_model::core::DockWindowOwnerMode>(), "::sparkdock_model::core::DockWindowOwnerMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::DockWindowState>(), "::sparkdock_model::core::DockWindowState"),
            (||std::any::TypeId::of::<sparkdock_model::core::DockingWindowState>(), "::sparkdock_model::core::DockingWindowState"),
            (||std::any::TypeId::of::<sparkdock_model::core::DocumentCloseButtonShowMode>(), "::sparkdock_model::core::DocumentCloseButtonShowMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::DocumentLayoutMode>(), "::sparkdock_model::core::DocumentLayoutMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::DocumentTabLayout>(), "::sparkdock_model::core::DocumentTabLayout"),
            (||std::any::TypeId::of::<sparkdock_model::core::GridResizeDirection>(), "::sparkdock_model::core::GridResizeDirection"),
            (||std::any::TypeId::of::<sparkdock_model::core::GripMode>(), "::sparkdock_model::core::GripMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::MdiWindowState>(), "::sparkdock_model::core::MdiWindowState"),
            (||std::any::TypeId::of::<sparkdock_model::core::Orientation>(), "::sparkdock_model::core::Orientation"),
            (||std::any::TypeId::of::<sparkdock_model::core::PinnedDockDisplayMode>(), "::sparkdock_model::core::PinnedDockDisplayMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::TrackingMode>(), "::sparkdock_model::core::TrackingMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::SplitViewDisplayMode>(), "::sparkdock_model::core::SplitViewDisplayMode"),
            (||std::any::TypeId::of::<sparkdock_model::core::SplitViewPanePlacement>(), "::sparkdock_model::core::SplitViewPanePlacement"),
        ]);
        spark_ui_base::metadata::register_type_rust_paths(&[(|| std::any::TypeId::of::<sparkdock_model::core::DockTrackingChangeReason>(), "::sparkdock_model::core::DockTrackingChangeReason")]);
        spark_ui_base::metadata::register_type_rust_paths(&[(||std::any::TypeId::of::<sparkdock_model::core::DockCapabilityValueSource>(),"::sparkdock_model::core::DockCapabilityValueSource")]);
        MarkupType::register_rust_paths(&[
            (DockCapabilityValueSourceMetadata::MARKUP,"::sparkdock_model_ui::DockCapabilityValueSourceMetadata",false),
            (DockTrackingChangeReasonMetadata::MARKUP, "::sparkdock_model_ui::DockTrackingChangeReasonMetadata", false),
            (AlignmentMetadata::MARKUP, "::sparkdock_model_ui::AlignmentMetadata", false),
            (DockCapabilityMetadata::MARKUP, "::sparkdock_model_ui::DockCapabilityMetadata", false),
            (DockCommandBarKindMetadata::MARKUP, "::sparkdock_model_ui::DockCommandBarKindMetadata", false),
            (DockCommandBarMergeModeMetadata::MARKUP, "::sparkdock_model_ui::DockCommandBarMergeModeMetadata", false),
            (DockFloatingWindowHostModeMetadata::MARKUP, "::sparkdock_model_ui::DockFloatingWindowHostModeMetadata", false),
            (DockModeMetadata::MARKUP, "::sparkdock_model_ui::DockModeMetadata", false),
            (DockOperationMetadata::MARKUP, "::sparkdock_model_ui::DockOperationMetadata", false),
            (DockWindowOwnerModeMetadata::MARKUP, "::sparkdock_model_ui::DockWindowOwnerModeMetadata", false),
            (DockWindowStateMetadata::MARKUP, "::sparkdock_model_ui::DockWindowStateMetadata", false),
            (DockingWindowStateMetadata::MARKUP, "::sparkdock_model_ui::DockingWindowStateMetadata", false),
            (DocumentCloseButtonShowModeMetadata::MARKUP, "::sparkdock_model_ui::DocumentCloseButtonShowModeMetadata", false),
            (DocumentLayoutModeMetadata::MARKUP, "::sparkdock_model_ui::DocumentLayoutModeMetadata", false),
            (DocumentTabLayoutMetadata::MARKUP, "::sparkdock_model_ui::DocumentTabLayoutMetadata", false),
            (GridResizeDirectionMetadata::MARKUP, "::sparkdock_model_ui::GridResizeDirectionMetadata", false),
            (GripModeMetadata::MARKUP, "::sparkdock_model_ui::GripModeMetadata", false),
            (MdiWindowStateMetadata::MARKUP, "::sparkdock_model_ui::MdiWindowStateMetadata", false),
            (OrientationMetadata::MARKUP, "::sparkdock_model_ui::OrientationMetadata", false),
            (PinnedDockDisplayModeMetadata::MARKUP, "::sparkdock_model_ui::PinnedDockDisplayModeMetadata", false),
            (TrackingModeMetadata::MARKUP, "::sparkdock_model_ui::TrackingModeMetadata", false),
            (SplitViewDisplayModeMetadata::MARKUP, "::sparkdock_model_ui::SplitViewDisplayModeMetadata", false),
            (SplitViewPanePlacementMetadata::MARKUP, "::sparkdock_model_ui::SplitViewPanePlacementMetadata", false),
        ]);
    }
    MarkupType::register_table(&[
        DockCapabilityValueSourceMetadata::MARKUP,
        DockTrackingChangeReasonMetadata::MARKUP,
        AlignmentMetadata::MARKUP,
        DockCapabilityMetadata::MARKUP,
        DockCommandBarKindMetadata::MARKUP,
        DockCommandBarMergeModeMetadata::MARKUP,
        DockFloatingWindowHostModeMetadata::MARKUP,
        DockModeMetadata::MARKUP,
        DockOperationMetadata::MARKUP,
        DockWindowOwnerModeMetadata::MARKUP,
        DockWindowStateMetadata::MARKUP,
        DockingWindowStateMetadata::MARKUP,
        DocumentCloseButtonShowModeMetadata::MARKUP,
        DocumentLayoutModeMetadata::MARKUP,
        DocumentTabLayoutMetadata::MARKUP,
        GridResizeDirectionMetadata::MARKUP,
        GripModeMetadata::MARKUP,
        MdiWindowStateMetadata::MARKUP,
        OrientationMetadata::MARKUP,
        PinnedDockDisplayModeMetadata::MARKUP,
        TrackingModeMetadata::MARKUP,
        SplitViewDisplayModeMetadata::MARKUP,
        SplitViewPanePlacementMetadata::MARKUP,
    ]);
    MarkupAssembly::register_table(&ASSEMBLY);
}

mod factory_paths {
    spark_ui_base::spark_rust_paths! {classes:[],types:[crate::DockCapabilityResolverMetadata,crate::FactoryExtensionsMetadata,crate::FactoryBaseReference,crate::DockableControlMapReference,crate::DockableObjectMapReference],contracts:[crate::IDockWindowHostFactoryMetadata,crate::IDocumentDockFactoryMetadata,crate::IToolTemplateMetadata,crate::IToolDockContentMetadata,crate::DockWindowListMetadata,crate::IDockDockMetadata,crate::IDocumentContentMetadata,crate::IDocumentDockContentMetadata,crate::IDocumentDockMetadata,crate::IDocumentMetadata,crate::IDocumentTemplateMetadata,crate::IGridDockMetadata,crate::IGridDockSplitterMetadata,crate::IProportionalDockMetadata,crate::IProportionalDockSplitterMetadata,crate::IRootDockMetadata,crate::ISplitViewDockMetadata,crate::ISplitterMetadata,crate::IStackDockMetadata,crate::IToolContentMetadata,crate::IToolDockMetadata,crate::IToolMetadata,crate::IUniformGridDockMetadata,crate::IWrapDockMetadata,crate::IMdiDocumentMetadata,crate::ILocalTargetMetadata,crate::IGlobalTargetMetadata,crate::IDockItemContainerMetadataDescriptor,crate::IHostWindowMetadata,crate::IHostWindowStateMetadata,crate::IDockManagerStateMetadata,crate::IDockableMetadata,crate::IDockMetadata,crate::DockableListMetadata,crate::DockWindowOptionsMetadata,crate::DockCapabilityEvaluationMetadata,crate::IDockWindowMetadata,crate::IDockCapabilityPolicyMetadata,crate::DockCapabilityPolicyMetadata,crate::DockCapabilityOverridesMetadata,crate::IFactoryMetadata,crate::DockControlListMetadata,crate::HostWindowListMetadata],generics:[],generic_contracts:[]}
    pub(super) fn register() {
        register_rust_paths();
    }
}
fn register_factory_rust_paths() {
    factory_paths::register();
}
