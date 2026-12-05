//! Port of `Core/EventTriggerBehavior.cs`.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{
    EventTriggerBase, EventTriggerBaseImpl, StyledElementBehaviorImpl,
};

/// A behavior that listens for a specified event on its source and executes its actions when that
/// event is fired.
///
/// The event is found by name on the source (see [`EventTriggerBase`]): a routed event of its
/// class, a plain event its markup metadata declares, or an event of the registry of event
/// handlers. The default event, `AttachedToVisualTree`, fires when a control without a parent is
/// attached to the visual tree.
#[repr(C)]
pub struct EventTriggerBehavior {
    base: EventTriggerBase,
}

spark_class!(EventTriggerBehavior: EventTriggerBase);
spark_class_info!(EventTriggerBehavior {
    new: EventTriggerBehavior::new
});
spark_ui_base::spark_impl_classes!(
    EventTriggerBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    EventTriggerBaseImpl
);

impl EventTriggerBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: EventTriggerBase::construct(),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
