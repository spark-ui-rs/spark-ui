use super::ToolPinItemControl;
use crate::automation::peers::ToolPinnedControlAutomationPeer;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::{LayoutableImpl, Orientation};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_properties, BoxedValue,
    Ref, SparkObjectImpl, SparkProperty, StyledElementImpl, StyledProperty, TypeInfo, VisualImpl,
};
use spark_ui_controls::automation::peers::AutomationPeer;
use spark_ui_controls::generators::RecycleKey;
use spark_ui_controls::primitives::TemplatedControlImpl;
use spark_ui_controls::{
    Control, ControlImpl, ItemsControl, ItemsControlImpl, ItemsControlImplExt,
};

/// The strip of pinned tools beside a dock root.
///
/// Every item is shown in a `ToolPinItemControl`. A container takes the strip's `Orientation`
/// when it is created and again whenever it is prepared for an item. Changing the strip's
/// orientation does not touch containers that already exist.
#[repr(C)]
pub struct ToolPinnedControl {
    base: ItemsControl,
}
spark_class!(ToolPinnedControl:ItemsControl);
spark_class_info!(ToolPinnedControl {
    new: ToolPinnedControl::new
});
spark_impl_classes!(
    ToolPinnedControl:
    SparkObjectImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    TemplatedControlImpl
);

spark_properties! {impl ToolPinnedControl {
    /// The axis along which the pins are laid out; vertical unless set.
    pub fn orientation_property() -> StyledProperty<Orientation> {
        SparkProperty::register::<Self, Orientation>("Orientation", Orientation::Vertical)
    }
}}

impl ToolPinnedControl {
    /// The state a subclass embeds as its base.
    pub fn construct() -> Self {
        Self {
            base: ItemsControl::construct(),
        }
    }

    /// An empty strip with a vertical orientation.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// The current orientation.
    pub fn orientation(&self) -> Orientation {
        self.get_value(Self::orientation_property())
    }

    /// Replaces the orientation. Containers that already exist keep theirs until they are
    /// prepared again.
    pub fn set_orientation(&self, value: Orientation) {
        self.set_value(Self::orientation_property(), value);
    }

    fn align(&self, pin: &ToolPinItemControl) {
        pin.set_orientation(self.orientation());
    }
}

impl StyledElementImpl for ToolPinnedControl {
    fn style_key_override(_strip: &Self) -> &'static TypeInfo {
        Self::TYPE
    }
}

impl ControlImpl for ToolPinnedControl {
    fn on_create_automation_peer(strip: &Self) -> Ref<AutomationPeer> {
        ToolPinnedControlAutomationPeer::new(strip).upcast()
    }
}

impl ItemsControlImpl for ToolPinnedControl {
    fn needs_container_override(
        strip: &Self,
        content: &Option<BoxedValue>,
        _position: i32,
    ) -> (bool, Option<RecycleKey>) {
        strip.needs_container::<ToolPinItemControl>(content)
    }

    fn create_container_for_item_override(
        strip: &Self,
        _content: &Option<BoxedValue>,
        _position: i32,
        _reuse: Option<RecycleKey>,
    ) -> Ref<Control> {
        let pin = ToolPinItemControl::new();
        strip.align(&pin);
        pin.upcast()
    }

    fn prepare_container_for_item_override(
        strip: &Self,
        host: &Ref<Control>,
        content: &Option<BoxedValue>,
        position: i32,
    ) {
        Self::parent_prepare_container_for_item_override(strip, host, content, position);
        if let Some(pin) = host.cast::<ToolPinItemControl>() {
            strip.align(&pin);
        }
    }
}
