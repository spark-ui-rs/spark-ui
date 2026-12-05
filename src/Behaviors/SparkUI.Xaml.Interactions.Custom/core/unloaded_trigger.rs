//! Port of `Core/UnloadedTrigger.cs`.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectImpl, StaticType,
    StyledElementImpl,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{
    Interaction, StyledElementBehaviorImpl, StyledElementTriggerOfT,
};
use std::rc::Rc;

/// A trigger that executes its actions when the associated control is unloaded.
///
/// The actions run with no parameter.
#[repr(C)]
pub struct UnloadedTrigger {
    base: StyledElementTriggerOfT,
}

spark_class!(UnloadedTrigger: StyledElementTriggerOfT);
spark_class_info!(UnloadedTrigger {
    new: UnloadedTrigger::new
});
spark_ui_base::spark_impl_classes!(UnloadedTrigger: SparkObjectImpl, StyledElementImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for UnloadedTrigger {
        fn on_unloaded(this: &Self) {
            this.execute(None);
        }
    }
}

impl UnloadedTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementTriggerOfT::construct(<Control as StaticType>::TYPE),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    fn execute(&self, parameter: Option<&BoxedValue>) {
        if !self.is_enabled() {
            return;
        }

        let sender = self
            .associated_object()
            .map(|associated_object| Rc::new(associated_object) as BoxedValue);
        Interaction::execute_actions(sender.as_ref(), self.actions().as_ref(), parameter);
    }
}
