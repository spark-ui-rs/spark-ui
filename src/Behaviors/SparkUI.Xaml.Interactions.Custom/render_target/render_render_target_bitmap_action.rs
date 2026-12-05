//! Port of `RenderTarget/RenderRenderTargetBitmapAction.cs`.

use crate::IRenderTargetBitmapRenderHost;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, Ref, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty,
};
use spark_ui_xaml_interactivity::{StyledElementAction, StyledElementActionImpl};
use std::rc::Rc;

/// Action that invokes [`IRenderTargetBitmapRenderHost::render`] on the specified target.
#[repr(C)]
pub struct RenderRenderTargetBitmapAction {
    base: StyledElementAction,
}

spark_class!(RenderRenderTargetBitmapAction: StyledElementAction);
spark_class_info!(RenderRenderTargetBitmapAction {
    new: RenderRenderTargetBitmapAction::new,
    markup: {
        property_attributes: [
            Target: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(RenderRenderTargetBitmapAction: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl RenderRenderTargetBitmapAction {
        /// Identifies the `Target` property.
        pub fn target_property() -> StyledProperty<Option<Rc<dyn IRenderTargetBitmapRenderHost>>> {
            SparkProperty::register::<RenderRenderTargetBitmapAction, _>("Target", None)
        }
    }
}

impl StyledElementActionImpl for RenderRenderTargetBitmapAction {
    fn execute(
        this: &Self,
        _sender: Option<&BoxedValue>,
        _parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        if !this.is_enabled() {
            return Some(Rc::new(false));
        }

        if let Some(target) = this.target() {
            target.render();
        }

        Some(Rc::new(true))
    }
}

impl RenderRenderTargetBitmapAction {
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

    /// Gets or sets the render host. This is a property of the object model; markup resolves a
    /// name given for it to the named host.
    pub fn target(&self) -> Option<Rc<dyn IRenderTargetBitmapRenderHost>> {
        self.get_value(Self::target_property())
    }

    pub fn set_target(&self, value: Option<Rc<dyn IRenderTargetBitmapRenderHost>>) {
        self.set_value(Self::target_property(), value)
    }
}
