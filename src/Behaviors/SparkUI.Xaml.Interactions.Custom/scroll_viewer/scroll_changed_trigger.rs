//! Port of `ScrollViewer/ScrollChangedTrigger.cs`.

use crate::{
    AttachedToVisualTreeTriggerBaseImpl, RoutedEventTriggerBase, RoutedEventTriggerBaseOfT,
    RoutedEventTriggerBaseOfTImpl,
};
use spark_ui_base::interactivity::{RoutedEvent, RoutingStrategies};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_controls::ScrollViewer;
use spark_ui_xaml_interactivity::{DisposingTriggerImpl, StyledElementBehaviorImpl};

/// Executes actions when the [`ScrollViewer::scroll_changed_event`] event occurs.
///
/// The args of the event (`ScrollChangedEventArgs`) are the parameter of the actions.
#[repr(C)]
pub struct ScrollChangedTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(ScrollChangedTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(ScrollChangedTrigger {
    new: ScrollChangedTrigger::new
});
spark_ui_base::spark_impl_classes!(
    ScrollChangedTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for ScrollChangedTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            ScrollViewer::scroll_changed_event().as_routed_event()
        }
    }
}

impl ScrollChangedTrigger {
    /// The static constructor: the event bubbles to the trigger by default.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<ScrollChangedTrigger>(RoutingStrategies::BUBBLE);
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
