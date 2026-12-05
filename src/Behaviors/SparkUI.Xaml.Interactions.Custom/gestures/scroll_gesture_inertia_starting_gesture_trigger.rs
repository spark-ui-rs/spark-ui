//! Port of `Gestures/ScrollGestureInertiaStartingGestureTrigger.cs`.

use crate::{
    AttachedToVisualTreeTriggerBaseImpl, RoutedEventTriggerBase, RoutedEventTriggerBaseOfT,
    RoutedEventTriggerBaseOfTImpl,
};
use spark_ui_base::input::InputElement;
use spark_ui_base::interactivity::{RoutedEvent, RoutingStrategies};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{DisposingTriggerImpl, StyledElementBehaviorImpl};

/// A trigger of [`InputElement::scroll_gesture_inertia_starting_event`] (the start of the inertia of a scroll gesture): while the associated visual is in the
/// visual tree, the event runs the actions with its args (`ScrollGestureInertiaStartingEventArgs`) as the parameter.
#[repr(C)]
pub struct ScrollGestureInertiaStartingGestureTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(ScrollGestureInertiaStartingGestureTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(ScrollGestureInertiaStartingGestureTrigger {
    new: ScrollGestureInertiaStartingGestureTrigger::new
});
spark_ui_base::spark_impl_classes!(
    ScrollGestureInertiaStartingGestureTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for ScrollGestureInertiaStartingGestureTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            InputElement::scroll_gesture_inertia_starting_event().as_routed_event()
        }
    }
}

impl ScrollGestureInertiaStartingGestureTrigger {
    /// The static constructor: the default routing strategies of the class.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<ScrollGestureInertiaStartingGestureTrigger>(
            RoutingStrategies::BUBBLE,
        );
    }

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
