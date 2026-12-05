//! Port of `ExecuteCommand/ExecuteCommandOnActivatedBehavior.cs`.

use crate::{
    AttachedToVisualTreeBehaviorImpl, ExecuteCommandBehaviorBase, ExecuteCommandBehaviorBaseImpl,
};
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl, WeakRef,
};
use spark_ui_controls::{Application, Window};
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// A behavior that executes its command when the main window of the application (or the
/// [`source_control`](ExecuteCommandBehaviorBase::source_control) when it is a window) is
/// activated, in an application with a classic desktop lifetime.
#[repr(C)]
pub struct ExecuteCommandOnActivatedBehavior {
    base: ExecuteCommandBehaviorBase,
}

spark_class!(ExecuteCommandOnActivatedBehavior: ExecuteCommandBehaviorBase);
spark_class_info!(ExecuteCommandOnActivatedBehavior {
    new: ExecuteCommandOnActivatedBehavior::new
});
spark_ui_base::spark_impl_classes!(
    ExecuteCommandOnActivatedBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
    ExecuteCommandBehaviorBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for ExecuteCommandOnActivatedBehavior {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            let lifetime = Application::current().and_then(|application| application.application_lifetime());
            let main_window = lifetime.as_ref().and_then(|lifetime| {
                lifetime.as_classic_desktop_style_application_lifetime().map(|lifetime| {
                    this.source_control()
                        .and_then(|source_control| source_control.cast::<Window>())
                        .or_else(|| lifetime.main_window())
                })
            });

            if let Some(Some(main_window)) = main_window {
                let behavior: WeakRef<ExecuteCommandOnActivatedBehavior> = this.to_ref().downgrade();
                return main_window.activated(move || {
                    if let Some(behavior) = behavior.upgrade() {
                        behavior.window_on_activated();
                    }
                }).detach();
            }

            DisposableAction::empty()
        }
    }
}

impl ExecuteCommandOnActivatedBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: ExecuteCommandBehaviorBase::construct(),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    fn window_on_activated(&self) {
        self.execute_command();
    }
}
