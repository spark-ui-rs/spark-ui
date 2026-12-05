//! Port of `Cursor/SetCursorBehavior.cs`.

use spark_ui_base::input::{Cursor, InputElement};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, Ref, SparkObjectImpl,
    SparkProperty, StaticType, StyledElementImpl, StyledProperty,
};
use spark_ui_xaml_interactivity::{StyledElementBehaviorImpl, StyledElementBehaviorOfT};
use std::rc::Rc;

/// Sets the cursor for the associated control when attached.
#[repr(C)]
pub struct SetCursorBehavior {
    base: StyledElementBehaviorOfT,
}

spark_class!(SetCursorBehavior: StyledElementBehaviorOfT);
spark_class_info!(SetCursorBehavior {
    new: SetCursorBehavior::new
});
spark_ui_base::spark_impl_classes!(SetCursorBehavior: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl SetCursorBehavior {
        /// Identifies the `Cursor` property.
        pub fn cursor_property() -> StyledProperty<Option<Rc<Cursor>>> {
            SparkProperty::register::<SetCursorBehavior, _>("Cursor", None)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for SetCursorBehavior {
        fn on_attached_to_visual_tree(this: &Self) {
            if let (Some(associated_object), Some(cursor)) = (this.associated_object_as::<InputElement>(), this.cursor()) {
                associated_object.set_current_value(InputElement::cursor_property(), Some(cursor));
            }
        }

        fn on_detached_from_visual_tree(this: &Self) {
            if let Some(associated_object) = this.associated_object_as::<InputElement>() {
                associated_object.clear_value(InputElement::cursor_property());
            }
        }
    }
}

impl SetCursorBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementBehaviorOfT::construct(<InputElement as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the cursor to apply.
    pub fn cursor(&self) -> Option<Rc<Cursor>> {
        self.get_value(Self::cursor_property())
    }

    pub fn set_cursor(&self, value: Option<Rc<Cursor>>) {
        self.set_value(Self::cursor_property(), value)
    }
}
