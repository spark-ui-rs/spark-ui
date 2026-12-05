use crate::primitives::TemplatedControlImpl;
use crate::{ContentControl, ContentControlImpl, ControlImpl};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl, StyledElementImpl,
    VisualImpl,
};

/// Provides the base class for defining a new control that encapsulates
/// related existing controls and provides its own logic.
#[repr(C)]
pub struct UserControl {
    base: ContentControl,
}

spark_class!(UserControl: ContentControl);
spark_ui_base::spark_class_info!(UserControl {
    new: UserControl::new
});
spark_impl_classes!(
    UserControl: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    TemplatedControlImpl,
    ContentControlImpl
);

impl ControlImpl for UserControl {
    fn on_create_automation_peer(this: &Self) -> Ref<crate::automation::peers::AutomationPeer> {
        crate::automation::peers::UserControlAutomationPeer::new(this).upcast()
    }
}

impl UserControl {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: ContentControl::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
