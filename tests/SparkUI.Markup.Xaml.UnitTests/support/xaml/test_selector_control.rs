//! Port of `Xaml/TestSelectorControl.cs`: two types whose names differ by
//! the suffix markup drops from the names of markup extensions.
//!
//! A selector names a class of the object model (a type selector holds a
//! `&'static TypeInfo`), so the two types are classes of the object model
//! here, where the managed original has two plain classes.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObject,
    SparkObjectImpl,
};

#[repr(C)]
pub struct TestSelectorControl {
    base: SparkObject,
}

spark_class!(TestSelectorControl: SparkObject);
spark_impl_classes!(TestSelectorControl: SparkObjectImpl);
spark_class_info!(TestSelectorControl {
    new: TestSelectorControl::new,
    markup: { namespace: "SparkUI.Markup.Xaml.UnitTests.Xaml" },
});

impl TestSelectorControl {
    pub fn new() -> Ref<Self> {
        instantiate(Self {
            base: SparkObject::construct(),
        })
    }
}

#[repr(C)]
pub struct TestSelectorControlExtension {
    base: SparkObject,
}

spark_class!(TestSelectorControlExtension: SparkObject);
spark_impl_classes!(TestSelectorControlExtension: SparkObjectImpl);
spark_class_info!(TestSelectorControlExtension {
    new: TestSelectorControlExtension::new,
    markup: { namespace: "SparkUI.Markup.Xaml.UnitTests.Xaml" },
});

impl TestSelectorControlExtension {
    pub fn new() -> Ref<Self> {
        instantiate(Self {
            base: SparkObject::construct(),
        })
    }
}
