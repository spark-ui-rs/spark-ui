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
/// Original passive Tool2View, populated solely from compiled source markup.
#[repr(C)]
pub struct Tool2View {
    base: UserControl,
}
spark_class!(Tool2View:UserControl);
spark_class_info!(Tool2View {
    new: Tool2View::new
});
spark_impl_classes!(Tool2View:SparkObjectImpl,StyledElementImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,ControlImpl,TemplatedControlImpl,ContentControlImpl);
impl Tool2View {
    /// Creates the source view and initializes its compiled markup.
    pub fn new() -> Ref<Self> {
        let this = instantiate(Self {
            base: UserControl::construct(),
        });
        crate::register_types();
        crate::compiled_tool2_view::populate(None, &this).unwrap_or_else(|error| panic!("{error}"));
        this
    }
}
