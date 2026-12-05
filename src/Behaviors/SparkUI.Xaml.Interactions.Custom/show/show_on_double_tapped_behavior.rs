//! Port of `Show/ShowOnDoubleTappedBehavior.cs`.

use crate::{AttachedToVisualTreeBehaviorImpl, ShowBehaviorBase};
use spark_ui_base::input::{InputElement, TappedEventArgs};
use spark_ui_base::interactivity::Interactive;
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// A behavior that allows to show control on double tapped event.
#[repr(C)]
pub struct ShowOnDoubleTappedBehavior {
    base: ShowBehaviorBase,
}

spark_class!(ShowOnDoubleTappedBehavior: ShowBehaviorBase);
spark_class_info!(ShowOnDoubleTappedBehavior {
    new: ShowOnDoubleTappedBehavior::new
});
spark_ui_base::spark_impl_classes!(
    ShowOnDoubleTappedBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
);

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for ShowOnDoubleTappedBehavior {
        /// Called when the behavior is attached to the visual tree.
        ///
        /// Returns a disposable that removes the event handler.
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            let Some(associated_object) = this.associated_object_as::<Control>() else {
                return DisposableAction::empty();
            };

            let behavior = this.to_ref().downgrade();
            associated_object.add_disposable_handler_with(
                InputElement::double_tapped_event(),
                move |_sender: &Interactive, _e: &TappedEventArgs| {
                    if let Some(behavior) = behavior.upgrade() {
                        behavior.show();
                    }
                },
                this.event_routing_strategy(),
                false,
            ).detach()
        }
    }
}

impl ShowOnDoubleTappedBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: ShowBehaviorBase::construct(),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
