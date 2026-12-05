//! `Automation/Peers/TreeDataGridCellAutomationPeer.cs`: the automation peer of a cell.

use crate::primitives::{TreeDataGridCell, TreeDataGridTemplateCell, TreeDataGridTextCell};
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};
use spark_ui_controls::automation::peers::{
    AutomationControlType, AutomationPeerImpl, AutomationPeerImplExt, ControlAutomationPeer,
    ControlAutomationPeerImpl,
};

/// An automation peer which represents a [`TreeDataGridCell`].
#[repr(C)]
pub struct TreeDataGridCellAutomationPeer {
    base: ControlAutomationPeer,
}

spark_class!(TreeDataGridCellAutomationPeer: ControlAutomationPeer);
spark_ui_base::spark_class_info!(TreeDataGridCellAutomationPeer {});

impl SparkObjectImpl for TreeDataGridCellAutomationPeer {}

impl ControlAutomationPeerImpl for TreeDataGridCellAutomationPeer {}

impl AutomationPeerImpl for TreeDataGridCellAutomationPeer {
    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::Custom
    }

    fn is_content_element_core(_this: &Self) -> bool {
        true
    }

    fn is_control_element_core(_this: &Self) -> bool {
        true
    }

    fn get_name_core(this: &Self) -> Option<String> {
        let name = Self::parent_get_name_core(this);
        if name.as_deref().is_some_and(|name| !name.is_empty()) {
            return name;
        }

        let owner = this.owner();
        if let Some(text_cell) = owner.clone().cast::<TreeDataGridTextCell>() {
            return text_cell.value();
        }
        if let Some(template_cell) = owner.clone().cast::<TreeDataGridTemplateCell>() {
            return template_cell
                .content()
                .map(|content| ValueTypes::to_display_string(Some(&content)));
        }
        // `Owner.Model?.ToString()`: the text of the value of the cell's model.
        owner
            .model()
            .and_then(|model| model.value())
            .map(|value| ValueTypes::to_display_string(Some(&value)))
    }
}

impl TreeDataGridCellAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &TreeDataGridCell) -> Self {
        Self {
            base: ControlAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &TreeDataGridCell) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }

    /// The owning cell.
    pub fn owner(&self) -> Ref<TreeDataGridCell> {
        ControlAutomationPeer::owner(self)
            .cast()
            .expect("The owner of the peer is a cell.")
    }
}
