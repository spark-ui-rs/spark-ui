//! Port of `ListBox/ListBoxUnselectAllBehavior.cs`.

use crate::{AttachedToVisualTreeBehavior, AttachedToVisualTreeBehaviorImpl};
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StaticType, StyledElementImpl,
};
use spark_ui_controls::ListBox;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Unselects all the items of the associated [`ListBox`] when it is attached to the visual tree.
#[repr(C)]
pub struct ListBoxUnselectAllBehavior {
    base: AttachedToVisualTreeBehavior,
}

spark_class!(ListBoxUnselectAllBehavior: AttachedToVisualTreeBehavior);
spark_class_info!(ListBoxUnselectAllBehavior {
    new: ListBoxUnselectAllBehavior::new
});
spark_ui_base::spark_impl_classes!(
    ListBoxUnselectAllBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
);

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for ListBoxUnselectAllBehavior {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            if let Some(associated_object) = this.associated_object_as::<ListBox>() {
                associated_object.unselect_all();
            }

            DisposableAction::empty()
        }
    }
}

impl ListBoxUnselectAllBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: AttachedToVisualTreeBehavior::construct(<ListBox as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
