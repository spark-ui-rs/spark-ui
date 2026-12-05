//! Port of `InputElement/Triggers/PointerMovedTrigger.cs`.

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

/// A trigger of [`InputElement::pointer_moved_event`] (a pointer moving over the element): while the associated visual is in the
/// visual tree, the event runs the actions with its args (`PointerEventArgs`) as the parameter.
#[repr(C)]
pub struct PointerMovedTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(PointerMovedTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(PointerMovedTrigger {
    new: PointerMovedTrigger::new
});
spark_ui_base::spark_impl_classes!(
    PointerMovedTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for PointerMovedTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            InputElement::pointer_moved_event().as_routed_event()
        }
    }
}

impl PointerMovedTrigger {
    /// The static constructor: the default routing strategies of the class.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<PointerMovedTrigger>(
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
