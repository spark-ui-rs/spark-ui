//! Port of `TextBox/TextBoxSelectAllTextBehavior.cs`.

use crate::{AttachedToVisualTreeBehavior, AttachedToVisualTreeBehaviorImpl};
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StaticType, StyledElementImpl,
};
use spark_ui_controls::TextBox;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Selects all the text of the associated [`TextBox`] when it is attached to the visual tree.
#[repr(C)]
pub struct TextBoxSelectAllTextBehavior {
    base: AttachedToVisualTreeBehavior,
}

spark_class!(TextBoxSelectAllTextBehavior: AttachedToVisualTreeBehavior);
spark_class_info!(TextBoxSelectAllTextBehavior {
    new: TextBoxSelectAllTextBehavior::new
});
spark_ui_base::spark_impl_classes!(
    TextBoxSelectAllTextBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
);

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for TextBoxSelectAllTextBehavior {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            if let Some(associated_object) = this.associated_object_as::<TextBox>() {
                associated_object.select_all();
            }

            DisposableAction::empty()
        }
    }
}

impl TextBoxSelectAllTextBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: AttachedToVisualTreeBehavior::construct(<TextBox as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
