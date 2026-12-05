//! Port of `Focus/FocusOnAttachedBehavior.cs`.

use crate::{AttachedToVisualTreeBehaviorImpl, FocusBehaviorBase, FocusBehaviorBaseImpl};
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Focuses the associated control when it is attached to the visual tree.
#[repr(C)]
pub struct FocusOnAttachedBehavior {
    base: FocusBehaviorBase,
}

spark_class!(FocusOnAttachedBehavior: FocusBehaviorBase);
spark_class_info!(FocusOnAttachedBehavior {
    new: FocusOnAttachedBehavior::new
});
spark_ui_base::spark_impl_classes!(
    FocusOnAttachedBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
    FocusBehaviorBaseImpl,
);

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for FocusOnAttachedBehavior {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            this.focus();

            DisposableAction::empty()
        }
    }
}

impl FocusOnAttachedBehavior {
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
