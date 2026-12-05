//! Port of `Focus/FocusOnPointerMovedBehavior.cs`.

use spark_ui_base::input::{InputElement, PointerEventArgs};
use spark_ui_base::interactivity::{Interactive, RoutedEventHandlerToken};
use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StaticType, StyledElementImpl,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{StyledElementBehaviorImpl, StyledElementBehaviorOfT};
use std::cell::Cell;

/// Focuses the associated control when the pointer moves over it.
#[repr(C)]
pub struct FocusOnPointerMovedBehavior {
    base: StyledElementBehaviorOfT,
    // The handler added to the associated control (the reference removes its delegate).
    pointer_moved_handler: Cell<Option<RoutedEventHandlerToken>>,
}

spark_class!(FocusOnPointerMovedBehavior: StyledElementBehaviorOfT);
spark_class_info!(FocusOnPointerMovedBehavior {
    new: FocusOnPointerMovedBehavior::new
});
spark_ui_base::spark_impl_classes!(FocusOnPointerMovedBehavior: SparkObjectImpl, StyledElementImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for FocusOnPointerMovedBehavior {
        fn on_attached_to_visual_tree(this: &Self) {
            let Some(associated_object) = this.associated_object_as::<Control>() else {
                return;
            };

            let behavior = this.to_ref().downgrade();
            let handler = associated_object.add_handler(
                InputElement::pointer_moved_event(),
                move |_sender: &Interactive, _e: &PointerEventArgs| {
                    if let Some(behavior) = behavior.upgrade() {
                        behavior.pointer_moved();
                    }
                },
            );
            this.pointer_moved_handler.set(Some(handler));
        }

        fn on_detached_from_visual_tree(this: &Self) {
            let Some(associated_object) = this.associated_object_as::<Control>() else {
                return;
            };

            if let Some(handler) = this.pointer_moved_handler.take() {
                associated_object.remove_handler(InputElement::pointer_moved_event(), handler);
            }
        }
    }
}

impl FocusOnPointerMovedBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementBehaviorOfT::construct(<Control as StaticType>::TYPE),
            pointer_moved_handler: Cell::new(None),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    fn pointer_moved(&self) {
        let behavior = self.to_ref().downgrade();
        Dispatcher::ui_thread().post_local(
            move || {
                if let Some(associated_object) = behavior
                    .upgrade()
                    .and_then(|behavior| behavior.associated_object_as::<Control>())
                {
                    associated_object.focus();
                }
            },
            DispatcherPriority::DEFAULT,
        );
    }
}
