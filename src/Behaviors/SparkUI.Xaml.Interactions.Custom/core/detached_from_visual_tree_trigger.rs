//! Port of `Core/DetachedFromVisualTreeTrigger.cs`.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectImpl, StaticType,
    StyledElementImpl, Visual,
};
use spark_ui_xaml_interactivity::{
    Interaction, StyledElementBehaviorImpl, StyledElementTriggerOfT,
};
use std::rc::Rc;

/// A trigger that executes its actions when the associated object is detached from the visual tree.
///
/// The actions run with no parameter.
#[repr(C)]
pub struct DetachedFromVisualTreeTrigger {
    base: StyledElementTriggerOfT,
}

spark_class!(DetachedFromVisualTreeTrigger: StyledElementTriggerOfT);
spark_class_info!(DetachedFromVisualTreeTrigger {
    new: DetachedFromVisualTreeTrigger::new
});
spark_ui_base::spark_impl_classes!(DetachedFromVisualTreeTrigger: SparkObjectImpl, StyledElementImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for DetachedFromVisualTreeTrigger {
        fn on_detached_from_visual_tree(this: &Self) {
            this.execute(None);
        }
    }
}

impl DetachedFromVisualTreeTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementTriggerOfT::construct(<Visual as StaticType>::TYPE),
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
