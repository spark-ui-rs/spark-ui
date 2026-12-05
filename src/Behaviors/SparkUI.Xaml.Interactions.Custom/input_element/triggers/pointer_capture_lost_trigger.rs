//! Port of `InputElement/Triggers/PointerCaptureLostTrigger.cs`.

use crate::{
    AttachedToVisualTreeTriggerBaseImpl, RoutedEventTriggerBaseOfT, RoutedEventTriggerBaseOfTImpl,
};
use spark_ui_base::input::InputElement;
use spark_ui_base::interactivity::RoutedEvent;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{DisposingTriggerImpl, StyledElementBehaviorImpl};

/// A trigger of [`InputElement::pointer_capture_lost_event`] (the loss of the capture of a pointer): while the associated visual is in the
/// visual tree, the event runs the actions with its args (`PointerCaptureLostEventArgs`) as the parameter.
#[repr(C)]
pub struct PointerCaptureLostTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(PointerCaptureLostTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(PointerCaptureLostTrigger {
    new: PointerCaptureLostTrigger::new
});
spark_ui_base::spark_impl_classes!(
    PointerCaptureLostTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for PointerCaptureLostTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            InputElement::pointer_capture_lost_event().as_routed_event()
        }
    }
}

impl PointerCaptureLostTrigger {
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
