use super::{
    AutomationControlType, AutomationPeerImpl, ControlAutomationPeer, ControlAutomationPeerImpl,
};
use crate::Control;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};

/// An automation peer which represents an element that is exposed to automation as non-
/// interactive or as not contributing to the logical structure of the application.
#[repr(C)]
pub struct NoneAutomationPeer {
    base: ControlAutomationPeer,
}

spark_class!(NoneAutomationPeer: ControlAutomationPeer);
spark_ui_base::spark_class_info!(NoneAutomationPeer {});

impl SparkObjectImpl for NoneAutomationPeer {}
impl ControlAutomationPeerImpl for NoneAutomationPeer {}

impl AutomationPeerImpl for NoneAutomationPeer {
    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::None
    }

    fn is_content_element_core(_this: &Self) -> bool {
        false
    }

    fn is_control_element_core(_this: &Self) -> bool {
        false
    }
}

impl NoneAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &Control) -> Self {
        Self {
            base: ControlAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &Control) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }
}
