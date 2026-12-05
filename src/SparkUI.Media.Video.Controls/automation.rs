//! Media groups expose their native button/slider peers as children.
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
};
use spark_ui_controls::automation::peers::{
    AutomationControlType, AutomationPeerImpl, ControlAutomationPeer, ControlAutomationPeerImpl,
};

#[repr(C)]
pub struct MediaPlayerElementAutomationPeer {
    base: ControlAutomationPeer,
}
spark_class!(MediaPlayerElementAutomationPeer:ControlAutomationPeer);
spark_class_info!(MediaPlayerElementAutomationPeer {});
spark_impl_classes!(MediaPlayerElementAutomationPeer:SparkObjectImpl,ControlAutomationPeerImpl);
impl AutomationPeerImpl for MediaPlayerElementAutomationPeer {
    fn get_automation_control_type_core(_: &Self) -> AutomationControlType {
        AutomationControlType::Group
    }
    fn get_class_name_core(_: &Self) -> String {
        "MediaPlayerElement".into()
    }
}
impl MediaPlayerElementAutomationPeer {
    pub fn new(owner: &crate::MediaPlayerElement) -> Ref<Self> {
        instantiate(Self {
            base: ControlAutomationPeer::construct(owner),
        })
    }
}

#[repr(C)]
pub struct MediaTransportControlsAutomationPeer {
    base: ControlAutomationPeer,
}
spark_class!(MediaTransportControlsAutomationPeer:ControlAutomationPeer);
spark_class_info!(MediaTransportControlsAutomationPeer {});
spark_impl_classes!(MediaTransportControlsAutomationPeer:SparkObjectImpl,ControlAutomationPeerImpl);
impl AutomationPeerImpl for MediaTransportControlsAutomationPeer {
    fn get_automation_control_type_core(_: &Self) -> AutomationControlType {
        AutomationControlType::Group
    }
    fn get_class_name_core(_: &Self) -> String {
        "MediaTransportControls".into()
    }
}
impl MediaTransportControlsAutomationPeer {
    pub fn new(owner: &crate::MediaTransportControls) -> Ref<Self> {
        instantiate(Self {
            base: ControlAutomationPeer::construct(owner),
        })
    }
}
