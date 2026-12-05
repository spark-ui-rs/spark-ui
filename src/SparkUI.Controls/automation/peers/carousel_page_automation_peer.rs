use super::{
    AutomationControlType, AutomationPeerImpl, AutomationPeerImplExt, ControlAutomationPeer,
    ControlAutomationPeerImpl,
};
use crate::CarouselPage;
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::{instantiate, spark_class, Ref, SparkObjectImpl};

/// An automation peer which represents a [`CarouselPage`].
#[repr(C)]
pub struct CarouselPageAutomationPeer {
    base: ControlAutomationPeer,
}

spark_class!(CarouselPageAutomationPeer: ControlAutomationPeer);
spark_ui_base::spark_class_info!(CarouselPageAutomationPeer {});

impl SparkObjectImpl for CarouselPageAutomationPeer {}
impl ControlAutomationPeerImpl for CarouselPageAutomationPeer {}

impl AutomationPeerImpl for CarouselPageAutomationPeer {
    fn get_automation_control_type_core(_this: &Self) -> AutomationControlType {
        AutomationControlType::Pane
    }

    fn get_name_core(this: &Self) -> Option<String> {
        let mut result = Self::parent_get_name_core(this);

        if result.as_deref().is_none_or(str::is_empty) {
            result = this
                .owner()
                .header()
                .map(|header| ValueTypes::to_display_string(Some(&header)));
        }

        result
    }
}

impl CarouselPageAutomationPeer {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct(owner: &CarouselPage) -> Self {
        Self {
            base: ControlAutomationPeer::construct(owner),
        }
    }

    /// Initializes a new peer of `owner`.
    pub fn new(owner: &CarouselPage) -> Ref<Self> {
        instantiate(Self::construct(owner))
    }

    /// Gets the owning carousel page.
    pub fn owner(&self) -> Ref<CarouselPage> {
        ControlAutomationPeer::owner(self)
            .cast()
            .expect("The owner of the peer is a carousel page.")
    }
}
