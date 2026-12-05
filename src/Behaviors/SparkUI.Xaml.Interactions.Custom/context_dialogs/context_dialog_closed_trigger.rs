//! Port of `ContextDialogs/ContextDialogClosedTrigger.cs`.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{
    EventTriggerBase, EventTriggerBaseImpl, StyledElementBehaviorImpl,
};

/// Trigger that listens for the `Closed` event of [`ContextDialogBehavior`](crate::ContextDialogBehavior).
///
/// The event trigger finds the event by name in the markup metadata of its source (usually the
/// behavior, given as its source object).
#[repr(C)]
pub struct ContextDialogClosedTrigger {
    base: EventTriggerBase,
}

spark_class!(ContextDialogClosedTrigger: EventTriggerBase);
spark_class_info!(ContextDialogClosedTrigger {
    new: ContextDialogClosedTrigger::new
});
spark_ui_base::spark_impl_classes!(
    ContextDialogClosedTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    EventTriggerBaseImpl,
);

impl ContextDialogClosedTrigger {
    /// The static constructor: the default event name of the class.
    fn static_constructor() {
        EventTriggerBase::event_name_property()
            .override_default_value::<ContextDialogClosedTrigger>(Some("Closed".to_string()));
    }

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
