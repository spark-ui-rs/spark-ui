//! Port of `InputElement/Triggers/TextInputMethodClientRequestedTrigger.cs`.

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

/// A trigger of [`InputElement::text_input_method_client_requested_event`] (the request of the client of an input method): while the associated visual is in the
/// visual tree, the event runs the actions with its args (`TextInputMethodClientRequestedEventArgs`) as the parameter.
#[repr(C)]
pub struct TextInputMethodClientRequestedTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(TextInputMethodClientRequestedTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(TextInputMethodClientRequestedTrigger {
    new: TextInputMethodClientRequestedTrigger::new
});
spark_ui_base::spark_impl_classes!(
    TextInputMethodClientRequestedTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for TextInputMethodClientRequestedTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            InputElement::text_input_method_client_requested_event().as_routed_event()
        }
    }
}

impl TextInputMethodClientRequestedTrigger {
    /// The static constructor: the default routing strategies of the class.
    fn static_constructor() {
        RoutedEventTriggerBase::event_routing_strategy_property()
            .override_default_value::<TextInputMethodClientRequestedTrigger>(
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
