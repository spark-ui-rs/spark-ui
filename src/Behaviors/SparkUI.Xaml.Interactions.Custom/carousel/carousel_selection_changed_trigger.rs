//! Port of `Carousel/CarouselSelectionChangedTrigger.cs`.

use crate::{
    AttachedToVisualTreeTriggerBaseImpl, RoutedEventTriggerBase, RoutedEventTriggerBaseOfT,
    RoutedEventTriggerBaseOfTImpl,
};
use spark_ui_base::interactivity::{RoutedEvent, RoutingStrategies};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_controls::primitives::SelectingItemsControl;
use spark_ui_xaml_interactivity::{DisposingTriggerImpl, StyledElementBehaviorImpl};

/// Executes actions when the associated [`Carousel`](spark_ui_controls::Carousel) changes selection.
///
/// The [`SelectionChangedEventArgs`](spark_ui_controls::SelectionChangedEventArgs) of the event
/// are the parameter of the actions.
#[repr(C)]
pub struct CarouselSelectionChangedTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(CarouselSelectionChangedTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(CarouselSelectionChangedTrigger {
    new: CarouselSelectionChangedTrigger::new
});
spark_ui_base::spark_impl_classes!(
    CarouselSelectionChangedTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for CarouselSelectionChangedTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            SelectingItemsControl::selection_changed_event().as_routed_event()
        }
    }
}

impl CarouselSelectionChangedTrigger {
    /// The static constructor: the default routing strategies of the class.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<CarouselSelectionChangedTrigger>(RoutingStrategies::BUBBLE);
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
