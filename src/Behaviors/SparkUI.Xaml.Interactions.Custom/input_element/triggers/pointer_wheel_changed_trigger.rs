//! Port of `InputElement/Triggers/PointerWheelChangedTrigger.cs`.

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

/// A trigger of [`InputElement::pointer_wheel_changed_event`] (a turn of the mouse wheel): while the associated visual is in the
/// visual tree, the event runs the actions with its args (`PointerWheelEventArgs`) as the parameter.
#[repr(C)]
pub struct PointerWheelChangedTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(PointerWheelChangedTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(PointerWheelChangedTrigger {
    new: PointerWheelChangedTrigger::new
});
spark_ui_base::spark_impl_classes!(
    PointerWheelChangedTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for PointerWheelChangedTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            InputElement::pointer_wheel_changed_event().as_routed_event()
        }
    }
}

impl PointerWheelChangedTrigger {
    /// The static constructor: the default routing strategies of the class.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<PointerWheelChangedTrigger>(
                RoutingStrategies::TUNNEL | RoutingStrategies::BUBBLE,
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
