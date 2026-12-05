// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::{
    mdi::{ClassicMdiLayoutManager, IMdiLayoutManager, MdiLayoutEntry},
    model_projection,
};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_properties, Ref, Size,
    SparkObjectImpl, SparkObjectImplExt, SparkProperty, SparkPropertyChangedEventArgs,
    StyledElementImpl, StyledProperty, VisualImpl,
};
use spark_ui_controls::{ControlImpl, Panel, PanelImpl};
use sparkdock_model::collections::ListHandle;
use std::rc::Rc;
/// Original native panel arranging MDI document windows.
#[repr(C)]
pub struct MdiLayoutPanel {
    base: Panel,
}
spark_class!(MdiLayoutPanel:Panel);
spark_class_info!(MdiLayoutPanel {
    new: MdiLayoutPanel::new
});
spark_impl_classes!(MdiLayoutPanel:StyledElementImpl,VisualImpl,InteractiveImpl,InputElementImpl,ControlImpl,PanelImpl);
impl SparkObjectImpl for MdiLayoutPanel {
    fn on_property_changed(this: &Self, change: &SparkPropertyChangedEventArgs<'_>) {
        Self::parent_on_property_changed(this, change);
        if change.property() == Self::layout_manager_property().as_property() {
            this.invalidate_arrange();
        }
    }
}
impl LayoutableImpl for MdiLayoutPanel {
    fn measure_override(this: &Self, available: Size) -> Size {
        let children = this.children();
        let mut index = 0;
        while index < children.count() {
            children.get(index).measure(available);
            index += 1;
        }
        available
    }
    fn arrange_override(this: &Self, final_size: Size) -> Size {
        let mut entries = Vec::new();
        let children = this.children();
        let mut index = 0;
        while index < children.count() {
            let child = children.get(index);
            if let Some(document) = model_projection::mdi_document(child.data_context().as_ref()) {
                entries.push(MdiLayoutEntry::new(child, document));
            }
            index += 1;
        }
        let manager = this
            .layout_manager()
            .unwrap_or_else(|| ClassicMdiLayoutManager::instance());
        manager.arrange(&ListHandle::from_plain(entries), final_size);
        final_size
    }
}
spark_properties! {impl MdiLayoutPanel{
    /// Identifies the original optional layout manager with the shared classic default.
    pub fn layout_manager_property()->StyledProperty<Option<Rc<dyn IMdiLayoutManager>>>{SparkProperty::register::<MdiLayoutPanel,_>("LayoutManager",Some(ClassicMdiLayoutManager::instance() as Rc<dyn IMdiLayoutManager>))}
}}
impl MdiLayoutPanel {
    /// Constructs the original panel base for this or a derived panel.
    pub fn construct() -> Self {
        Self {
            base: Panel::construct(),
        }
    }
    /// Creates a native MDI layout panel.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
    /// Gets the original optional layout manager.
    pub fn layout_manager(&self) -> Option<Rc<dyn IMdiLayoutManager>> {
        self.get_value(Self::layout_manager_property())
    }
    /// Sets the layout manager; None selects the original classic fallback.
    pub fn set_layout_manager(&self, value: Option<Rc<dyn IMdiLayoutManager>>) {
        self.set_value(Self::layout_manager_property(), value);
    }
}
