// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::automation::peers::PinnedDockWindowAutomationPeer;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
    StyledElementImpl, VisualImpl,
};
use spark_ui_controls::automation::peers::AutomationPeer;
use spark_ui_controls::primitives::TemplatedControlImpl;
use spark_ui_controls::{
    ContentControlImpl, ControlImpl, TopLevelImpl, Window, WindowBaseImpl, WindowImpl,
};
/// Original window used to display floating pinned-dock content.
#[repr(C)]
pub struct PinnedDockWindow {
    base: Window,
}
spark_class!(PinnedDockWindow:Window);
spark_class_info!(PinnedDockWindow {
    new: PinnedDockWindow::new
});
spark_impl_classes!(PinnedDockWindow:SparkObjectImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,TemplatedControlImpl,ContentControlImpl,TopLevelImpl,WindowBaseImpl,WindowImpl);
impl StyledElementImpl for PinnedDockWindow {
    fn style_key_override(_this: &Self) -> &'static spark_ui_base::TypeInfo {
        <Self as spark_ui_base::StaticType>::TYPE
    }
}
impl ControlImpl for PinnedDockWindow {
    fn on_create_automation_peer(this: &Self) -> Ref<AutomationPeer> {
        PinnedDockWindowAutomationPeer::new(this).upcast()
    }
}
impl PinnedDockWindow {
    /// Constructs the original native window base for inheritance.
    pub fn construct() -> Self {
        Self {
            base: Window::construct(spark_ui_controls::platform::PlatformManager::create_window()),
        }
    }
    /// Creates an unshown native pinned-dock window.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
