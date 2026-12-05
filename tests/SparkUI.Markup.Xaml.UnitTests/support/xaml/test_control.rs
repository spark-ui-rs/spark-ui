//! Port of `Xaml/TestControl.cs` and `Xaml/AttachedPropertyOwner.cs`.

use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_markup_type,
    spark_properties, spark_static_type, AttachedProperty, Ref, SparkObjectImpl, SparkProperty,
    StyledElementImpl, StyledProperty, VisualImpl,
};
use spark_ui_controls::{Control, ControlImpl};

/// The owner of the attached property `Double`.
pub struct AttachedPropertyOwner;

spark_static_type!(AttachedPropertyOwner);

spark_properties! {
    impl AttachedPropertyOwner {
        pub fn double_property() -> AttachedProperty<f64> {
            SparkProperty::register_attached::<AttachedPropertyOwner, Control, _>("Double", 0.0)
        }
    }
}

impl AttachedPropertyOwner {
    pub fn get_double(control: &Control) -> f64 {
        control.get_value(Self::double_property())
    }

    pub fn set_double(control: &Control, value: f64) {
        control.set_value(Self::double_property(), value)
    }
}

spark_markup_type!(static AttachedPropertyOwner {
    type_info: AttachedPropertyOwner,
    namespace: "SparkUI.Markup.Xaml.UnitTests.Xaml",
    methods: [
        static fn GetDouble(Ref<Control>) -> f64 => |control: Ref<Control>| AttachedPropertyOwner::get_double(&control),
        static fn SetDouble(Ref<Control>, f64) =>
            |control: Ref<Control>, value: f64| AttachedPropertyOwner::set_double(&control, value),
    ],
});

/// A control that adds itself as an owner of the attached property.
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
spark_class_info!(TestControl {
    new: TestControl::new,
    markup: { namespace: "SparkUI.Markup.Xaml.UnitTests.Xaml" },
});

spark_properties! {
    impl TestControl {
        pub fn double_property() -> StyledProperty<f64> {
            AttachedPropertyOwner::double_property().add_owner::<TestControl>()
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

    pub fn double(&self) -> f64 {
        self.get_value(Self::double_property())
    }

    pub fn set_double(&self, value: f64) {
        self.set_value(Self::double_property(), value)
    }
}
