// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    input::InputElementImpl, instantiate, interactivity::InteractiveImpl, layout::LayoutableImpl,
    spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl, SparkObjectImplExt,
    StyledElementImpl, VisualImpl,
};
use spark_ui_controls::{
    primitives::TemplatedControlImpl, ContentControlImpl, ControlImpl, UserControl,
};
/// Original passive `ProportionalDockDebugView` inspector property view.
#[repr(C)]
pub struct ProportionalDockDebugView {
    base: UserControl,
}
spark_class!(ProportionalDockDebugView:UserControl);
spark_class_info!(ProportionalDockDebugView {
    new: ProportionalDockDebugView::new
});
spark_impl_classes!(ProportionalDockDebugView:StyledElementImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,ControlImpl,TemplatedControlImpl,ContentControlImpl);
impl SparkObjectImpl for ProportionalDockDebugView {
    fn constructed(this: &Self) {
        Self::parent_constructed(this);
        this.initialize_component();
    }
}
impl ProportionalDockDebugView {
    /// Initializes the inherited native class fields.
    pub fn construct() -> Self {
        Self {
            base: UserControl::construct(),
        }
    }
    /// Creates and initializes the original compiled property view.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
    fn initialize_component(&self) {
        crate::register_types();
        crate::compiled_proportional_dock_debug_view::populate(None, &self.to_ref())
            .unwrap_or_else(|error| panic!("{error}"));
    }
}
