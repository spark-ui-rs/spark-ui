use crate::primitives::{TemplatedControl, TemplatedControlImpl};
use crate::ControlImpl;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    spark_class, spark_impl_classes, SparkObjectImpl, StyledElementImpl, VisualImpl,
};

/// Represents the base class for an icon UI element.
#[repr(C)]
pub struct IconElement {
    base: TemplatedControl,
}

spark_class!(IconElement: TemplatedControl);
spark_impl_classes!(
    IconElement: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    TemplatedControlImpl
);

impl IconElement {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: TemplatedControl::construct(),
        }
    }
}
