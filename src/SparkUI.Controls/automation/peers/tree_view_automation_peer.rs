use super::{
    AutomationControlType, AutomationPeerImpl, ControlAutomationPeerImpl,
    ItemsControlAutomationPeer, ItemsControlAutomationPeerImpl,
};
use crate::TreeView;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};

/// An automation peer which represents a [`TreeView`].
#[repr(C)]
pub struct TreeViewAutomationPeer {
    base: ItemsControlAutomationPeer,
}

spark_class!(TreeViewAutomationPeer: ItemsControlAutomationPeer);
spark_ui_base::spark_class_info!(TreeViewAutomationPeer {});

impl SparkObjectImpl for TreeViewAutomationPeer {}
impl ControlAutomationPeerImpl for TreeViewAutomationPeer {}
impl ItemsControlAutomationPeerImpl for TreeViewAutomationPeer {}

impl AutomationPeerImpl for TreeViewAutomationPeer {
    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::Tree
    }
}

impl TreeViewAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &TreeView) -> Self {
        Self {
            base: ItemsControlAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &TreeView) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }
}
