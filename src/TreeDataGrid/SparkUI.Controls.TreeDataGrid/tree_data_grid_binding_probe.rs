//! `TreeDataGridBindingProbe.cs`: the element whose two-way property a binding of a declarative
//! column is bound to, so that the binding is evaluated against a model by the framework's binding
//! system.

use spark_ui_base::data::BindingMode;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, spark_properties, spark_property, BoxedValue,
    Ref, SparkObjectImpl, SparkProperty, StyledElement, StyledElementImpl, StyledProperty,
    StyledPropertyOptions,
};

/// A styled element with a two-way `Value` property (`TreeDataGridBindingProbe`).
#[repr(C)]
pub struct TreeDataGridBindingProbe {
    base: StyledElement,
}

spark_class!(TreeDataGridBindingProbe: StyledElement);
spark_ui_base::spark_class_info!(TreeDataGridBindingProbe {
    new: TreeDataGridBindingProbe::new
});
spark_impl_classes!(TreeDataGridBindingProbe: SparkObjectImpl, StyledElementImpl);

spark_properties! { impl TreeDataGridBindingProbe {
    spark_property!(
        /// Defines the `Value` property, two-way by default.
        pub fn value_property() -> StyledProperty<Option<BoxedValue>> {
            SparkProperty::register_with::<TreeDataGridBindingProbe, _>(
                "Value",
                StyledPropertyOptions::new(None).default_binding_mode(BindingMode::TwoWay),
            )
        }
    );
} }

impl TreeDataGridBindingProbe {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElement::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// The value the binding produced.
    pub fn value(&self) -> Option<BoxedValue> {
        self.get_value(Self::value_property())
    }

    /// Sets [`value`](Self::value).
    pub fn set_probe_value(&self, value: Option<BoxedValue>) {
        self.set_value(Self::value_property(), value)
    }
}
