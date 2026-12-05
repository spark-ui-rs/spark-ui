// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    metadata::{MarkupType, MarkupTyped},
    AnyValue,
};
use spark_ui_system::component_model::INotifyPropertyChanged;
use sparkdock_model::controls::IToolTemplate;
use std::rc::Rc;
/// Native descriptor retaining the original `IToolTemplate` receiver.
#[doc(hidden)]
pub trait IToolTemplateMetadata {}
spark_ui_base::spark_markup_type!(interface dyn IToolTemplateMetadata as "IToolTemplate" {
 namespace:"SparkDock.Model.Controls",this:Rc<dyn IToolTemplate>,handles:[Rc<dyn IToolTemplate>,Option<Rc<dyn IToolTemplate>>],
 properties:[Content:Option<spark_ui_base::BoxedValue>{get:|this:&Rc<dyn IToolTemplate>|this.content().as_ref().map(sparkdock_runtime::from_source_value),set:|this:&Rc<dyn IToolTemplate>,value:Option<spark_ui_base::BoxedValue>|this.set_content(value.and_then(spark_ui_base::data::core::ValueTypes::normalize).map(sparkdock_runtime::to_source_value))},],

});
static METADATA: MarkupType = MarkupType {
    notify_property_changed: Some(notifier),
    ..*<dyn IToolTemplateMetadata as MarkupTyped>::MARKUP
};
fn notifier(value: &dyn AnyValue) -> Option<&dyn INotifyPropertyChanged> {
    if let Some(model) = value.downcast_ref::<Rc<dyn IToolTemplate>>() {
        return model.as_notify_property_changed();
    }
    value
        .downcast_ref::<Option<Rc<dyn IToolTemplate>>>()?
        .as_ref()?
        .as_notify_property_changed()
}
pub(crate) fn register() {
    use spark_ui_base::data::core::ValueTypes;
    MarkupType::register_table(&[&METADATA]);
    // The notifier descriptor is the registered identity; emitted members still
    // belong to the original public declaration carrier.
    spark_ui_base::__spark_compiler_metadata! {
        MarkupType::register_rust_paths(&[(&METADATA, "::sparkdock_model_ui::IToolTemplateMetadata", true)]);
    }
    ValueTypes::register_nullable::<Rc<dyn IToolTemplate>>();
}
