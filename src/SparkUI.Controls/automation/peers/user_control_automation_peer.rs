use super::{
    AutomationControlType, AutomationPeerImpl, ControlAutomationPeer, ControlAutomationPeerImpl,
};
use crate::UserControl;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};

/// An automation peer which represents a [`UserControl`].
#[repr(C)]
pub struct UserControlAutomationPeer {
    base: ControlAutomationPeer,
}

spark_class!(UserControlAutomationPeer: ControlAutomationPeer);
spark_ui_base::spark_class_info!(UserControlAutomationPeer {});

impl SparkObjectImpl for UserControlAutomationPeer {}
impl ControlAutomationPeerImpl for UserControlAutomationPeer {}

impl AutomationPeerImpl for UserControlAutomationPeer {
    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::Custom
    }
}

impl UserControlAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &UserControl) -> Self {
        Self {
            base: ControlAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &UserControl) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }
}
