//! Port of `ExecuteCommand/ExecuteCommandOnPointerTouchPadGestureSwipeBehavior.cs`.

use crate::{
    AttachedToVisualTreeBehaviorImpl, ExecuteCommandBehaviorBaseImpl,
    ExecuteCommandRoutedEventBehaviorBase,
};
use spark_ui_base::input::InputElement;
use spark_ui_base::interactivity::{IRoutedEventArgs, Interactive, RouteHandler};
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl, WeakRef,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// A behavior that executes its command when the [`InputElement::pointer_touch_pad_gesture_swipe_event`] of its
/// source control (the [`source_control`](crate::ExecuteCommandBehaviorBase::source_control), or
/// the associated control) is raised and not yet handled.
#[repr(C)]
pub struct ExecuteCommandOnPointerTouchPadGestureSwipeBehavior {
    base: ExecuteCommandRoutedEventBehaviorBase,
}

spark_class!(ExecuteCommandOnPointerTouchPadGestureSwipeBehavior: ExecuteCommandRoutedEventBehaviorBase);
spark_class_info!(ExecuteCommandOnPointerTouchPadGestureSwipeBehavior {
    new: ExecuteCommandOnPointerTouchPadGestureSwipeBehavior::new
});
spark_ui_base::spark_impl_classes!(
    ExecuteCommandOnPointerTouchPadGestureSwipeBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
    ExecuteCommandBehaviorBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for ExecuteCommandOnPointerTouchPadGestureSwipeBehavior {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            let control = this.source_control().or_else(|| this.associated_object_as::<Control>());
            let Some(control) = control else {
                return DisposableAction::empty();
            };

            let behavior: WeakRef<ExecuteCommandOnPointerTouchPadGestureSwipeBehavior> = this.to_ref().downgrade();
            let handler: RouteHandler = Rc::new(move |sender: &Interactive, e: &dyn IRoutedEventArgs| {
                if let Some(behavior) = behavior.upgrade() {
                    behavior.on_pointer_touch_pad_gesture_swipe(sender, e);
                }
            });
            let token = control.add_route_handler(
                InputElement::pointer_touch_pad_gesture_swipe_event(),
                handler,
                this.event_routing_strategy(),
                false,
            );

            let control = control.downgrade();
            DisposableAction::create(move || {
                if let Some(control) = control.upgrade() {
                    control.remove_handler(InputElement::pointer_touch_pad_gesture_swipe_event(), token);
                }
            })
        }
    }
}

impl ExecuteCommandOnPointerTouchPadGestureSwipeBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: ExecuteCommandRoutedEventBehaviorBase::construct(),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    fn on_pointer_touch_pad_gesture_swipe(&self, _sender: &Interactive, e: &dyn IRoutedEventArgs) {
        if e.handled() {
            return;
        }

        if self.execute_command() {
            e.set_handled(self.mark_as_handled());
        }
    }
}
