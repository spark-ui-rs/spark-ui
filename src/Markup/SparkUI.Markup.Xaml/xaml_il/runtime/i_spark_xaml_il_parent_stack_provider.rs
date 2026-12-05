//! Port of `XamlIl/Runtime/ISparkXamlIlParentStackProvider.cs`.

use spark_ui_base::{spark_markup_type, BoxedValue};
use std::rc::Rc;

/// Provides the objects being built above the current one.
///
/// A parent is an untyped value in its canonical form: the handle of a
/// class instance (`Ref<T>`), the object itself for a shared plain type.
pub trait ISparkXamlIlParentStackProvider {
    /// The parents of the object being built, the immediate parent first.
    fn parents(&self) -> Vec<BoxedValue>;

    /// The provider as an eager provider, if it is one (the `as` cast to
    /// [`ISparkXamlIlEagerParentStackProvider`]).
    fn as_eager_parent_stack_provider(
        self: Rc<Self>,
    ) -> Option<Rc<dyn ISparkXamlIlEagerParentStackProvider>> {
        None
    }
}

/// A parent stack provider that exposes its parents without enumerating:
/// its own stack as a list plus the provider of the enclosing scope.
pub trait ISparkXamlIlEagerParentStackProvider: ISparkXamlIlParentStackProvider {
    /// The parents this provider holds itself, the immediate parent last.
    ///
    /// The list is shared, not copied: an implementation that keeps its
    /// stack in an `Rc<Vec<_>>` returns it as it is (and mutates it with
    /// `Rc::make_mut`, which copies only while a caller still holds a
    /// snapshot).
    fn direct_parents_stack(&self) -> Rc<Vec<BoxedValue>>;

    /// The provider of the enclosing scope, whose parents follow the ones of
    /// this provider.
    fn parent_provider(&self) -> Option<Rc<dyn ISparkXamlIlEagerParentStackProvider>>;
}

impl PartialEq for dyn ISparkXamlIlParentStackProvider {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::addr_eq(self, other)
    }
}

impl PartialEq for dyn ISparkXamlIlEagerParentStackProvider {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::addr_eq(self, other)
    }
}

spark_markup_type!(interface dyn ISparkXamlIlParentStackProvider as "ISparkXamlIlParentStackProvider" {
    this: Rc<dyn ISparkXamlIlParentStackProvider>,
    handles: [Rc<dyn ISparkXamlIlParentStackProvider>, Option<Rc<dyn ISparkXamlIlParentStackProvider>>],
    properties: [
        Parents: Vec<BoxedValue> { get: |t: &Rc<dyn ISparkXamlIlParentStackProvider>| t.parents() },
    ],
});

spark_markup_type!(interface dyn ISparkXamlIlEagerParentStackProvider as "ISparkXamlIlEagerParentStackProvider" {
    this: Rc<dyn ISparkXamlIlEagerParentStackProvider>,
    handles: [
        Rc<dyn ISparkXamlIlEagerParentStackProvider>,
        Option<Rc<dyn ISparkXamlIlEagerParentStackProvider>>,
    ],
    interfaces: [Rc<dyn ISparkXamlIlParentStackProvider>],
    properties: [
        DirectParentsStack: Rc<Vec<BoxedValue>> {
            get: |t: &Rc<dyn ISparkXamlIlEagerParentStackProvider>| t.direct_parents_stack()
        },
        ParentProvider: Option<Rc<dyn ISparkXamlIlEagerParentStackProvider>> {
            get: |t: &Rc<dyn ISparkXamlIlEagerParentStackProvider>| t.parent_provider()
        },
    ],
});
