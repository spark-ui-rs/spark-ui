//! Port of `InputElement/Triggers/PointerEnteredTrigger.cs`.

use crate::{
    AttachedToVisualTreeTriggerBaseImpl, RoutedEventTriggerBaseOfT, RoutedEventTriggerBaseOfTImpl,
};
use spark_ui_base::input::InputElement;
use spark_ui_base::interactivity::RoutedEvent;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{DisposingTriggerImpl, StyledElementBehaviorImpl};

/// A trigger of [`InputElement::pointer_entered_event`] (a pointer entering the element): while the associated visual is in the
/// visual tree, the event runs the actions with its args (`PointerEventArgs`) as the parameter.
#[repr(C)]
pub struct PointerEnteredTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(PointerEnteredTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(PointerEnteredTrigger {
    new: PointerEnteredTrigger::new
});
spark_ui_base::spark_impl_classes!(
    PointerEnteredTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for PointerEnteredTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            InputElement::pointer_entered_event().as_routed_event()
        }
    }
}

impl PointerEnteredTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: RoutedEventTriggerBaseOfT::construct(),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
