//! spark-ui-reactiveui-controls
//!
//! The integration of ReactiveUI (`spark-ui-reactiveui`) with spark-ui, ported from the integration
//! of ReactiveUI with the reference UI framework, together with the matching parts of
//! ReactiveUI.Binding and ReactiveUI.Primitives:
//!
//! - the scheduler of the user-interface thread, [`SparkScheduler`], which the application sets as
//!   `RxSchedulers::main_thread_scheduler` (the dispatcher is the schedule of its thread, and of
//!   its jobs, for the tasks and the reactive libraries; the deprecated
//!   `SparkScheduler::install_on_ui_thread` installed its synchronization context);
//! - the property observation of spark-ui objects ([`SparkObjectObservableForProperty`]), the
//!   command binding of spark-ui controls ([`SparkCreatesCommandBinding`], with
//!   [`ReactiveCommandAdapter`], a command of ReactiveUI as a command of spark-ui) and the view
//!   thread invoker ([`SparkViewThreadInvoker`]), which [`SparkBindingModule`] (or
//!   [`register_binding_integration`]) registers;
//! - the activation of the views of spark-ui ([`SparkActivationForViewFetcher`]);
//! - the properties of spark-ui objects as signals ([`SparkObjectReactiveExtensions`]);
//! - property paths through the properties of spark-ui objects ([`spark_property`],
//!   [`spark_prop!`]) and the lookup of the spark-ui object behind an untyped object of ReactiveUI
//!   ([`SparkObjectHandles`]);
//! - the reactive views, the view hosts, the data-template hook, suspension and `use_reactive_ui`
//!   on the application builder.

mod reactive_command_adapter;
mod spark_activation_for_view_fetcher;
mod spark_binding_builder_extensions;
mod spark_binding_module;
mod spark_creates_command_binding;
mod spark_object_handles;
mod spark_object_observable_for_property;
mod spark_object_reactive_extensions;
mod spark_property_path;
mod spark_property_subscription;
mod spark_scheduler;
mod spark_view_thread_invoker;

pub use reactive_command_adapter::{
    boxed_parameter, parameter_as_any, ReactiveCommandAdapter, ReactiveCommandParameter,
};
pub use spark_activation_for_view_fetcher::SparkActivationForViewFetcher;
pub use spark_binding_builder_extensions::{
    SparkAppBuilderExtensions, SparkBindingBuilderExtensions,
};
pub use spark_binding_module::{register_binding_integration, SparkBindingModule};
pub use spark_creates_command_binding::{control_target, control_type, SparkCreatesCommandBinding};
pub use spark_object_handles::SparkObjectHandles;
pub use spark_object_observable_for_property::SparkObjectObservableForProperty;
pub use spark_object_reactive_extensions::{SparkObjectReactiveExtensions, SparkPropertySignal};
pub use spark_property_path::{observe_spark_property, spark_property, spark_property_owner};
pub use spark_property_subscription::SparkPropertySubscription;
pub use spark_scheduler::SparkScheduler;
pub use spark_view_thread_invoker::SparkViewThreadInvoker;

mod app_builder_extensions;
mod auto_data_template_binding_hook;
mod auto_suspend_helper;
mod bindable_view;
mod navigation_target;
mod reactive_user_control;
mod reactive_user_control_base;
mod reactive_view;
mod reactive_window;
mod reactive_window_base;
mod register_types;
mod routed_view_host;
mod rust_paths;
mod splat_app;
mod startup_configuration;
mod subscription_errors;
mod view_control;
mod view_host_navigation;
mod view_model_property_sync;
mod view_model_value;
mod view_model_view_host;
mod view_registrar;

pub use app_builder_extensions::{AppBuilderExtensions, ReactiveUIBuilderSparkExtensions};
pub use auto_data_template_binding_hook::AutoDataTemplateBindingHook;
pub use auto_suspend_helper::AutoSuspendHelper;
pub use bindable_view::{element_control, element_property, owned_element_property, BindableView};
pub use navigation_target::NavigationTarget;
pub use reactive_user_control::ReactiveUserControl;
pub use reactive_user_control_base::ReactiveUserControlBase;
pub use reactive_view::{
    IReactiveViewClass, ITypedReactiveViewClass, ReactiveView, ReactiveViewFor, ViewModelFilter,
};
pub use reactive_window::ReactiveWindow;
pub use reactive_window_base::ReactiveWindowBase;
pub use register_types::{register_types, ASSEMBLY, REACTIVEUI_XML_NAMESPACE};
pub use routed_view_host::RoutedViewHost;
pub use splat_app::SplatApp;
pub use startup_configuration::StartupConfiguration;
pub use subscription_errors::SubscriptionErrors;
pub use view_control::{
    register_view_control, view_control, ControlViewFor, IControlViewFor, IViewControl, ViewLink,
};
pub use view_host_navigation::{ViewForValue, ViewHostNavigation};
pub use view_model_property_sync::ViewModelPropertySync;
pub use view_model_value::{
    is_view_model_of, register_view_model, same_view_model, same_view_model_object,
    value_of_optional_view_model, value_of_view_model, view_model_of_optional, view_model_of_value,
    UntypedViewModel,
};
pub use view_model_view_host::ViewModelViewHost;
pub use view_registrar::{ViewAssembly, ViewAssemblyType, ViewRegistrar};

/// What the macros of the crate expand to, so that a crate that uses them needs no other
/// dependency.
#[doc(hidden)]
pub mod __private {
    pub use spark_ui_base::Ref;
    pub use spark_ui_system::component_model::property_name_of;
}

#[cfg(test)]
mod tests;
