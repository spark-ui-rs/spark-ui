//! Port of `Automation/Triggers/AutomationNameChangedTrigger.cs`.

use spark_ui_base::reactive::{IDisposable, ObservableExt};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectExtensions,
    SparkObjectImpl, StaticType, StyledElementImpl,
};
use spark_ui_controls::automation::AutomationProperties;
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingTrigger, DisposingTriggerImpl, Interaction,
    StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Executes actions when the `AutomationProperties.Name` property of the associated control
/// changes (and once when the trigger is attached, as the observable of the property starts with
/// its current value).
#[repr(C)]
pub struct AutomationNameChangedTrigger {
    base: DisposingTrigger,
}

spark_class!(AutomationNameChangedTrigger: DisposingTrigger);
spark_class_info!(AutomationNameChangedTrigger {
    new: AutomationNameChangedTrigger::new
});
spark_ui_base::spark_impl_classes!(
    AutomationNameChangedTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
);

spark_ui_base::spark_overrides! {
    impl DisposingTriggerImpl for AutomationNameChangedTrigger {
        fn on_attached_override(this: &Self) -> Rc<dyn IDisposable> {
            let Some(associated_object) = this.associated_object_as::<Control>() else {
                return DisposableAction::empty();
            };

            let trigger = this.to_ref().downgrade();
            SparkObjectExtensions::get_observable(&*associated_object as &spark_ui_base::SparkObject, AutomationProperties::name_property()).subscribe_fn(
                move |_name: Option<String>| {
                    if let Some(trigger) = trigger.upgrade() {
                        trigger.execute();
                    }
                },
            )
        }
    }
}

impl AutomationNameChangedTrigger {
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

    fn execute(&self) {
        if !self.is_enabled() {
            return;
        }

        let sender = self
            .associated_object()
            .map(|associated_object| Rc::new(associated_object) as BoxedValue);
        Interaction::execute_actions(sender.as_ref(), self.actions().as_ref(), None);
    }
}
