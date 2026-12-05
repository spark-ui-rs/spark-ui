//! Port of `ToolTips/ToolTipOpeningTrigger.cs`.

use crate::{
    AttachedToVisualTreeTriggerBaseImpl, RoutedEventTriggerBase, RoutedEventTriggerBaseOfT,
    RoutedEventTriggerBaseOfTImpl,
};
use spark_ui_base::interactivity::{RoutedEvent, RoutingStrategies};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_controls::ToolTip;
use spark_ui_xaml_interactivity::{DisposingTriggerImpl, StyledElementBehaviorImpl};

/// Trigger that listens for the [`ToolTip::tool_tip_opening_event`].
///
/// The args of the event (`CancelRoutedEventArgs`) are the parameter of the actions.
#[repr(C)]
pub struct ToolTipOpeningTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(ToolTipOpeningTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(ToolTipOpeningTrigger {
    new: ToolTipOpeningTrigger::new
});
spark_ui_base::spark_impl_classes!(
    ToolTipOpeningTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for ToolTipOpeningTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            ToolTip::tool_tip_opening_event().as_routed_event()
        }
    }
}

impl ToolTipOpeningTrigger {
    /// The static constructor: the event is raised on the trigger's element directly.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<ToolTipOpeningTrigger>(RoutingStrategies::DIRECT);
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
