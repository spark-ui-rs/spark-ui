// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    metadata::{MarkupType, MarkupTyped},
    AnyValue,
};
use spark_ui_system::component_model::INotifyPropertyChanged;
use sparkdock_model::controls::ITool;
use sparkdock_model::core::{IDockable, ILocalTarget};
use std::rc::Rc;
/// Native descriptor retaining the original `ITool` receiver.
#[doc(hidden)]
pub trait IToolMetadata {}
spark_ui_base::spark_markup_type!(interface dyn IToolMetadata as "ITool" {
 namespace:"SparkDock.Model.Controls",this:Rc<dyn ITool>,handles:[Rc<dyn ITool>,Option<Rc<dyn ITool>>],base:Rc<dyn IDockable>,interfaces:[Rc<dyn IDockable>,Rc<dyn ILocalTarget>],
 properties:[],

});
static METADATA: MarkupType = MarkupType {
    notify_property_changed: Some(notifier),
    ..*<dyn IToolMetadata as MarkupTyped>::MARKUP
};
fn notifier(value: &dyn AnyValue) -> Option<&dyn INotifyPropertyChanged> {
    if let Some(model) = value.downcast_ref::<Rc<dyn ITool>>() {
        return model.as_notify_property_changed();
    }
    value
        .downcast_ref::<Option<Rc<dyn ITool>>>()?
        .as_ref()?
        .as_notify_property_changed()
}
pub(crate) fn register() {
    use spark_ui_base::data::core::ValueTypes;
    MarkupType::register_table(&[&METADATA]);
    // The notifier descriptor is the registered identity; emitted members still
    // belong to the original public declaration carrier.
    spark_ui_base::__spark_compiler_metadata! {
        MarkupType::register_rust_paths(&[(&METADATA, "::sparkdock_model_ui::IToolMetadata", true)]);
    }
    ValueTypes::register_nullable::<Rc<dyn ITool>>();
    ValueTypes::register_cast::<Rc<dyn ITool>, Rc<dyn IDockable>>(|v| v.clone());
    ValueTypes::register_boxed_cast::<Rc<dyn IDockable>, Rc<dyn ITool>>(|v| {
        crate::control_contract_registration::dockable(v)?.as_tool()
    });
}
