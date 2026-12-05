//! Native spark-ui controls for the source SparkDock docking engine.
pub mod controls;
mod register_types;
pub use register_types::{register_types, ASSEMBLY};

mod contract_metadata;
#[doc(hidden)]
pub use contract_metadata::{
    ConfirmationRequestCollectionMetadata, DialogRequestCollectionMetadata, ICommandMetadata,
    IDockBusyServiceMetadata, IDockConfirmationServiceMetadata, IDockDialogServiceMetadata,
    IDockGlobalBusyServiceMetadata, IDockGlobalConfirmationServiceMetadata,
    IDockGlobalDialogServiceMetadata, IVisualTreeLifecycleMetadata,
};

mod request_items;

mod request_metadata;
#[doc(hidden)]
pub use request_metadata::{ConfirmationRequestMetadata, DialogRequestMetadata};

#[doc(hidden)]
pub use contract_metadata::IHostOverlayServicesMetadata;

#[doc(hidden)]
pub use sparkdock_settings::DockOperationMetadata;

#[cfg(test)]
mod enum_metadata_tests;

pub mod behaviors;

mod automation;
pub mod model_projection;

mod internal;
pub mod mutable_items_list;
#[cfg(test)]
mod root_control_tests;

pub mod contract;

#[cfg(test)]
mod dock_target_tests;

pub mod mdi;

/// Reexports needed by original managed model composition macros.
#[doc(hidden)]
pub mod __private {
    pub use spark_ui_system::{component_model::INotifyPropertyChanged, events::Event};
    pub use sparkdock_controls_recycling::IControlRecyclingIdProvider;
    pub use sparkdock_model::{core::*, BoxedValue};
}

#[doc(hidden)]
pub use sparkdock_model_ui::IDockItemContainerMetadataDescriptor;

#[cfg(test)]
mod drag_preview_tests;

#[doc(hidden)]
pub use sparkdock_model_ui::IDockableMetadata;

/// Original docking value converters.
pub mod converters;

#[cfg(test)]
mod converter_tests;

#[cfg(test)]
mod selector_tests;
pub mod selectors;

pub mod command_bars;
mod read_only_items;

mod model_items;

#[doc(hidden)]
pub use sparkdock_model_ui::IDockMetadata;

#[doc(hidden)]
pub use sparkdock_model_ui::IDocumentDockMetadata;

#[doc(hidden)]
pub use sparkdock_model_ui::IToolDockMetadata;

#[doc(hidden)]
pub use sparkdock_model_ui::IDockCapabilityPolicyMetadata;

#[doc(hidden)]
pub use sparkdock_model_ui::DockCapabilityPolicyMetadata;

#[doc(hidden)]
pub use sparkdock_model_ui::DockCapabilityOverridesMetadata;

#[doc(hidden)]
pub use sparkdock_model_ui::DockableListMetadata;

mod dock_model_registration;

#[cfg(test)]
mod dock_model_metadata_tests;

#[cfg(test)]
mod capability_converter_tests;

#[doc(hidden)]
pub use sparkdock_model_ui::IRootDockMetadata;

#[doc(hidden)]
pub use sparkdock_model_ui::{FactoryExtensionsMetadata, IFactoryMetadata};

/// Original docking diagnostic events.
pub mod diagnostics;

mod services;

#[cfg(test)]
mod host_control_integration_tests;

/// Original native UI commands.
pub mod commands;

#[cfg(test)]
mod theme_converter_tests;

mod dock_dock_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IDockDockMetadata;

mod proportional_dock_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IProportionalDockMetadata;

mod grid_dock_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IGridDockMetadata;

mod stack_dock_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IStackDockMetadata;

mod wrap_dock_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IWrapDockMetadata;

mod uniform_grid_dock_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IUniformGridDockMetadata;

mod split_view_dock_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::ISplitViewDockMetadata;

mod document_content_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IDocumentContentMetadata;

mod tool_content_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IToolContentMetadata;

mod global_target_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IGlobalTargetMetadata;

#[cfg(test)]
mod layout_converter_tests;

#[cfg(test)]
mod content_contract_metadata_tests;

/// Original docking theme configuration contracts.
pub mod themes;

#[doc(hidden)]
pub use sparkdock_model_ui::IDockWindowMetadata;

mod splitter_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::ISplitterMetadata;

mod proportional_dock_splitter_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IProportionalDockSplitterMetadata;

mod grid_dock_splitter_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IGridDockSplitterMetadata;

#[doc(hidden)]
pub use sparkdock_model_ui::IDocumentTemplateMetadata;

mod document_dock_content_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IDocumentDockContentMetadata;

mod tool_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IToolMetadata;

mod document_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::IDocumentMetadata;

mod local_target_metadata;
#[doc(hidden)]
pub use sparkdock_model_ui::ILocalTargetMetadata;
