//! Port of `Transitions/TransitionsChangedTrigger.cs`.

use spark_ui_base::animation::Transitions;
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectImpl, StaticType,
    StyledElementImpl,
};
use spark_ui_controls::Control;
use spark_ui_xaml_behaviors_animations::TransitionOperations;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingTrigger, DisposingTriggerImpl, Interaction,
    StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Executes actions whenever the transitions collection changes.
#[repr(C)]
pub struct TransitionsChangedTrigger {
    base: DisposingTrigger,
}

spark_class!(TransitionsChangedTrigger: DisposingTrigger);
spark_class_info!(TransitionsChangedTrigger {
    new: TransitionsChangedTrigger::new
});
spark_ui_base::spark_impl_classes!(
    TransitionsChangedTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
);

spark_ui_base::spark_overrides! {
    impl DisposingTriggerImpl for TransitionsChangedTrigger {
        fn on_attached_override(this: &Self) -> Rc<dyn IDisposable> {
            let Some(associated_object) = this.associated_object_as::<Control>() else {
                return DisposableAction::empty();
            };

            let trigger = this.to_ref().downgrade();
            TransitionOperations::observe(&associated_object, move |_transitions: Option<Transitions>| {
                let Some(trigger) = trigger.upgrade() else {
                    return;
                };
                Dispatcher::ui_thread().post_local(move || trigger.execute(None), DispatcherPriority::DEFAULT);
            })
        }
    }
}

impl TransitionsChangedTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: DisposingTrigger::construct(<Control as StaticType>::TYPE),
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

        let Some(associated_object) = self.associated_object() else {
            return;
        };

        let sender: BoxedValue = Rc::new(associated_object);
        Interaction::execute_actions(Some(&sender), self.actions().as_ref(), parameter);
    }
}
