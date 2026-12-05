//! Port of `Xaml/NonControl.cs`.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_properties, Nullable,
    Ref, SparkObject, SparkObjectImpl, SparkProperty, StyledProperty,
};
use spark_ui_controls::Control;

/// An object of the object model that is not a control.
#[repr(C)]
pub struct NonControl {
    base: SparkObject,
}

spark_class!(NonControl: SparkObject);
spark_impl_classes!(NonControl: SparkObjectImpl);
spark_class_info!(NonControl {
    new: NonControl::new,
    markup: { namespace: "SparkUI.Markup.Xaml.UnitTests.Xaml" },
});

spark_properties! {
    impl NonControl {
        pub fn control_property() -> StyledProperty<Option<Ref<Control>>> {
            SparkProperty::register::<NonControl, _>("Control", None)
        }

        pub fn string_property() -> StyledProperty<Option<String>> {
            SparkProperty::register::<NonControl, _>("String", None)
        }

        // A registered property without getter or setter.
        pub fn foo_property() -> StyledProperty<i32> {
            SparkProperty::register::<NonControl, _>("Foo", 0)
        }

        // A registered property with a getter only.
        pub fn bar_property() -> StyledProperty<Option<String>> {
            SparkProperty::register::<NonControl, _>("Bar", None)
        }
    }
}

impl NonControl {
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn control(&self) -> Option<Ref<Control>> {
        self.get_value(Self::control_property())
    }

    pub fn set_control(&self, value: impl Into<Nullable<Control>>) {
        self.set_value(Self::control_property(), value.into().0)
    }

    pub fn string(&self) -> Option<String> {
        self.get_value(Self::string_property())
    }

    pub fn set_string(&self, value: Option<String>) {
        self.set_value(Self::string_property(), value)
    }

    pub fn bar(&self) -> Option<String> {
        self.get_value(Self::bar_property())
    }
}
