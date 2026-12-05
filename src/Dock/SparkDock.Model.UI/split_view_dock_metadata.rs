// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    metadata::{MarkupType, MarkupTyped},
    AnyValue,
};
use spark_ui_system::component_model::INotifyPropertyChanged;
use sparkdock_model::core::IDock;
use sparkdock_model::{controls::ISplitViewDock, core::IDockable};
use std::rc::Rc;
/// Native descriptor retaining the original ISplitViewDock receiver.
#[doc(hidden)]
pub trait ISplitViewDockMetadata {}
spark_ui_base::spark_markup_type!(interface dyn ISplitViewDockMetadata as "ISplitViewDock" {
    namespace:"SparkDock.Model.Controls",this:Rc<dyn ISplitViewDock>,handles:[Rc<dyn ISplitViewDock>,Option<Rc<dyn ISplitViewDock>>],base:Rc<dyn IDock>,interfaces:[Rc<dyn IDock>],
    attributes:[RequiresDataTemplate],
    properties:[
        CompactPaneLength:f64{get:|this:&Rc<dyn ISplitViewDock>|this.compact_pane_length(),try_set:|this:&Rc<dyn ISplitViewDock>,value:f64|{this.set_compact_pane_length(value);Ok::<(),spark_ui_base::metadata::MarkupInvokeError>(())}},
        DisplayMode:sparkdock_model::core::SplitViewDisplayMode{get:|this:&Rc<dyn ISplitViewDock>|this.display_mode(),try_set:|this:&Rc<dyn ISplitViewDock>,value:sparkdock_model::core::SplitViewDisplayMode|{this.set_display_mode(value);Ok::<(),spark_ui_base::metadata::MarkupInvokeError>(())}},
        IsPaneOpen:bool{get:|this:&Rc<dyn ISplitViewDock>|this.is_pane_open(),try_set:|this:&Rc<dyn ISplitViewDock>,value:bool|{this.set_is_pane_open(value);Ok::<(),spark_ui_base::metadata::MarkupInvokeError>(())}},
        OpenPaneLength:f64{get:|this:&Rc<dyn ISplitViewDock>|this.open_pane_length(),try_set:|this:&Rc<dyn ISplitViewDock>,value:f64|{this.set_open_pane_length(value);Ok::<(),spark_ui_base::metadata::MarkupInvokeError>(())}},
        PanePlacement:sparkdock_model::core::SplitViewPanePlacement{get:|this:&Rc<dyn ISplitViewDock>|this.pane_placement(),try_set:|this:&Rc<dyn ISplitViewDock>,value:sparkdock_model::core::SplitViewPanePlacement|{this.set_pane_placement(value);Ok::<(),spark_ui_base::metadata::MarkupInvokeError>(())}},
        UseLightDismissOverlayMode:bool{get:|this:&Rc<dyn ISplitViewDock>|this.use_light_dismiss_overlay_mode(),try_set:|this:&Rc<dyn ISplitViewDock>,value:bool|{this.set_use_light_dismiss_overlay_mode(value);Ok::<(),spark_ui_base::metadata::MarkupInvokeError>(())}},
        PaneDockable:Option<Rc<dyn IDockable>>{get:|this:&Rc<dyn ISplitViewDock>|this.pane_dockable(),try_set:|this:&Rc<dyn ISplitViewDock>,value:Option<Rc<dyn IDockable>>|{this.set_pane_dockable(value);Ok::<(),spark_ui_base::metadata::MarkupInvokeError>(())}},
        ContentDockable:Option<Rc<dyn IDockable>>{get:|this:&Rc<dyn ISplitViewDock>|this.content_dockable(),try_set:|this:&Rc<dyn ISplitViewDock>,value:Option<Rc<dyn IDockable>>|{this.set_content_dockable(value);Ok::<(),spark_ui_base::metadata::MarkupInvokeError>(())}},
    ],
    methods:[fn OpenPane() => (|this:&Rc<dyn ISplitViewDock>|this.open_pane()),fn ClosePane() => (|this:&Rc<dyn ISplitViewDock>|this.close_pane()),fn TogglePane() => (|this:&Rc<dyn ISplitViewDock>|this.toggle_pane())],
});
static METADATA: MarkupType = MarkupType {
    notify_property_changed: Some(notifier),
    ..*<dyn ISplitViewDockMetadata as MarkupTyped>::MARKUP
};
fn notifier(value: &dyn AnyValue) -> Option<&dyn INotifyPropertyChanged> {
    if let Some(model) = value.downcast_ref::<Rc<dyn ISplitViewDock>>() {
        return model.as_notify_property_changed();
    }
    value
        .downcast_ref::<Option<Rc<dyn ISplitViewDock>>>()?
        .as_ref()?
        .as_notify_property_changed()
}
pub(crate) fn register() {
    use spark_ui_base::data::core::ValueTypes;
    MarkupType::register_table(&[&METADATA]);
    // The notifier descriptor is the registered identity; emitted members still
    // belong to the original public declaration carrier.
    spark_ui_base::__spark_compiler_metadata! {
        MarkupType::register_rust_paths(&[(&METADATA, "::sparkdock_model_ui::ISplitViewDockMetadata", true)]);
    }
    ValueTypes::register_nullable::<Rc<dyn ISplitViewDock>>();
    ValueTypes::register_cast::<Rc<dyn ISplitViewDock>, Rc<dyn IDock>>(|d| d.clone());
    ValueTypes::register_cast::<Rc<dyn ISplitViewDock>, Rc<dyn IDockable>>(|d| d.clone());
    ValueTypes::register_boxed_cast::<Rc<dyn IDockable>, Rc<dyn ISplitViewDock>>(|v| {
        crate::control_contract_registration::dockable(v)?.as_split_view_dock()
    });
    ValueTypes::register_boxed_cast::<Rc<dyn IDock>, Rc<dyn ISplitViewDock>>(|v| {
        crate::control_contract_registration::dockable(v)?.as_split_view_dock()
    });
}
