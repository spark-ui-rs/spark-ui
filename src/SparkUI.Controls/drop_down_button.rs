use crate::primitives::TemplatedControlImpl;
use crate::{Button, ButtonImpl, ContentControlImpl, ControlImpl};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl, StyledElementImpl,
    VisualImpl,
};

/// A button with an added drop-down chevron to visually indicate it has a
/// flyout with additional actions.
#[repr(C)]
pub struct DropDownButton {
    base: Button,
}

spark_class!(DropDownButton: Button);
spark_ui_base::spark_class_info!(DropDownButton {
    new: DropDownButton::new
});
spark_impl_classes!(
    DropDownButton: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    TemplatedControlImpl,
    ContentControlImpl,
    ButtonImpl
);

impl DropDownButton {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: Button::construct(),
        }
    }

    /// Creates a drop-down button.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
