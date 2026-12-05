//! Port of `Validation/NumericUpDownValidationBehavior.cs`.

use super::property_validation_behavior::PropertyValidationBehavior;
use spark_ui_base::utilities::Decimal;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, SparkObjectImplExt,
    StaticType, StyledElementImpl,
};
use spark_ui_controls::NumericUpDown;
use spark_ui_xaml_interactivity::{DisposingBehaviorImpl, StyledElementBehaviorImpl};
use std::any::TypeId;

/// Validation behavior for [`NumericUpDown`] value.
#[repr(C)]
pub struct NumericUpDownValidationBehavior {
    base: PropertyValidationBehavior,
}

spark_class!(NumericUpDownValidationBehavior: PropertyValidationBehavior);
spark_class_info!(NumericUpDownValidationBehavior {
    new: NumericUpDownValidationBehavior::new
});
spark_ui_base::spark_impl_classes!(NumericUpDownValidationBehavior: StyledElementImpl, StyledElementBehaviorImpl, DisposingBehaviorImpl);

spark_ui_base::spark_overrides! {
    impl SparkObjectImpl for NumericUpDownValidationBehavior {
        /// The constructor body: the property the behavior validates.
        fn constructed(this: &Self) {
            Self::parent_constructed(this);

            this.set_property(Some(NumericUpDown::value_property().as_property()));
        }
    }
}

impl NumericUpDownValidationBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: PropertyValidationBehavior::construct(
                <NumericUpDown as StaticType>::TYPE,
                TypeId::of::<Option<Decimal>>(),
            ),
        }
    }

    /// Initializes a new instance of the [`NumericUpDownValidationBehavior`] class.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
