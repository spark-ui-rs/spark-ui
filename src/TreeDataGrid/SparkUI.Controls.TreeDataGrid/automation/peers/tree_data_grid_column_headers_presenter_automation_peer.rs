//! `Automation/Peers/TreeDataGridColumnHeadersPresenterAutomationPeer.cs`: the automation peer of
//! the presenter of the column headers.

use crate::primitives::TreeDataGridColumnHeadersPresenter;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};
use spark_ui_controls::automation::peers::{
    AutomationControlType, AutomationPeerImpl, ControlAutomationPeer, ControlAutomationPeerImpl,
};

/// An automation peer which represents a [`TreeDataGridColumnHeadersPresenter`].
#[repr(C)]
pub struct TreeDataGridColumnHeadersPresenterAutomationPeer {
    base: ControlAutomationPeer,
}

spark_class!(TreeDataGridColumnHeadersPresenterAutomationPeer: ControlAutomationPeer);
spark_ui_base::spark_class_info!(TreeDataGridColumnHeadersPresenterAutomationPeer {});

impl SparkObjectImpl for TreeDataGridColumnHeadersPresenterAutomationPeer {}

impl ControlAutomationPeerImpl for TreeDataGridColumnHeadersPresenterAutomationPeer {}

impl AutomationPeerImpl for TreeDataGridColumnHeadersPresenterAutomationPeer {
    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::Header
    }

    fn is_content_element_core(_this: &Self) -> bool {
        false
    }

    fn is_control_element_core(_this: &Self) -> bool {
        true
    }
}

impl TreeDataGridColumnHeadersPresenterAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &TreeDataGridColumnHeadersPresenter) -> Self {
        Self {
            base: ControlAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &TreeDataGridColumnHeadersPresenter) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }

    /// The owning presenter.
    pub fn owner(&self) -> Ref<TreeDataGridColumnHeadersPresenter> {
        ControlAutomationPeer::owner(self)
            .cast()
            .expect("The owner of the peer is a column headers presenter.")
    }
}
