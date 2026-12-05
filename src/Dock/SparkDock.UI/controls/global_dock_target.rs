// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use super::{DockTargetBase, DockTargetBaseImpl};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
    StyledElementImpl, VisualImpl,
};
use spark_ui_controls::primitives::TemplatedControlImpl;
use spark_ui_controls::ControlImpl;
use sparkdock_model::core::DockOperation;
/// Original global target, whose unresolved operation is None.
#[repr(C)]
pub struct GlobalDockTarget {
    base: DockTargetBase,
}
spark_class!(GlobalDockTarget:DockTargetBase);
spark_class_info!(GlobalDockTarget {
    new: GlobalDockTarget::new
});
spark_impl_classes!(GlobalDockTarget:SparkObjectImpl,StyledElementImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,ControlImpl,TemplatedControlImpl);
impl DockTargetBaseImpl for GlobalDockTarget {
    fn default_dock_operation(_this: &Self) -> DockOperation {
        DockOperation::None
    }
}
impl GlobalDockTarget {
    /// Constructs the source state for a derived global target.
    pub fn construct() -> Self {
        Self {
            base: DockTargetBase::construct(),
        }
    }
    /// Creates the global dock target.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
