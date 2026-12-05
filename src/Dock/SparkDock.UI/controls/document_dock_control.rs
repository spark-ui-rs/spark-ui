// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
    StyledElementImpl, VisualImpl,
};
use spark_ui_controls::{
    primitives::{TemplatedControl, TemplatedControlImpl},
    ControlImpl,
};
/// Original native DocumentDockControl template host.
#[repr(C)]
pub struct DocumentDockControl {
    base: TemplatedControl,
}
spark_class!(DocumentDockControl:TemplatedControl);
spark_class_info!(DocumentDockControl {
    new: DocumentDockControl::new
});
spark_impl_classes!(DocumentDockControl:SparkObjectImpl,StyledElementImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,ControlImpl,TemplatedControlImpl);
impl DocumentDockControl {
    /// Constructs this source class part for native inheritance.
    pub fn construct() -> Self {
        Self {
            base: TemplatedControl::construct(),
        }
    }
    /// Creates the original native template host.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
