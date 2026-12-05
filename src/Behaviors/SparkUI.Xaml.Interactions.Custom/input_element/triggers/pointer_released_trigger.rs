//! Port of `InputElement/Triggers/PointerReleasedTrigger.cs`.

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

/// A trigger of [`InputElement::pointer_released_event`] (a release of a pointer): while the associated visual is in the
/// visual tree, the event runs the actions with its args (`PointerReleasedEventArgs`) as the parameter.
#[repr(C)]
pub struct PointerReleasedTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(PointerReleasedTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(PointerReleasedTrigger {
    new: PointerReleasedTrigger::new
});
spark_ui_base::spark_impl_classes!(
    PointerReleasedTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for PointerReleasedTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            InputElement::pointer_released_event().as_routed_event()
        }
    }
}

impl PointerReleasedTrigger {
    /// The static constructor: the default routing strategies of the class.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<PointerReleasedTrigger>(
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
