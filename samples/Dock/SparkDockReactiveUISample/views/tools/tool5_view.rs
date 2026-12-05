// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    input::InputElementImpl, instantiate, interactivity::InteractiveImpl, layout::LayoutableImpl,
    spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl, StyledElementImpl,
    VisualImpl,
};
use spark_ui_controls::{
    primitives::TemplatedControlImpl, ContentControlImpl, ControlImpl, UserControl,
};
/// Original passive Tool5View, populated solely from compiled source markup.
#[repr(C)]
pub struct Tool5View {
    base: UserControl,
}
spark_class!(Tool5View:UserControl);
spark_class_info!(Tool5View {
    new: Tool5View::new
});
spark_impl_classes!(Tool5View:SparkObjectImpl,StyledElementImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,ControlImpl,TemplatedControlImpl,ContentControlImpl);
impl Tool5View {
    /// Creates the source view and initializes its compiled markup.
    pub fn new() -> Ref<Self> {
        let this = instantiate(Self {
            base: UserControl::construct(),
        });
        crate::register_types();
        crate::compiled_tool5_view::populate(None, &this).unwrap_or_else(|error| panic!("{error}"));
        this
    }
}
