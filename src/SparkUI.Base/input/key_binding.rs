use super::{ICommand, KeyEventArgs, KeyGesture};
use crate::{
    instantiate, spark_class, spark_impl_classes, spark_property, BoxedValue, Ref, SparkObject,
    SparkObjectImpl, SparkProperty, StyledProperty,
};
use std::rc::Rc;

/// Binds a key gesture to a command.
#[repr(C)]
pub struct KeyBinding {
    base: SparkObject,
}

spark_class!(KeyBinding: SparkObject);
crate::spark_class_info!(KeyBinding {
    new: KeyBinding::new
});
spark_impl_classes!(KeyBinding: SparkObjectImpl);

crate::spark_properties! { impl KeyBinding {
    spark_property!(
        /// Defines the `Command` property.
        pub fn command_property() -> StyledProperty<Option<Rc<dyn ICommand>>> {
            SparkProperty::register::<KeyBinding, _>("Command", None)
        }
    );

    spark_property!(
        /// Defines the `CommandParameter` property.
        pub fn command_parameter_property() -> StyledProperty<Option<BoxedValue>> {
            SparkProperty::register::<KeyBinding, _>("CommandParameter", None)
        }
    );

    spark_property!(
        /// Defines the `Gesture` property.
        pub fn gesture_property() -> StyledProperty<Option<KeyGesture>> {
            SparkProperty::register::<KeyBinding, _>("Gesture", None)
        }
    );
} }

impl KeyBinding {
    /// Creates the class data; see [`SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// The command invoked by the binding.
    pub fn command(&self) -> Option<Rc<dyn ICommand>> {
        self.get_value(Self::command_property())
    }

    pub fn set_command(&self, value: Option<Rc<dyn ICommand>>) {
        self.set_value(Self::command_property(), value)
    }

    /// The parameter passed to the command.
    pub fn command_parameter(&self) -> Option<BoxedValue> {
        self.get_value(Self::command_parameter_property())
    }

    pub fn set_command_parameter(&self, value: Option<BoxedValue>) {
        self.set_value(Self::command_parameter_property(), value)
    }

    /// The key gesture that invokes the command.
    pub fn gesture(&self) -> Option<KeyGesture> {
        self.get_value(Self::gesture_property())
    }

    pub fn set_gesture(&self, value: Option<KeyGesture>) {
        self.set_value(Self::gesture_property(), value)
    }

    /// Executes the command and marks the event handled, if the event
    /// matches the gesture and the command can execute.
    pub fn try_handle(&self, args: &KeyEventArgs) {
        if self
            .gesture()
            .is_some_and(|gesture| gesture.matches(Some(args)))
        {
            if let Some(command) = self.command() {
                let parameter = self.command_parameter();
                if command.can_execute(parameter.as_ref()) {
                    args.set_handled(true);
                    command.execute(parameter.as_ref());
                }
            }
        }
    }
}
