use super::{
    AutomationControlType, AutomationPeerImpl, ControlAutomationPeerImpl, RangeBaseAutomationPeer,
    RangeBaseAutomationPeerImpl,
};
use crate::Slider;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};

/// An automation peer which represents a [`Slider`].
#[repr(C)]
pub struct SliderAutomationPeer {
    base: RangeBaseAutomationPeer,
}

spark_class!(SliderAutomationPeer: RangeBaseAutomationPeer);
spark_ui_base::spark_class_info!(SliderAutomationPeer {});

impl SparkObjectImpl for SliderAutomationPeer {}
impl ControlAutomationPeerImpl for SliderAutomationPeer {}
impl RangeBaseAutomationPeerImpl for SliderAutomationPeer {}

impl AutomationPeerImpl for SliderAutomationPeer {
    fn get_class_name_core(_this: &Self) -> String {
        "Slider".to_owned()
    }

    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::Slider
    }
}

impl SliderAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &Slider) -> Self {
        Self {
            base: RangeBaseAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &Slider) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }
}
