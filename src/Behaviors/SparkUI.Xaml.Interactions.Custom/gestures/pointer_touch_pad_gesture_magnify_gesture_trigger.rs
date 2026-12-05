//! Port of `Gestures/PointerTouchPadGestureMagnifyGestureTrigger.cs`.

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

/// A trigger of [`InputElement::pointer_touch_pad_gesture_magnify_event`] (a magnify gesture of a touch pad): while the associated visual is in the
/// visual tree, the event runs the actions with its args (`PointerDeltaEventArgs`) as the parameter.
#[repr(C)]
pub struct PointerTouchPadGestureMagnifyGestureTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(PointerTouchPadGestureMagnifyGestureTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(PointerTouchPadGestureMagnifyGestureTrigger {
    new: PointerTouchPadGestureMagnifyGestureTrigger::new
});
spark_ui_base::spark_impl_classes!(
    PointerTouchPadGestureMagnifyGestureTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for PointerTouchPadGestureMagnifyGestureTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            InputElement::pointer_touch_pad_gesture_magnify_event().as_routed_event()
        }
    }
}

impl PointerTouchPadGestureMagnifyGestureTrigger {
    /// The static constructor: the default routing strategies of the class.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<PointerTouchPadGestureMagnifyGestureTrigger>(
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
