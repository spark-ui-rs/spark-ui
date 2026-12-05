//! Port of `InputElement/Actions/ReleasePointerCaptureAction.cs`.

use super::super::pointer_event_args_of;
use spark_ui_base::input::InputElement;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{StyledElementAction, StyledElementActionImpl};

/// Releases the pointer capture.
#[repr(C)]
pub struct ReleasePointerCaptureAction {
    base: StyledElementAction,
}

spark_class!(ReleasePointerCaptureAction: StyledElementAction);
spark_class_info!(ReleasePointerCaptureAction {
    new: ReleasePointerCaptureAction::new
});
spark_ui_base::spark_impl_classes!(ReleasePointerCaptureAction: SparkObjectImpl, StyledElementImpl);

impl StyledElementActionImpl for ReleasePointerCaptureAction {
    /// Executes the action: the pointer of the pointer event args given as the parameter releases
    /// its capture.
    ///
    /// Returns null after executed.
    fn execute(
        _this: &Self,
        _sender: Option<&BoxedValue>,
        parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        let pointer_event_args = pointer_event_args_of(parameter)?;

        pointer_event_args
            .source()
            .and_then(|source| source.cast::<InputElement>())?;

        pointer_event_args.pointer().capture(None);

        None
    }
}

impl ReleasePointerCaptureAction {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementAction::construct(),
        }
    }

    /// Creates an action.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
