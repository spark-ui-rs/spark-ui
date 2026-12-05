//! Port of `Core/DataTrigger.cs`.

use super::DataTriggerBehavior;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::StyledElementBehaviorImpl;

/// A behavior that performs actions when the bound data meets a specified condition (the short
/// name of [`DataTriggerBehavior`]).
#[repr(C)]
pub struct DataTrigger {
    base: DataTriggerBehavior,
}

spark_class!(DataTrigger: DataTriggerBehavior);
spark_class_info!(DataTrigger {
    new: DataTrigger::new
});
spark_ui_base::spark_impl_classes!(DataTrigger: SparkObjectImpl, StyledElementImpl, StyledElementBehaviorImpl);

impl DataTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: DataTriggerBehavior::construct(),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
