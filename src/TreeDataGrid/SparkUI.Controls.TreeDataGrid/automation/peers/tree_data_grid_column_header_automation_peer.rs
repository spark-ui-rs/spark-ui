//! `Automation/Peers/TreeDataGridColumnHeaderAutomationPeer.cs`: the automation peer of a column
//! header.

use crate::primitives::TreeDataGridColumnHeader;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};
use spark_ui_controls::automation::peers::{
    AutomationControlType, AutomationPeerImpl, ContentControlAutomationPeer,
    ControlAutomationPeerImpl,
};

/// An automation peer which represents a [`TreeDataGridColumnHeader`].
#[repr(C)]
pub struct TreeDataGridColumnHeaderAutomationPeer {
    base: ContentControlAutomationPeer,
}

spark_class!(TreeDataGridColumnHeaderAutomationPeer: ContentControlAutomationPeer);
spark_ui_base::spark_class_info!(TreeDataGridColumnHeaderAutomationPeer {});

impl SparkObjectImpl for TreeDataGridColumnHeaderAutomationPeer {}

impl ControlAutomationPeerImpl for TreeDataGridColumnHeaderAutomationPeer {}

impl AutomationPeerImpl for TreeDataGridColumnHeaderAutomationPeer {
    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::HeaderItem
    }

    fn is_content_element_core(_this: &Self) -> bool {
        false
    }

    fn is_control_element_core(_this: &Self) -> bool {
        true
    }
}

impl TreeDataGridColumnHeaderAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &TreeDataGridColumnHeader) -> Self {
        Self {
            base: ContentControlAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &TreeDataGridColumnHeader) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }

    /// The owning column header.
    pub fn owner(&self) -> Ref<TreeDataGridColumnHeader> {
        ContentControlAutomationPeer::owner(self)
            .cast()
            .expect("The owner of the peer is a column header.")
    }
}
