use super::{
    AutomationPeerImpl, ControlAutomationPeerImpl, ItemsControlAutomationPeerImpl,
    SelectingItemsControlAutomationPeer, SelectingItemsControlAutomationPeerImpl,
};
use crate::ListBox;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};

/// An automation peer which represents a [`ListBox`].
#[repr(C)]
pub struct ListBoxAutomationPeer {
    base: SelectingItemsControlAutomationPeer,
}

spark_class!(ListBoxAutomationPeer: SelectingItemsControlAutomationPeer);
spark_ui_base::spark_class_info!(ListBoxAutomationPeer {});

impl SparkObjectImpl for ListBoxAutomationPeer {}
impl AutomationPeerImpl for ListBoxAutomationPeer {}
impl ControlAutomationPeerImpl for ListBoxAutomationPeer {}
impl ItemsControlAutomationPeerImpl for ListBoxAutomationPeer {}
impl SelectingItemsControlAutomationPeerImpl for ListBoxAutomationPeer {}

impl ListBoxAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &ListBox) -> Self {
        Self {
            base: SelectingItemsControlAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &ListBox) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }
}
