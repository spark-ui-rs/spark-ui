//! Port of `ToolTips/ToolTipClosingTrigger.cs`.

use crate::{
    AttachedToVisualTreeTriggerBaseImpl, RoutedEventTrigger, RoutedEventTriggerBase,
    RoutedEventTriggerImpl,
};
use spark_ui_base::interactivity::{RoutedEvent, RoutingStrategies};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_controls::ToolTip;
use spark_ui_xaml_interactivity::{DisposingTriggerImpl, StyledElementBehaviorImpl};

/// Trigger that listens for the [`ToolTip::tool_tip_closing_event`].
///
/// The args of the event are the parameter of the actions.
#[repr(C)]
pub struct ToolTipClosingTrigger {
    base: RoutedEventTrigger,
}

spark_class!(ToolTipClosingTrigger: RoutedEventTrigger);
spark_class_info!(ToolTipClosingTrigger {
    new: ToolTipClosingTrigger::new
});
spark_ui_base::spark_impl_classes!(
    ToolTipClosingTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerImpl for ToolTipClosingTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            ToolTip::tool_tip_closing_event().as_routed_event()
        }
    }
}

impl ToolTipClosingTrigger {
    /// The static constructor: the event is raised on the trigger's element directly.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<ToolTipClosingTrigger>(RoutingStrategies::DIRECT);
    }

    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: RoutedEventTrigger::construct(),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
