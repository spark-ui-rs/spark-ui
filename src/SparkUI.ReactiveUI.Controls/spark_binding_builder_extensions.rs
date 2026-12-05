//! `SparkBindingBuilderExtensions` (ReactiveUI.Binding's integration,
//! `Builder/...BindingBuilderExtensions.cs`).

use crate::SparkBindingModule;
use spark_ui_reactiveui::{IReactiveUIBindingBuilder, ReactiveUIBindingBuilder};
use spark_ui_splat::IAppBuilder;
use std::rc::Rc;

/// The message of the panic when an `IAppBuilder` is not a builder of ReactiveUI.Binding (the cast
/// of upstream's `WithSpark` on an `IAppBuilder`).
const NOT_BINDING_BUILDER_MESSAGE: &str =
    "InvalidCastException: The provided IAppBuilder is not an IReactiveUIBindingBuilder.";

/// The spark-ui members of the builder of ReactiveUI.Binding (`SparkBindingBuilderExtensions`):
/// `with_spark` registers the [`SparkBindingModule`], which adds the property observation of
/// spark-ui objects, the command binding of spark-ui controls and the view thread invoker.
///
/// Implemented for the object-safe builder (`&dyn IReactiveUIBindingBuilder`), which it returns,
/// and for the builder itself.
pub trait SparkBindingBuilderExtensions {
    /// Registers the [`SparkBindingModule`] (`WithSpark`); returns the builder.
    fn with_spark(&self) -> &dyn IReactiveUIBindingBuilder;
}

impl SparkBindingBuilderExtensions for dyn IReactiveUIBindingBuilder + '_ {
    fn with_spark(&self) -> &dyn IReactiveUIBindingBuilder {
        self.with_platform_module(Rc::new(SparkBindingModule::new()))
    }
}

impl SparkBindingBuilderExtensions for ReactiveUIBindingBuilder {
    fn with_spark(&self) -> &dyn IReactiveUIBindingBuilder {
        IReactiveUIBindingBuilder::with_platform_module(self, Rc::new(SparkBindingModule::new()))
    }
}

/// `with_spark` on an application builder that is a builder of ReactiveUI.Binding
/// (`WithSpark` on `IAppBuilder`, which casts the builder).
///
/// Deviation (DEVIATIONS.md, ReactiveUI controls): Rust cannot cast a trait object to another
/// trait; the builder is found by its address among the builders of the thread
/// ([`ReactiveUIBindingBuilder::find`]) and returned as its `Rc`.
pub trait SparkAppBuilderExtensions {
    /// Registers the [`SparkBindingModule`] with the builder of ReactiveUI.Binding behind the
    /// application builder (`WithSpark`); returns that builder.
    ///
    /// # Panics
    /// Panics when the application builder is not a builder of ReactiveUI.Binding.
    fn with_spark(&self) -> Rc<ReactiveUIBindingBuilder>;
}

impl SparkAppBuilderExtensions for dyn IAppBuilder + '_ {
    fn with_spark(&self) -> Rc<ReactiveUIBindingBuilder> {
        let Some(builder) = ReactiveUIBindingBuilder::find(self) else {
            panic!("{NOT_BINDING_BUILDER_MESSAGE}");
        };
        builder.with_platform_module(SparkBindingModule::new())
    }
}
