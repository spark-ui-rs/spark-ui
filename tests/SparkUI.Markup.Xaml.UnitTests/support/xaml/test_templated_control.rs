//! Port of `Xaml/TestTemplatedControl.cs`.

use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_properties, BoxedValue,
    Ref, SparkObjectImpl, SparkProperty, StyledElementImpl, StyledProperty, VisualImpl,
};
use spark_ui_controls::primitives::{TemplatedControl, TemplatedControlImpl};
use spark_ui_controls::ControlImpl;

/// A templated control with an untyped property.
#[repr(C)]
pub struct TestTemplatedControl {
    base: TemplatedControl,
}

spark_class!(TestTemplatedControl: TemplatedControl);
spark_impl_classes!(
    TestTemplatedControl: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    TemplatedControlImpl
);
spark_class_info!(TestTemplatedControl {
    new: TestTemplatedControl::new,
    markup: { namespace: "SparkUI.Markup.Xaml.UnitTests.Xaml" },
});

spark_properties! {
    impl TestTemplatedControl {
        pub fn test_data_property() -> StyledProperty<Option<BoxedValue>> {
            SparkProperty::register::<TestTemplatedControl, _>("TestData", None)
        }
    }
}

impl TestTemplatedControl {
    pub fn construct() -> Self {
        Self {
            base: TemplatedControl::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn test_data(&self) -> Option<BoxedValue> {
        self.get_value(Self::test_data_property())
    }

    pub fn set_test_data(&self, value: Option<BoxedValue>) {
        self.set_value(Self::test_data_property(), value)
    }
}
