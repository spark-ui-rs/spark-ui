//! Port of `InputElement/Triggers/KeyDownTrigger.cs`.

use crate::{
    AttachedToVisualTreeTriggerBaseImpl, RoutedEventTriggerBaseOfT, RoutedEventTriggerBaseOfTImpl,
};
use spark_ui_base::input::{InputElement, Key, KeyEventArgs, KeyGesture};
use spark_ui_base::interactivity::{IRoutedEventArgs, Interactive, RoutedEvent};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, Ref, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty,
};
use spark_ui_xaml_interactivity::{DisposingTriggerImpl, StyledElementBehaviorImpl};

/// A trigger of [`InputElement::key_down_event`]: runs the actions with the key args as the
/// parameter when the key or the key gesture is pressed (any key when neither is set).
#[repr(C)]
pub struct KeyDownTrigger {
    base: RoutedEventTriggerBaseOfT,
}

spark_class!(KeyDownTrigger: RoutedEventTriggerBaseOfT);
spark_class_info!(KeyDownTrigger {
    new: KeyDownTrigger::new
});
spark_ui_base::spark_impl_classes!(
    KeyDownTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
    AttachedToVisualTreeTriggerBaseImpl,
);

spark_properties! {
    impl KeyDownTrigger {
        /// Identifies the `Key` property.
        pub fn key_property() -> StyledProperty<Option<Key>> {
            SparkProperty::register::<KeyDownTrigger, _>("Key", None)
        }

        /// Identifies the `Gesture` property.
        pub fn gesture_property() -> StyledProperty<Option<KeyGesture>> {
            SparkProperty::register::<KeyDownTrigger, _>("Gesture", None)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl RoutedEventTriggerBaseOfTImpl for KeyDownTrigger {
        fn routed_event(_this: &Self) -> RoutedEvent {
            InputElement::key_down_event().as_routed_event()
        }

        fn handler(this: &Self, _sender: &Interactive, e: &dyn IRoutedEventArgs) {
            if !this.is_enabled() {
                return;
            }

            let Some(key_event) = e.downcast_ref::<KeyEventArgs>() else {
                return;
            };

            let is_key_set = this.is_set(Self::key_property());
            let is_gesture_set = this.is_set(Self::gesture_property());
            let key = this.key();
            let gesture = this.gesture();
            let have_key = is_key_set && key.is_some_and(|key| key_event.key == key);
            let have_gesture = is_gesture_set && gesture.is_some_and(|gesture| gesture.matches(Some(key_event)));

            if (!is_key_set && !is_gesture_set) || have_key || have_gesture {
                this.execute(e);
            }
        }
    }
}

impl KeyDownTrigger {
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

    /// Gets or sets the key that fires the trigger.
    pub fn key(&self) -> Option<Key> {
        self.get_value(Self::key_property())
    }

    pub fn set_key(&self, value: Option<Key>) {
        self.set_value(Self::key_property(), value)
    }

    /// Gets or sets the key gesture that fires the trigger.
    pub fn gesture(&self) -> Option<KeyGesture> {
        self.get_value(Self::gesture_property())
    }

    pub fn set_gesture(&self, value: Option<KeyGesture>) {
        self.set_value(Self::gesture_property(), value)
    }
}
