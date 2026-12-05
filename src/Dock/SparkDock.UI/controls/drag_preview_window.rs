// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::automation::peers::DragPreviewWindowAutomationPeer;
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
/// Original transient window used to display drag-preview content.
#[repr(C)]
pub struct DragPreviewWindow {
    base: Window,
}
spark_class!(DragPreviewWindow:Window);
spark_class_info!(DragPreviewWindow {
    new: DragPreviewWindow::new
});
spark_impl_classes!(DragPreviewWindow:SparkObjectImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,TemplatedControlImpl,ContentControlImpl,TopLevelImpl,WindowBaseImpl,WindowImpl);
impl StyledElementImpl for DragPreviewWindow {
    fn style_key_override(_this: &Self) -> &'static spark_ui_base::TypeInfo {
        <Self as spark_ui_base::StaticType>::TYPE
    }
}
impl ControlImpl for DragPreviewWindow {
    fn on_create_automation_peer(this: &Self) -> Ref<AutomationPeer> {
        DragPreviewWindowAutomationPeer::new(this).upcast()
    }
}
impl DragPreviewWindow {
    /// Constructs the original native window base for inheritance.
    pub fn construct() -> Self {
        Self {
            base: Window::construct(spark_ui_controls::platform::PlatformManager::create_window()),
        }
    }
    /// Creates an unshown native drag-preview window.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
