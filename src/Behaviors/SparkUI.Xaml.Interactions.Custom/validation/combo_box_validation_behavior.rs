//! Port of `Validation/ComboBoxValidationBehavior.cs`.

use super::property_validation_behavior::PropertyValidationBehavior;
use spark_ui_base::BoxedValue;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, SparkObjectImplExt,
    StaticType, StyledElementImpl,
};
use spark_ui_controls::primitives::SelectingItemsControl;
use spark_ui_controls::ComboBox;
use spark_ui_xaml_interactivity::{DisposingBehaviorImpl, StyledElementBehaviorImpl};
use std::any::TypeId;

/// Validation behavior for [`ComboBox`] selected item.
#[repr(C)]
pub struct ComboBoxValidationBehavior {
    base: PropertyValidationBehavior,
}

spark_class!(ComboBoxValidationBehavior: PropertyValidationBehavior);
spark_class_info!(ComboBoxValidationBehavior {
    new: ComboBoxValidationBehavior::new
});
spark_ui_base::spark_impl_classes!(ComboBoxValidationBehavior: StyledElementImpl, StyledElementBehaviorImpl, DisposingBehaviorImpl);

spark_ui_base::spark_overrides! {
    impl SparkObjectImpl for ComboBoxValidationBehavior {
        /// The constructor body: the property the behavior validates.
        fn constructed(this: &Self) {
            Self::parent_constructed(this);

            this.set_property(Some(SelectingItemsControl::selected_item_property().as_property()));
        }
    }
}

impl ComboBoxValidationBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: PropertyValidationBehavior::construct(
                <ComboBox as StaticType>::TYPE,
                TypeId::of::<Option<BoxedValue>>(),
            ),
        }
    }

    /// Initializes a new instance of the [`ComboBoxValidationBehavior`] class.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
