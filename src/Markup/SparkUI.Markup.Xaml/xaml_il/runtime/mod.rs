//! The runtime helpers compiled (and interpreted) markup calls, and the
//! contracts of the runtime context of a document.

mod binding_program;
pub mod compiled;
mod construction;
mod i_spark_xaml_il_control_template_provider;
mod i_spark_xaml_il_parent_stack_provider;
mod i_spark_xaml_il_xml_namespace_info_provider_v1;
mod runtime_list;
mod setter_choice;
mod theme_resources;
mod theme_run_program;
mod theme_styles;
mod theme_units;
mod xaml_il_context;
mod xaml_il_parent_stack_provider_wrapper;
mod xaml_il_runtime_helpers;

pub use i_spark_xaml_il_control_template_provider::ISparkXamlIlControlTemplateProvider;
pub use i_spark_xaml_il_parent_stack_provider::{
    ISparkXamlIlEagerParentStackProvider, ISparkXamlIlParentStackProvider,
};
pub use i_spark_xaml_il_xml_namespace_info_provider_v1::{
    ISparkXamlIlXmlNamespaceInfoProvider, SparkXamlIlXmlNamespaceInfo, XmlNamespaceTypes,
    XmlNamespaces,
};
pub use runtime_list::{RuntimeList, RuntimeListElement};
pub(crate) use xaml_il_parent_stack_provider_wrapper::XamlIlParentStackProviderWrapper;
pub use xaml_il_runtime_helpers::{
    DeferredContent, DeferredContentBuilder, DeferredResult, RuntimePlatformNotRegistered,
    XamlIlRuntimeHelpers,
};
#[cfg(all(feature = "hot-reload", debug_assertions))]
pub use xaml_il_runtime_helpers::{DeferredContentRebase, DeferredContentReloadScope};

pub use xaml_il_context::{
    FrameworkContextServices, IStaticServiceProvider, IXamlIlContextServices,
    SparkXamlIlContextNameScopeField, XamlIlContext, XamlIlContextDefinition, XamlIlContextService,
    XamlStaticProviderScope,
};

#[cfg(test)]
mod compiled_tests;
#[cfg(test)]
mod xaml_il_runtime_helpers_tests;
