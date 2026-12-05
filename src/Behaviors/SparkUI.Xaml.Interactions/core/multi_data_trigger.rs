//! Port of `Core/MultiDataTrigger.cs`.

use super::MultiDataTriggerBehavior;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::StyledElementBehaviorImpl;

/// A behavior that performs actions when all bound data conditions are satisfied (the short name
/// of [`MultiDataTriggerBehavior`]).
#[repr(C)]
pub struct MultiDataTrigger {
    base: MultiDataTriggerBehavior,
}

spark_class!(MultiDataTrigger: MultiDataTriggerBehavior);
spark_class_info!(MultiDataTrigger {
    new: MultiDataTrigger::new
});
spark_ui_base::spark_impl_classes!(MultiDataTrigger: SparkObjectImpl, StyledElementImpl, StyledElementBehaviorImpl);

impl MultiDataTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: MultiDataTriggerBehavior::construct(),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
