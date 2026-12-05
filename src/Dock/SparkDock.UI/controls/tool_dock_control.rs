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
    presenters::ContentPresenter,
    primitives::{TemplatedControl, TemplatedControlImpl},
    ControlImpl,
};
use sparkdock_controls_proportional_stack_panel::ProportionalStackPanel;
/// Original native tool-dock template host and proportional-parent lookup.
#[repr(C)]
pub struct ToolDockControl {
    base: TemplatedControl,
}
spark_class!(ToolDockControl:TemplatedControl);
spark_class_info!(ToolDockControl {
    new: ToolDockControl::new
});
spark_impl_classes!(ToolDockControl:SparkObjectImpl,StyledElementImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,ControlImpl,TemplatedControlImpl);
impl ToolDockControl {
    /// Constructs the original native class part for inheritance.
    pub fn construct() -> Self {
        Self {
            base: TemplatedControl::construct(),
        }
    }
    /// Creates the original native tool-dock template host.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
    // The source private method currently has no production caller.
    #[cfg_attr(not(test), allow(dead_code))]
    fn get_panel(&self) -> Option<Ref<ProportionalStackPanel>> {
        if let Some(presenter) = self
            .parent()
            .and_then(|parent| parent.cast::<ContentPresenter>())
        {
            if let Some(panel) = presenter
                .visual_parent()
                .and_then(|parent| parent.cast::<ProportionalStackPanel>())
            {
                return Some(panel);
            }
        } else if let Some(panel) = self
            .visual_parent()
            .and_then(|parent| parent.cast::<ProportionalStackPanel>())
        {
            return Some(panel);
        }
        None
    }
}

#[cfg(test)]
#[path = "container_control_tests.rs"]
mod tests;
