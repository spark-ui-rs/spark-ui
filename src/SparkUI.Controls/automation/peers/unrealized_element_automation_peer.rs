use super::{AutomationPeer, AutomationPeerImpl};
use spark_ui_base::{spark_class, Rect, Ref, SparkObjectImpl};
use std::rc::Rc;

/// An automation peer which represents an unrealized element.
#[repr(C)]
pub struct UnrealizedElementAutomationPeer {
    base: AutomationPeer,
}

spark_class!(UnrealizedElementAutomationPeer: AutomationPeer);
spark_ui_base::spark_class_info!(UnrealizedElementAutomationPeer {});

impl SparkObjectImpl for UnrealizedElementAutomationPeer {}

impl AutomationPeerImpl for UnrealizedElementAutomationPeer {
    fn bring_into_view_core(this: &Self) {
        if let Some(parent) = this.get_parent() {
            parent.bring_into_view();
        }
    }

    fn get_bounding_rectangle_core(this: &Self) -> Rect {
        this.get_parent()
            .map(|parent| parent.get_bounding_rectangle())
            .unwrap_or_default()
    }

    fn get_or_create_children_core(_this: &Self) -> Rc<Vec<Ref<AutomationPeer>>> {
        Rc::new(Vec::new())
    }

    fn has_keyboard_focus_core(_this: &Self) -> bool {
        false
    }

    fn is_content_element_core(_this: &Self) -> bool {
        false
    }

    fn is_control_element_core(_this: &Self) -> bool {
        false
    }

    fn is_enabled_core(_this: &Self) -> bool {
        true
    }

    fn is_keyboard_focusable_core(_this: &Self) -> bool {
        false
    }

    fn set_focus_core(_this: &Self) {}

    fn show_context_menu_core(_this: &Self) -> bool {
        false
    }

    fn try_set_parent(_this: &Self, _parent: Option<Ref<AutomationPeer>>) -> bool {
        false
    }
}

impl UnrealizedElementAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    /// The class is abstract: it is the base of the peers of elements that
    /// have no control.
    pub fn construct() -> Self {
        Self {
            base: AutomationPeer::construct(),
        }
    }

    /// Sets the parent of the peer.
    pub fn set_parent(&self, parent: Option<Ref<AutomationPeer>>) {
        self.try_set_parent(parent);
    }
}
