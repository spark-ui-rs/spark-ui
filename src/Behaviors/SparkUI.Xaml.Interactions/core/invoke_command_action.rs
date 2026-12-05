//! Port of `Core/InvokeCommandAction.cs`.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{InvokeCommandActionBase, StyledElementActionImpl};
use std::rc::Rc;

/// Executes a specified command (`ICommand`) when invoked.
#[repr(C)]
pub struct InvokeCommandAction {
    base: InvokeCommandActionBase,
}

spark_class!(InvokeCommandAction: InvokeCommandActionBase);
spark_class_info!(InvokeCommandAction {
    new: InvokeCommandAction::new
});
spark_ui_base::spark_impl_classes!(InvokeCommandAction: SparkObjectImpl, StyledElementImpl);

impl StyledElementActionImpl for InvokeCommandAction {
    /// Executes the action.
    ///
    /// `sender` is the object that is passed to the action by the behavior. Generally this is the
    /// associated object of the behavior or a target object. The value of `parameter` is
    /// determined by the caller.
    ///
    /// Returns true if the command is successfully executed; else false.
    fn execute(
        this: &Self,
        _sender: Option<&BoxedValue>,
        parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        let command = this.command();
        let Some(command) = command.filter(|_| this.is_enabled()) else {
            return Some(Rc::new(false));
        };

        let resolved_parameter = this.resolve_parameter(parameter);

        if !command.can_execute(resolved_parameter.as_ref()) {
            return Some(Rc::new(false));
        }

        command.execute(resolved_parameter.as_ref());

        Some(Rc::new(true))
    }
}

impl InvokeCommandAction {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: InvokeCommandActionBase::construct(),
        }
    }

    /// Creates an action.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
