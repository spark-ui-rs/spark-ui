//! Port of `Icon/PathIconDataBehavior.cs`.

use crate::{AttachedToVisualTreeBehavior, AttachedToVisualTreeBehaviorImpl};
use spark_ui_base::media::Geometry;
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, Nullable, Ref, SparkObjectImpl,
    SparkProperty, StaticType, StyledElementImpl, StyledProperty,
};
use spark_ui_controls::PathIcon;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Sets the [`PathIcon::data`] when the associated icon is attached to the visual tree; the data
/// the icon had is restored when it leaves the visual tree.
#[repr(C)]
pub struct PathIconDataBehavior {
    base: AttachedToVisualTreeBehavior,
    old_data: RefCell<Option<Ref<Geometry>>>,
}

spark_class!(PathIconDataBehavior: AttachedToVisualTreeBehavior);
spark_class_info!(PathIconDataBehavior {
    new: PathIconDataBehavior::new
});
spark_ui_base::spark_impl_classes!(
    PathIconDataBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
);

spark_properties! {
    impl PathIconDataBehavior {
        /// Identifies the `Data` property.
        pub fn data_property() -> StyledProperty<Option<Ref<Geometry>>> {
            SparkProperty::register::<PathIconDataBehavior, _>("Data", None)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for PathIconDataBehavior {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            let Some(associated_object) = this.associated_object_as::<PathIcon>() else {
                return DisposableAction::empty();
            };

            *this.old_data.borrow_mut() = associated_object.data();
            if let Some(data) = this.data() {
                associated_object.set_data(data);
            }

            let behavior = this.to_ref().downgrade();
            DisposableAction::create(move || {
                if let Some(behavior) = behavior.upgrade() {
                    if let Some(associated_object) = behavior.associated_object_as::<PathIcon>() {
                        let old_data = behavior.old_data.borrow().clone();
                        associated_object.set_data(old_data);
                    }
                }
            })
        }
    }
}

impl PathIconDataBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: AttachedToVisualTreeBehavior::construct(<PathIcon as StaticType>::TYPE),
            old_data: RefCell::new(None),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the geometry used for the icon. This is a property of the object model.
    pub fn data(&self) -> Option<Ref<Geometry>> {
        self.get_value(Self::data_property())
    }

    pub fn set_data(&self, value: impl Into<Nullable<Geometry>>) {
        self.set_value(Self::data_property(), value.into().0)
    }
}
