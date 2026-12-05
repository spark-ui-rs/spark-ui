//! Port of `Core/DataContextChangedTrigger.cs`.

use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectImpl, StaticType,
    StyledElement, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{
    Interaction, StyledElementBehaviorImpl, StyledElementTriggerOfT,
};
use std::rc::Rc;

/// A trigger that executes its actions when the data context of the associated object changed.
///
/// The actions run in a job of the dispatcher, with no parameter.
#[repr(C)]
pub struct DataContextChangedTrigger {
    base: StyledElementTriggerOfT,
}

spark_class!(DataContextChangedTrigger: StyledElementTriggerOfT);
spark_class_info!(DataContextChangedTrigger {
    new: DataContextChangedTrigger::new
});
spark_ui_base::spark_impl_classes!(DataContextChangedTrigger: SparkObjectImpl, StyledElementImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for DataContextChangedTrigger {
        fn on_data_context_changed_event(this: &Self) {
            let trigger: Ref<Self> = this.to_ref();
            Dispatcher::ui_thread().post_local(move || trigger.execute(None), DispatcherPriority::DEFAULT);
        }
    }
}

impl DataContextChangedTrigger {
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
