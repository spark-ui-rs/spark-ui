//! Port of `ScrollViewer/ScrollViewerOffsetBehavior.cs`.

use crate::{AttachedToVisualTreeBehavior, AttachedToVisualTreeBehaviorImpl};
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, Ref, SparkObjectImpl,
    SparkObjectImplExt, SparkProperty, SparkPropertyChangedEventArgs, StaticType,
    StyledElementImpl, StyledProperty,
};
use spark_ui_controls::ScrollViewer;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Sets the [`offset`](ScrollViewer::offset) of the associated [`ScrollViewer`].
#[repr(C)]
pub struct ScrollViewerOffsetBehavior {
    base: AttachedToVisualTreeBehavior,
}

spark_class!(ScrollViewerOffsetBehavior: AttachedToVisualTreeBehavior);
spark_class_info!(ScrollViewerOffsetBehavior {
    new: ScrollViewerOffsetBehavior::new
});
spark_ui_base::spark_impl_classes!(
    ScrollViewerOffsetBehavior: StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
);

spark_properties! {
    impl ScrollViewerOffsetBehavior {
        /// Identifies the `HorizontalOffset` property.
        pub fn horizontal_offset_property() -> StyledProperty<Option<f64>> {
            SparkProperty::register::<ScrollViewerOffsetBehavior, _>("HorizontalOffset", None)
        }

        /// Identifies the `VerticalOffset` property.
        pub fn vertical_offset_property() -> StyledProperty<Option<f64>> {
            SparkProperty::register::<ScrollViewerOffsetBehavior, _>("VerticalOffset", None)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl SparkObjectImpl for ScrollViewerOffsetBehavior {
        fn on_property_changed(this: &Self, change: &SparkPropertyChangedEventArgs<'_>) {
            Self::parent_on_property_changed(this, change);

            if change.property() == Self::horizontal_offset_property().as_property()
                || change.property() == Self::vertical_offset_property().as_property()
            {
                this.set_offset();
            }
        }
    }
}

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for ScrollViewerOffsetBehavior {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            this.set_offset();
            DisposableAction::empty()
        }
    }
}

impl ScrollViewerOffsetBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: AttachedToVisualTreeBehavior::construct(<ScrollViewer as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the horizontal offset value. This is a property of the object model.
    pub fn horizontal_offset(&self) -> Option<f64> {
        self.get_value(Self::horizontal_offset_property())
    }

    pub fn set_horizontal_offset(&self, value: Option<f64>) {
        self.set_value(Self::horizontal_offset_property(), value)
    }

    /// Gets or sets the vertical offset value. This is a property of the object model.
    pub fn vertical_offset(&self) -> Option<f64> {
        self.get_value(Self::vertical_offset_property())
    }

    pub fn set_vertical_offset(&self, value: Option<f64>) {
        self.set_value(Self::vertical_offset_property(), value)
    }

    fn set_offset(&self) {
        let Some(associated_object) = self.associated_object_as::<ScrollViewer>() else {
            return;
        };

        let mut offset = associated_object.offset();
        if let Some(horizontal_offset) = self.horizontal_offset() {
            offset = offset.with_x(horizontal_offset);
        }

        if let Some(vertical_offset) = self.vertical_offset() {
            offset = offset.with_y(vertical_offset);
        }

        associated_object.set_offset(offset);
    }
}
