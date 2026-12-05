//! Port of `Focus/FocusOnVisibleBehavior.cs`.

use crate::{AttachedToVisualTreeBehaviorImpl, FocusBehaviorBase, FocusBehaviorBaseImpl};
use spark_ui_base::reactive::{IDisposable, ObservableExt};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObject, SparkObjectExtensions,
    SparkObjectImpl, StyledElementImpl, Visual,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Focuses the associated control when it is attached to the visual tree while visible, and each
/// time it becomes visible.
#[repr(C)]
pub struct FocusOnVisibleBehavior {
    base: FocusBehaviorBase,
}

spark_class!(FocusOnVisibleBehavior: FocusBehaviorBase);
spark_class_info!(FocusOnVisibleBehavior {
    new: FocusOnVisibleBehavior::new
});
spark_ui_base::spark_impl_classes!(
    FocusOnVisibleBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
    FocusBehaviorBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for FocusOnVisibleBehavior {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            let Some(associated_object) = this.associated_object_as::<Control>() else {
                return DisposableAction::empty();
            };

            if associated_object.is_visible() {
                this.focus();
            }

            let behavior = this.to_ref().downgrade();
            let source: &SparkObject = &associated_object;
            SparkObjectExtensions::get_observable(source, Visual::is_visible_property()).subscribe_fn(
                move |visible: bool| {
                    if visible {
                        if let Some(behavior) = behavior.upgrade() {
                            behavior.focus();
                        }
                    }
                },
            )
        }
    }
}

impl FocusOnVisibleBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: FocusBehaviorBase::construct(),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
