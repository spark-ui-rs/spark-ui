use super::{AutomationPeer, AutomationPeerImpl, ControlAutomationPeerImpl, NoneAutomationPeer};
use crate::Control;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};

/// The editor's layout presenter is a raw automation leaf. The owning editor
/// exposes its document, hyperlinks and embedded controls through one Text
/// provider; enumerating those controls here would duplicate them and replace
/// their document parent (including an enclosing hyperlink).
#[repr(C)]
pub struct RichEditBoxTextPresenterAutomationPeer {
    base: NoneAutomationPeer,
}

spark_class!(RichEditBoxTextPresenterAutomationPeer: NoneAutomationPeer);
spark_ui_base::spark_class_info!(RichEditBoxTextPresenterAutomationPeer {});

impl SparkObjectImpl for RichEditBoxTextPresenterAutomationPeer {}
impl AutomationPeerImpl for RichEditBoxTextPresenterAutomationPeer {}
impl ControlAutomationPeerImpl for RichEditBoxTextPresenterAutomationPeer {
    fn get_children_core(_this: &Self) -> Option<Vec<Ref<AutomationPeer>>> {
        None
    }
}

impl RichEditBoxTextPresenterAutomationPeer {
    pub fn construct(owner: &Control) -> Self {
        Self {
            base: NoneAutomationPeer::construct(owner),
        }
    }

    pub fn new(owner: &Control) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }
}
