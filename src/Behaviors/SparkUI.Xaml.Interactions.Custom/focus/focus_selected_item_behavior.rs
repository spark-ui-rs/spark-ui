//! Port of `Focus/FocusSelectedItemBehavior.cs`.

use crate::{AttachedToVisualTreeBehavior, AttachedToVisualTreeBehaviorImpl};
use spark_ui_base::reactive::{IDisposable, ObservableExt};
use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObject,
    SparkObjectExtensions, SparkObjectImpl, StaticType, StyledElementImpl,
};
use spark_ui_controls::primitives::SelectingItemsControl;
use spark_ui_controls::ItemsControl;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Focuses the container of the selected item of the associated items control each time the
/// selection changes.
#[repr(C)]
pub struct FocusSelectedItemBehavior {
    base: AttachedToVisualTreeBehavior,
}

spark_class!(FocusSelectedItemBehavior: AttachedToVisualTreeBehavior);
spark_class_info!(FocusSelectedItemBehavior {
    new: FocusSelectedItemBehavior::new
});
spark_ui_base::spark_impl_classes!(
    FocusSelectedItemBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
);

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for FocusSelectedItemBehavior {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            // Deviation (DEVIATIONS.md, Behaviors): the reference observes the selected item
            // property of a selecting items control on any items control; the selected item is a
            // direct property of the selecting items control, so an items control that is not
            // one has no selection to observe and the behavior does nothing.
            let Some(selecting_items_control) = this.associated_object_as::<SelectingItemsControl>() else {
                return DisposableAction::empty();
            };

            let behavior = this.to_ref().downgrade();
            let source: &SparkObject = &selecting_items_control;
            SparkObjectExtensions::get_observable(source, SelectingItemsControl::selected_item_property())
                .subscribe_fn(move |selected_item: Option<BoxedValue>| {
                    let Some(item) = selected_item else {
                        return;
                    };

                    let behavior = behavior.clone();
                    Dispatcher::ui_thread().post_local(
                        move || {
                            let Some(associated_object) =
                                behavior.upgrade().and_then(|behavior| behavior.associated_object_as::<ItemsControl>())
                            else {
                                return;
                            };
                            if let Some(container) = associated_object.container_from_item(&Some(item)) {
                                container.focus();
                            }
                        },
                        DispatcherPriority::DEFAULT,
                    );
                })
        }
    }
}

impl FocusSelectedItemBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: AttachedToVisualTreeBehavior::construct(<ItemsControl as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
