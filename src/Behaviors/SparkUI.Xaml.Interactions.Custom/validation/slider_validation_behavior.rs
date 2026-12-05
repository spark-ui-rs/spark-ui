//! Port of `Validation/SliderValidationBehavior.cs`.

use super::property_validation_behavior::PropertyValidationBehavior;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, SparkObjectImplExt,
    StaticType, StyledElementImpl,
};
use spark_ui_controls::primitives::RangeBase;
use spark_ui_xaml_interactivity::{DisposingBehaviorImpl, StyledElementBehaviorImpl};
use std::any::TypeId;

/// Validation behavior for range based controls like [`Slider`](spark_ui_controls::Slider) value.
#[repr(C)]
pub struct SliderValidationBehavior {
    base: PropertyValidationBehavior,
}

spark_class!(SliderValidationBehavior: PropertyValidationBehavior);
spark_class_info!(SliderValidationBehavior {
    new: SliderValidationBehavior::new
});
spark_ui_base::spark_impl_classes!(SliderValidationBehavior: StyledElementImpl, StyledElementBehaviorImpl, DisposingBehaviorImpl);

spark_ui_base::spark_overrides! {
    impl SparkObjectImpl for SliderValidationBehavior {
        /// The constructor body: the property the behavior validates.
        fn constructed(this: &Self) {
            Self::parent_constructed(this);

            this.set_property(Some(RangeBase::value_property().as_property()));
        }
    }
}

impl SliderValidationBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: PropertyValidationBehavior::construct(
                <RangeBase as StaticType>::TYPE,
                TypeId::of::<f64>(),
            ),
        }
    }

    /// Initializes a new instance of the [`SliderValidationBehavior`] class.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
