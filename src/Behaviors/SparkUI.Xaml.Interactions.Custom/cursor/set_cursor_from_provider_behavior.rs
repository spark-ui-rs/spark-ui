//! Port of `Cursor/SetCursorFromProviderBehavior.cs`.

use crate::ICursorProvider;
use spark_ui_base::input::InputElement;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, Ref, SparkObjectImpl,
    SparkProperty, StaticType, StyledElementImpl, StyledProperty,
};
use spark_ui_xaml_interactivity::{StyledElementBehaviorImpl, StyledElementBehaviorOfT};
use std::rc::Rc;

/// Sets the cursor provided by an [`ICursorProvider`] when attached.
#[repr(C)]
pub struct SetCursorFromProviderBehavior {
    base: StyledElementBehaviorOfT,
}

spark_class!(SetCursorFromProviderBehavior: StyledElementBehaviorOfT);
spark_class_info!(SetCursorFromProviderBehavior {
    new: SetCursorFromProviderBehavior::new
});
spark_ui_base::spark_impl_classes!(SetCursorFromProviderBehavior: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl SetCursorFromProviderBehavior {
        /// Identifies the `Provider` property.
        pub fn provider_property() -> StyledProperty<Option<Rc<dyn ICursorProvider>>> {
            SparkProperty::register::<SetCursorFromProviderBehavior, _>("Provider", None)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for SetCursorFromProviderBehavior {
        fn on_attached_to_visual_tree(this: &Self) {
            if let (Some(associated_object), Some(provider)) =
                (this.associated_object_as::<InputElement>(), this.provider())
            {
                let cursor = provider.create_cursor();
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

impl SetCursorFromProviderBehavior {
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

    /// Gets or sets the [`ICursorProvider`] that supplies the cursor.
    pub fn provider(&self) -> Option<Rc<dyn ICursorProvider>> {
        self.get_value(Self::provider_property())
    }

    pub fn set_provider(&self, value: Option<Rc<dyn ICursorProvider>>) {
        self.set_value(Self::provider_property(), value)
    }
}
