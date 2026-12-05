//! Media groups expose their native button/slider peers as children.
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
};
use spark_ui_controls::automation::peers::{
    AutomationControlType, AutomationPeerImpl, ControlAutomationPeer, ControlAutomationPeerImpl,
};

#[repr(C)]
pub struct CameraCaptureUIAutomationPeer {
    base: ControlAutomationPeer,
}
spark_class!(CameraCaptureUIAutomationPeer:ControlAutomationPeer);
spark_class_info!(CameraCaptureUIAutomationPeer {});
spark_impl_classes!(CameraCaptureUIAutomationPeer:SparkObjectImpl,ControlAutomationPeerImpl);
impl AutomationPeerImpl for CameraCaptureUIAutomationPeer {
    fn get_automation_control_type_core(_: &Self) -> AutomationControlType {
        AutomationControlType::Group
    }
    fn get_class_name_core(_: &Self) -> String {
        "CameraCaptureUI".into()
    }
}
impl CameraCaptureUIAutomationPeer {
    pub fn new(owner: &crate::CameraCaptureUI) -> Ref<Self> {
        instantiate(Self {
            base: ControlAutomationPeer::construct(owner),
        })
    }
}
