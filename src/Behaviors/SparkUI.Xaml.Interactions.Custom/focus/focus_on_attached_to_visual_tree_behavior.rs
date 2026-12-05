//! Port of `Focus/FocusOnAttachedToVisualTreeBehavior.cs`.

use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StaticType, StyledElementImpl,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{StyledElementBehaviorImpl, StyledElementBehaviorOfT};

/// Focuses the associated control when it is attached to the visual tree.
#[repr(C)]
pub struct FocusOnAttachedToVisualTreeBehavior {
    base: StyledElementBehaviorOfT,
}

spark_class!(FocusOnAttachedToVisualTreeBehavior: StyledElementBehaviorOfT);
spark_class_info!(FocusOnAttachedToVisualTreeBehavior {
    new: FocusOnAttachedToVisualTreeBehavior::new
});
spark_ui_base::spark_impl_classes!(FocusOnAttachedToVisualTreeBehavior: SparkObjectImpl, StyledElementImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for FocusOnAttachedToVisualTreeBehavior {
        fn on_attached_to_visual_tree(this: &Self) {
            let behavior = this.to_ref().downgrade();
            Dispatcher::ui_thread().post_local(
                move || {
                    if let Some(associated_object) =
                        behavior.upgrade().and_then(|behavior| behavior.associated_object_as::<Control>())
                    {
                        associated_object.focus();
                    }
                },
                DispatcherPriority::DEFAULT,
            );
        }
    }
}

impl FocusOnAttachedToVisualTreeBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementBehaviorOfT::construct(<Control as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
