//! Port of `ItemsControl/ScrollToItemIndexBehavior.cs`.

use crate::{AttachedToVisualTreeBehavior, AttachedToVisualTreeBehaviorImpl};
use spark_ui_base::reactive::{IDisposable, IObservable, ObservableExt};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, Ref, SparkObjectImpl,
    SparkProperty, StaticType, StyledElementImpl, StyledProperty,
};
use spark_ui_controls::ItemsControl;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Scrolls the associated [`ItemsControl`] to a given item index.
///
/// While the items control is in the visual tree, every index the
/// [`item_index`](Self::item_index) observable produces is scrolled into view.
#[repr(C)]
pub struct ScrollToItemIndexBehavior {
    base: AttachedToVisualTreeBehavior,
}

spark_class!(ScrollToItemIndexBehavior: AttachedToVisualTreeBehavior);
spark_class_info!(ScrollToItemIndexBehavior {
    new: ScrollToItemIndexBehavior::new
});
spark_ui_base::spark_impl_classes!(
    ScrollToItemIndexBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
);

spark_properties! {
    impl ScrollToItemIndexBehavior {
        /// Identifies the `ItemIndex` property.
        ///
        /// Deviation (DEVIATIONS.md, Behaviors): the observable (`IObservable<int>` of the
        /// reference) is held as an untyped value, an `Rc<dyn IObservable<i32>>`, as the
        /// observable sources of the other behaviors of the port; another value is not an
        /// observable.
        pub fn item_index_property() -> StyledProperty<Option<BoxedValue>> {
            SparkProperty::register::<ScrollToItemIndexBehavior, _>("ItemIndex", None)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for ScrollToItemIndexBehavior {
        /// Subscribes to the [`item_index`](Self::item_index) observable and scrolls to incoming
        /// indexes.
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            let behavior = this.to_ref().downgrade();

            let disposable = this.item_index().and_then(|item_index| {
                let observable = item_index.downcast_ref::<Rc<dyn IObservable<i32>>>()?;
                Some(observable.subscribe_fn(move |index: i32| {
                    if let Some(items_control) =
                        behavior.upgrade().and_then(|behavior| behavior.associated_object_as::<ItemsControl>())
                    {
                        items_control.scroll_into_view(index);
                    }
                }))
            });

            disposable.unwrap_or_else(DisposableAction::empty)
        }
    }
}

impl ScrollToItemIndexBehavior {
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

    /// Gets or sets the observable that produces item indexes to scroll into view.
    pub fn item_index(&self) -> Option<BoxedValue> {
        self.get_value(Self::item_index_property())
    }

    pub fn set_item_index(&self, value: Option<BoxedValue>) {
        self.set_value(Self::item_index_property(), value)
    }
}
