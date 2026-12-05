//! Port of `WriteableBitmap/WriteableBitmapRenderAction.cs`.

use crate::{IWriteableBitmapRenderer, WriteableBitmapRef};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, Ref, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty,
};
use spark_ui_xaml_interactivity::{StyledElementAction, StyledElementActionImpl};
use std::rc::Rc;

/// Invokes an [`IWriteableBitmapRenderer`] to render into a bitmap.
#[repr(C)]
pub struct WriteableBitmapRenderAction {
    base: StyledElementAction,
}

spark_class!(WriteableBitmapRenderAction: StyledElementAction);
spark_class_info!(WriteableBitmapRenderAction {
    new: WriteableBitmapRenderAction::new,
    markup: {
        property_attributes: [
            Bitmap: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(WriteableBitmapRenderAction: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl WriteableBitmapRenderAction {
        /// Identifies the `Renderer` property.
        pub fn renderer_property() -> StyledProperty<Option<Rc<dyn IWriteableBitmapRenderer>>> {
            SparkProperty::register::<WriteableBitmapRenderAction, _>("Renderer", None)
        }

        /// Identifies the `Bitmap` property.
        pub fn bitmap_property() -> StyledProperty<Option<WriteableBitmapRef>> {
            SparkProperty::register::<WriteableBitmapRenderAction, _>("Bitmap", None)
        }
    }
}

impl StyledElementActionImpl for WriteableBitmapRenderAction {
    fn execute(
        this: &Self,
        _sender: Option<&BoxedValue>,
        _parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        if !this.is_enabled() {
            return Some(Rc::new(false));
        }

        let (Some(renderer), Some(bitmap)) = (this.renderer(), this.bitmap()) else {
            return Some(Rc::new(false));
        };

        renderer.render(&bitmap);
        Some(Rc::new(true))
    }
}

impl WriteableBitmapRenderAction {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementAction::construct(),
        }
    }

    /// Creates an action.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the renderer used when executing the action. This is a property of the object
    /// model.
    pub fn renderer(&self) -> Option<Rc<dyn IWriteableBitmapRenderer>> {
        self.get_value(Self::renderer_property())
    }

    pub fn set_renderer(&self, value: Option<Rc<dyn IWriteableBitmapRenderer>>) {
        self.set_value(Self::renderer_property(), value)
    }

    /// Gets or sets the target bitmap. This is a property of the object model.
    pub fn bitmap(&self) -> Option<WriteableBitmapRef> {
        self.get_value(Self::bitmap_property())
    }

    pub fn set_bitmap(&self, value: Option<WriteableBitmapRef>) {
        self.set_value(Self::bitmap_property(), value)
    }
}
