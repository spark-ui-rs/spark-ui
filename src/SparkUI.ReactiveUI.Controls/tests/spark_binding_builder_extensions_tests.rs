//! `...BindingBuilderExtensionsTests` (the tests of ReactiveUI.Binding's integration).
//!
//! Each call goes through one trait object on purpose: the builder implements both, and
//! `with_spark` is offered on each.

use crate::{SparkAppBuilderExtensions, SparkBindingBuilderExtensions};
use spark_ui_reactiveui::{IReactiveUIBindingBuilder, ReactiveUIBindingBuilder};
use spark_ui_splat::{IAppBuilder, IMutableDependencyResolver, ModernDependencyResolver};
use std::rc::Rc;

fn builder() -> Rc<ReactiveUIBindingBuilder> {
    ReactiveUIBindingBuilder::new(
        Rc::new(ModernDependencyResolver::new()) as Rc<dyn IMutableDependencyResolver>,
        None,
    )
}

#[test]
fn with_spark_on_binding_builder_returns_the_same_builder() {
    let builder = builder();

    let result = (&*builder as &dyn IReactiveUIBindingBuilder).with_spark();

    assert!(std::ptr::addr_eq(
        result as *const dyn IReactiveUIBindingBuilder,
        Rc::as_ptr(&builder)
    ));
}

#[test]
fn with_spark_on_app_builder_returns_the_same_builder() {
    let builder = builder();

    let result = (&*builder as &dyn IAppBuilder).with_spark();

    assert!(Rc::ptr_eq(&result, &builder));
}

// Not ported: WithSpark_NullBuilder_ThrowsArgumentNullException - argument validation
