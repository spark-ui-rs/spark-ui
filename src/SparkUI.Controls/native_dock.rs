use crate::NativeMenu;
use spark_ui_base::{
    spark_properties, spark_static_type, AttachedProperty, Ref, SparkObject, SparkProperty,
};

/// Allows native menu support on platforms where a [`NativeMenu`] can be
/// attached to the dock.
pub struct NativeDock;

spark_static_type!(NativeDock);

spark_properties! {
    impl NativeDock {
        /// Defines the Menu attached property.
        pub fn menu_property() -> AttachedProperty<Option<Ref<NativeMenu>>> {
            SparkProperty::register_attached::<NativeDock, SparkObject, _>("Menu", None)
        }
    }
}

impl NativeDock {
    /// Sets the value of the attached [`menu_property`](Self::menu_property).
    pub fn set_menu(o: &SparkObject, menu: Option<Ref<NativeMenu>>) {
        o.set_value(Self::menu_property(), menu)
    }

    /// Gets the value of the attached [`menu_property`](Self::menu_property).
    pub fn get_menu(o: &SparkObject) -> Option<Ref<NativeMenu>> {
        o.get_value(Self::menu_property())
    }
}
