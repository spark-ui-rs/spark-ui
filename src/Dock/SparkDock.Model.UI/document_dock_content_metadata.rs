// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::{
    metadata::{MarkupType, MarkupTyped},
    AnyValue,
};
use spark_ui_system::component_model::INotifyPropertyChanged;
use sparkdock_model::controls::IDocumentDockContent;
use sparkdock_model::core::IDock;
use std::rc::Rc;
/// Native descriptor retaining the original `IDocumentDockContent` receiver.
#[doc(hidden)]
pub trait IDocumentDockContentMetadata {}
spark_ui_base::spark_markup_type!(interface dyn IDocumentDockContentMetadata as "IDocumentDockContent" {
 namespace:"SparkDock.Model.Controls",this:Rc<dyn IDocumentDockContent>,handles:[Rc<dyn IDocumentDockContent>,Option<Rc<dyn IDocumentDockContent>>],base:Rc<dyn IDock>,interfaces:[Rc<dyn IDock>],
 properties:[DocumentTemplate:Option<Rc<dyn sparkdock_model::controls::IDocumentTemplate>>{get:|this:&Rc<dyn IDocumentDockContent>|this.document_template(),set:|this:&Rc<dyn IDocumentDockContent>,value:Option<Rc<dyn sparkdock_model::controls::IDocumentTemplate>>|this.set_document_template(value)},],
 methods:[fn CreateDocumentFromTemplate()->Option<spark_ui_base::BoxedValue> => (|this:&Rc<dyn IDocumentDockContent>|this.create_document_from_template().as_ref().map(sparkdock_runtime::from_source_value))],
});
static METADATA: MarkupType = MarkupType {
    notify_property_changed: Some(notifier),
    ..*<dyn IDocumentDockContentMetadata as MarkupTyped>::MARKUP
};
fn notifier(value: &dyn AnyValue) -> Option<&dyn INotifyPropertyChanged> {
    if let Some(model) = value.downcast_ref::<Rc<dyn IDocumentDockContent>>() {
        return model.as_notify_property_changed();
    }
    value
        .downcast_ref::<Option<Rc<dyn IDocumentDockContent>>>()?
        .as_ref()?
        .as_notify_property_changed()
}
pub(crate) fn register() {
    use spark_ui_base::data::core::ValueTypes;
    MarkupType::register_table(&[&METADATA]);
    // The notifier descriptor is the registered identity; emitted members still
    // belong to the original public declaration carrier.
    spark_ui_base::__spark_compiler_metadata! {
        MarkupType::register_rust_paths(&[(&METADATA, "::sparkdock_model_ui::IDocumentDockContentMetadata", true)]);
    }
    ValueTypes::register_nullable::<Rc<dyn IDocumentDockContent>>();
    ValueTypes::register_cast::<Rc<dyn IDocumentDockContent>, Rc<dyn IDock>>(|v| v.clone());
    use sparkdock_model::core::IDockable;
    ValueTypes::register_cast::<Rc<dyn IDocumentDockContent>, Rc<dyn IDockable>>(|v| v.clone());
    ValueTypes::register_boxed_cast::<Rc<dyn IDockable>, Rc<dyn IDocumentDockContent>>(|v| {
        crate::control_contract_registration::dockable(v)?.as_document_dock_content()
    });
    ValueTypes::register_boxed_cast::<Rc<dyn IDock>, Rc<dyn IDocumentDockContent>>(|v| {
        crate::control_contract_registration::dockable(v)?.as_document_dock_content()
    });
}
