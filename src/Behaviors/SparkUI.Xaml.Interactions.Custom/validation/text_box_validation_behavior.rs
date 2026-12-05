//! Port of `Validation/TextBoxValidationBehavior.cs`.

use super::property_validation_behavior::PropertyValidationBehavior;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, SparkObjectImplExt,
    StaticType, StyledElementImpl,
};
use spark_ui_controls::TextBox;
use spark_ui_xaml_interactivity::{DisposingBehaviorImpl, StyledElementBehaviorImpl};
use std::any::TypeId;

/// Validation behavior for [`TextBox`] text.
#[repr(C)]
pub struct TextBoxValidationBehavior {
    base: PropertyValidationBehavior,
}

spark_class!(TextBoxValidationBehavior: PropertyValidationBehavior);
spark_class_info!(TextBoxValidationBehavior {
    new: TextBoxValidationBehavior::new
});
spark_ui_base::spark_impl_classes!(TextBoxValidationBehavior: StyledElementImpl, StyledElementBehaviorImpl, DisposingBehaviorImpl);

spark_ui_base::spark_overrides! {
    impl SparkObjectImpl for TextBoxValidationBehavior {
        /// The constructor body: the property the behavior validates.
        fn constructed(this: &Self) {
            Self::parent_constructed(this);

            this.set_property(Some(TextBox::text_property().as_property()));
        }
    }
}

impl TextBoxValidationBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: PropertyValidationBehavior::construct(
                <TextBox as StaticType>::TYPE,
                TypeId::of::<Option<String>>(),
            ),
        }
    }

    /// Initializes a new instance of the [`TextBoxValidationBehavior`] class.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
