// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    metadata::{MarkupType, MarkupTyped},
    AnyValue,
};
use spark_ui_system::component_model::INotifyPropertyChanged;
use sparkdock_model::controls::IDocumentTemplate;
use std::rc::Rc;
/// Native descriptor retaining the original `IDocumentTemplate` receiver.
#[doc(hidden)]
pub trait IDocumentTemplateMetadata {}
spark_ui_base::spark_markup_type!(interface dyn IDocumentTemplateMetadata as "IDocumentTemplate" {
 namespace:"SparkDock.Model.Controls",this:Rc<dyn IDocumentTemplate>,handles:[Rc<dyn IDocumentTemplate>,Option<Rc<dyn IDocumentTemplate>>],
 properties:[Content:Option<spark_ui_base::BoxedValue>{get:|this:&Rc<dyn IDocumentTemplate>|this.content().as_ref().map(sparkdock_runtime::from_source_value),set:|this:&Rc<dyn IDocumentTemplate>,value:Option<spark_ui_base::BoxedValue>|this.set_content(value.and_then(spark_ui_base::data::core::ValueTypes::normalize).map(sparkdock_runtime::to_source_value))},],

});
static METADATA: MarkupType = MarkupType {
    notify_property_changed: Some(notifier),
    ..*<dyn IDocumentTemplateMetadata as MarkupTyped>::MARKUP
};
fn notifier(value: &dyn AnyValue) -> Option<&dyn INotifyPropertyChanged> {
    if let Some(model) = value.downcast_ref::<Rc<dyn IDocumentTemplate>>() {
        return model.as_notify_property_changed();
    }
    value
        .downcast_ref::<Option<Rc<dyn IDocumentTemplate>>>()?
        .as_ref()?
        .as_notify_property_changed()
}
pub(crate) fn register() {
    use spark_ui_base::data::core::ValueTypes;
    MarkupType::register_table(&[&METADATA]);
    // The notifier descriptor is the registered identity; emitted members still
    // belong to the original public declaration carrier.
    spark_ui_base::__spark_compiler_metadata! {
        MarkupType::register_rust_paths(&[(&METADATA, "::sparkdock_model_ui::IDocumentTemplateMetadata", true)]);
    }
    ValueTypes::register_nullable::<Rc<dyn IDocumentTemplate>>();
}
