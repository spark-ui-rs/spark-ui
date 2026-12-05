use crate::primitives::{TemplatedControl, TemplatedControlImpl};
use crate::ControlImpl;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl, StyledElementImpl,
    VisualImpl,
};

/// A separator control.
#[repr(C)]
pub struct Separator {
    base: TemplatedControl,
}

spark_class!(Separator: TemplatedControl);
spark_ui_base::spark_class_info!(Separator {
    new: Separator::new
});
spark_impl_classes!(
    Separator: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    TemplatedControlImpl
);

impl Separator {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: TemplatedControl::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
