//! Port of `Core/EventTrigger.cs`.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{
    EventTriggerBase, EventTriggerBaseImpl, StyledElementBehaviorImpl,
};

/// A behavior that listens for a specified event on its source and executes its actions when that
/// event is fired.
#[repr(C)]
pub struct EventTrigger {
    base: EventTriggerBase,
}

spark_class!(EventTrigger: EventTriggerBase);
spark_class_info!(EventTrigger {
    new: EventTrigger::new
});
spark_ui_base::spark_impl_classes!(
    EventTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    EventTriggerBaseImpl
);

impl EventTrigger {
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
