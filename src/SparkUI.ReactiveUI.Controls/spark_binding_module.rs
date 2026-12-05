//! `SparkBindingModule` (ReactiveUI.Binding's integration, `...BindingModule.cs`).

use crate::{SparkCreatesCommandBinding, SparkObjectObservableForProperty, SparkViewThreadInvoker};
use spark_ui_reactiveui::{
    ICreatesCommandBinding, ICreatesObservableForProperty, IViewThreadInvoker,
};
use spark_ui_splat::{IModule, IMutableDependencyResolver, MutableDependencyResolverExt};
use std::rc::Rc;

/// Registers the property observer of spark-ui objects, the command binder of spark-ui controls and
/// the view thread invoker with the dependency resolver (`SparkBindingModule`).
#[derive(Debug, Default, Clone, Copy)]
pub struct SparkBindingModule;

impl SparkBindingModule {
    /// The module (`new SparkBindingModule()`).
    pub fn new() -> Self {
        Self
    }
}

impl IModule for SparkBindingModule {
    /// Registers [`SparkObjectObservableForProperty`], [`SparkCreatesCommandBinding`] and the shared
    /// [`SparkViewThreadInvoker`] as lazy singletons (`Configure`).
    fn configure(&self, resolver: &dyn IMutableDependencyResolver) {
        register_binding_integration(resolver);
    }
}

/// Registers what [`SparkBindingModule`] registers with `resolver`: the property observer of
/// spark-ui objects (a lazy singleton of `dyn ICreatesObservableForProperty`), the command binder of
/// spark-ui controls (`dyn ICreatesCommandBinding`) and the shared view thread invoker
/// (`dyn IViewThreadInvoker`).
// Deviation (DEVIATIONS.md, ReactiveUI controls): the null check of the resolver has no
// counterpart; the body of `Configure` is also a function, for the builder of the application.
pub fn register_binding_integration(resolver: &dyn IMutableDependencyResolver) {
    resolver.register_lazy_singleton::<dyn ICreatesObservableForProperty>(|| {
        Some(Rc::new(SparkObjectObservableForProperty::new())
            as Rc<dyn ICreatesObservableForProperty>)
    });
    resolver.register_lazy_singleton::<dyn ICreatesCommandBinding>(|| {
        Some(Rc::new(SparkCreatesCommandBinding::new()) as Rc<dyn ICreatesCommandBinding>)
    });
    resolver.register_lazy_singleton::<dyn IViewThreadInvoker>(|| {
        Some(SparkViewThreadInvoker::instance() as Rc<dyn IViewThreadInvoker>)
    });
}
