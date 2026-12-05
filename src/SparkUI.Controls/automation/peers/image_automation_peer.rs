use super::{
    AutomationControlType, AutomationPeerImpl, ControlAutomationPeer, ControlAutomationPeerImpl,
};
use crate::Control;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};

/// An automation peer which represents an image.
#[repr(C)]
pub struct ImageAutomationPeer {
    base: ControlAutomationPeer,
}

spark_class!(ImageAutomationPeer: ControlAutomationPeer);
spark_ui_base::spark_class_info!(ImageAutomationPeer {});

impl SparkObjectImpl for ImageAutomationPeer {}
impl ControlAutomationPeerImpl for ImageAutomationPeer {}

impl AutomationPeerImpl for ImageAutomationPeer {
    fn get_class_name_core(_this: &Self) -> String {
        "Image".to_owned()
    }

    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::Image
    }
}

impl ImageAutomationPeer {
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
