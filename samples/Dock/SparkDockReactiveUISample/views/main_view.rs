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
/// Original passive MainView, populated solely from compiled source markup.
#[repr(C)]
pub struct MainView {
    base: UserControl,
}
spark_class!(MainView:UserControl);
spark_class_info!(MainView { new: MainView::new });
spark_impl_classes!(MainView:SparkObjectImpl,StyledElementImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,ControlImpl,TemplatedControlImpl,ContentControlImpl);
impl MainView {
    /// Creates the source view and initializes its compiled markup.
    pub fn new() -> Ref<Self> {
        let this = instantiate(Self {
            base: UserControl::construct(),
        });
        crate::register_types();
        crate::compiled_main_view::populate(None, &this).unwrap_or_else(|error| panic!("{error}"));
        this
    }
}
