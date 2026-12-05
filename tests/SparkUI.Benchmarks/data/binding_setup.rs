//! Binding a property to a property of the data context with a string
//! path, and disposing the binding, a hundred times.

use crate::harness::Registry;
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::data::BindingMode;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::metadata::{MarkupType, MarkupTyped};
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, spark_markup_type, spark_properties, BoxedValue,
    Ref, SparkObjectImpl, SparkProperty, StyledElementImpl, StyledProperty, VisualImpl,
};
use spark_ui_controls::{Control, ControlImpl};
use spark_ui_markup::data::Binding;
use std::cell::Cell;
use std::rc::Rc;

pub struct BindingSetup {
    _data: Rc<TestData>,
    target: Ref<TestControl>,
}

impl BindingSetup {
    pub fn new() -> Self {
        let data = TestData::new();
        let target = TestControl::new();

        target.set_data_context(Some(data.clone() as BoxedValue));

        Self {
            _data: data,
            target,
        }
    }

    pub fn setup_data_context_property_binding_one_way(&self) {
        let target = &self.target;
        let binding = Binding::with_path("IntValue");

        for _ in 0..100 {
            let d = target.bind_binding(TestControl::int_value_property(), &binding);
            d.dispose();
        }
    }

    pub fn setup_data_context_property_binding_two_way(&self) {
        let target = &self.target;
        let binding = Binding::with_path("IntValue").with_mode(BindingMode::TwoWay);

        for _ in 0..100 {
            let d = target.bind_binding(TestControl::int_value_property(), &binding);
            d.dispose();
        }
    }
}

#[repr(C)]
pub struct TestControl {
    base: Control,
}

spark_class!(TestControl: Control);
spark_impl_classes!(
    TestControl: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl
);

spark_properties! {
    impl TestControl {
        pub fn int_value_property() -> StyledProperty<i32> {
            SparkProperty::register::<TestControl, _>("IntValue", 0)
        }
    }
}

impl TestControl {
    pub fn construct() -> Self {
        Self {
            base: Control::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn int_value(&self) -> i32 {
        self.get_value(Self::int_value_property())
    }

    pub fn set_int_value(&self, value: i32) {
        self.set_value(Self::int_value_property(), value)
    }
}

pub struct TestData {
    int_value: Cell<i32>,
}

/// A reference type: two objects are equal when they are the same object.
impl PartialEq for TestData {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl TestData {
    /// Creates the object. Its property is found through its metadata, which
    /// is made known here (upstream finds it by reflection, which needs no
    /// registration).
    pub fn new() -> Rc<Self> {
        MarkupType::register(<TestData as MarkupTyped>::MARKUP);
        ValueTypes::register_reference::<TestData>();

        Rc::new(Self {
            int_value: Cell::new(0),
        })
    }

    pub fn int_value(&self) -> i32 {
        self.int_value.get()
    }

    pub fn set_int_value(&self, value: i32) {
        self.int_value.set(value);
    }
}

spark_markup_type!(class TestData {
    this: Rc<TestData>,
    handles: [TestData, Rc<TestData>, Option<Rc<TestData>>],
    properties: [
        IntValue: i32 { get: TestData::int_value, set: TestData::set_int_value },
    ],
});

pub fn register(registry: &mut Registry) {
    let mut class = registry.class("data", "BindingSetup");
    class.benchmark(
        "setup_data_context_property_binding_one_way",
        "",
        BindingSetup::new,
        |b| b.setup_data_context_property_binding_one_way(),
    );
    class.benchmark(
        "setup_data_context_property_binding_two_way",
        "",
        BindingSetup::new,
        |b| b.setup_data_context_property_binding_two_way(),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn binding_setup() {
        crate::harness::smoke_class(super::register, "BindingSetup");
    }
}
