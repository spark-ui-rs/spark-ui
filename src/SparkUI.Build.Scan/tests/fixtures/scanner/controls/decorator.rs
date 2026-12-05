use spark_ui_base::{spark_class, spark_properties, Control, SparkProperty, Ref, StyledProperty, StyledPropertyOptions};

/// A control with one child.
#[repr(C)]
pub struct Decorator {
    base: Control,
}

spark_class!(Decorator: Control);
spark_ui_base::spark_class_info!(Decorator { new: Decorator::new });

spark_properties! {
    impl Decorator {
        /// Defines the `Child` property.
        pub fn child_property() -> StyledProperty<Option<Ref<Control>>> {
            SparkProperty::register::<Decorator, _>("Child", None)
        }

        /// Defines the `Padding` property. `Thickness` is not imported here.
        pub fn padding_property() -> StyledProperty<Thickness> {
            let property = SparkProperty::register_with::<Self, _>(
                "Padding",
                StyledPropertyOptions::new(Thickness::default()).inherits(true).assign_binding(true),
            );
            property
        }
    }
}

impl Decorator {
    pub fn new() -> Ref<Decorator> {
        spark_ui_base::instantiate(Decorator { base: Control::construct() })
    }
}
