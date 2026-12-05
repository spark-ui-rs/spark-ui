// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    metadata::{MarkupType, MarkupTyped},
    AnyValue,
};
use spark_ui_system::component_model::INotifyPropertyChanged;
use sparkdock_model::{controls::IDocumentContent, core::IDockable};
use std::rc::Rc;
/// Native descriptor retaining the original IDocumentContent receiver.
#[doc(hidden)]
pub trait IDocumentContentMetadata {}
spark_ui_base::spark_markup_type!(interface dyn IDocumentContentMetadata as "IDocumentContent" {
    namespace:"SparkDock.Model.Controls",this:Rc<dyn IDocumentContent>,handles:[Rc<dyn IDocumentContent>,Option<Rc<dyn IDocumentContent>>],base:Rc<dyn IDockable>,interfaces:[Rc<dyn IDockable>],
    attributes:[RequiresDataTemplate],
    properties:[
        Content:Option<spark_ui_base::BoxedValue>{get:|this:&Rc<dyn IDocumentContent>|this.content() .as_ref().map(sparkdock_runtime::from_source_value),try_set:|this:&Rc<dyn IDocumentContent>,value:Option<spark_ui_base::BoxedValue>|{this.set_content(value.and_then(spark_ui_base::data::core::ValueTypes::normalize).map(sparkdock_runtime::to_source_value));Ok::<(),spark_ui_base::metadata::MarkupInvokeError>(())}},
    ],
});
static METADATA: MarkupType = MarkupType {
    notify_property_changed: Some(notifier),
    ..*<dyn IDocumentContentMetadata as MarkupTyped>::MARKUP
};
fn notifier(value: &dyn AnyValue) -> Option<&dyn INotifyPropertyChanged> {
    if let Some(model) = value.downcast_ref::<Rc<dyn IDocumentContent>>() {
        return model.as_notify_property_changed();
    }
    value
        .downcast_ref::<Option<Rc<dyn IDocumentContent>>>()?
        .as_ref()?
        .as_notify_property_changed()
}
pub(crate) fn register() {
    use spark_ui_base::data::core::ValueTypes;
    MarkupType::register_table(&[&METADATA]);
    // The notifier descriptor is the registered identity; emitted members still
    // belong to the original public declaration carrier.
    spark_ui_base::__spark_compiler_metadata! {
        MarkupType::register_rust_paths(&[(&METADATA, "::sparkdock_model_ui::IDocumentContentMetadata", true)]);
    }
    ValueTypes::register_nullable::<Rc<dyn IDocumentContent>>();
    ValueTypes::register_cast::<Rc<dyn IDocumentContent>, Rc<dyn IDockable>>(|d| d.clone());
    ValueTypes::register_boxed_cast::<Rc<dyn IDockable>, Rc<dyn IDocumentContent>>(|v| {
        crate::control_contract_registration::dockable(v)?.as_document_content()
    });
}
