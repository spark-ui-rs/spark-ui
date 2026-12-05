//! Port of `Core/AttachedToLogicalTreeTrigger.cs`.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectImpl, StaticType,
    StyledElement, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{
    Interaction, StyledElementBehaviorImpl, StyledElementTriggerOfT,
};
use std::rc::Rc;

/// A trigger that executes its actions when the associated object is attached to the logical tree.
///
/// The actions run with no parameter.
#[repr(C)]
pub struct AttachedToLogicalTreeTrigger {
    base: StyledElementTriggerOfT,
}

spark_class!(AttachedToLogicalTreeTrigger: StyledElementTriggerOfT);
spark_class_info!(AttachedToLogicalTreeTrigger {
    new: AttachedToLogicalTreeTrigger::new
});
spark_ui_base::spark_impl_classes!(AttachedToLogicalTreeTrigger: SparkObjectImpl, StyledElementImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for AttachedToLogicalTreeTrigger {
        fn on_attached_to_logical_tree_event(this: &Self) {
            this.execute(None);
        }
    }
}

impl AttachedToLogicalTreeTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementTriggerOfT::construct(<StyledElement as StaticType>::TYPE),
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
