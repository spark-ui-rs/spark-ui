use super::{
    AutomationControlType, AutomationPeerImpl, ControlAutomationPeer, ControlAutomationPeerImpl,
};
use crate::NativeMenuBar;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};

/// An automation peer which represents a [`NativeMenuBar`].
#[repr(C)]
pub struct NativeMenuBarAutomationPeer {
    base: ControlAutomationPeer,
}

spark_class!(NativeMenuBarAutomationPeer: ControlAutomationPeer);
spark_ui_base::spark_class_info!(NativeMenuBarAutomationPeer {});

impl SparkObjectImpl for NativeMenuBarAutomationPeer {}
impl ControlAutomationPeerImpl for NativeMenuBarAutomationPeer {}

impl AutomationPeerImpl for NativeMenuBarAutomationPeer {
    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::MenuBar
    }
}

impl NativeMenuBarAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &NativeMenuBar) -> Self {
        Self {
            base: ControlAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &NativeMenuBar) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }
}
