use crate::primitives::{TemplatedControlImpl, ToggleButton, ToggleButtonImpl};
use crate::{ButtonImpl, ContentControlImpl, ControlImpl};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl, StyledElementImpl,
    VisualImpl,
};

/// A check box control.
#[repr(C)]
pub struct CheckBox {
    base: ToggleButton,
}

spark_class!(CheckBox: ToggleButton);
spark_ui_base::spark_class_info!(CheckBox { new: CheckBox::new });
spark_impl_classes!(
    CheckBox: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    TemplatedControlImpl,
    ContentControlImpl,
    ButtonImpl,
    ToggleButtonImpl
);

impl CheckBox {
    fn static_constructor() {
        crate::visual_state::state_mappers::register::<CheckBox>(
            crate::visual_state::state_mappers::check_box,
        );
        crate::automation::AutomationProperties::control_type_override_property()
            .override_default_value::<CheckBox>(Some(
                crate::automation::peers::AutomationControlType::CheckBox,
            ));
    }

    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: ToggleButton::construct(),
        }
    }

    /// Creates a check box.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
