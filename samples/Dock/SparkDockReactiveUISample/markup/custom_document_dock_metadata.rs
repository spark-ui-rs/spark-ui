// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::view_models::docks::CustomDocumentDock;
use sparkdock_model_reactiveui_ui::reactive_metadata::DocumentDockReference;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class CustomDocumentDock{namespace:"SparkDockReactiveUISample.ViewModels.Docks",this:Rc<CustomDocumentDock>,handles:[CustomDocumentDock,Rc<CustomDocumentDock>,Option<Rc<CustomDocumentDock>>],base:DocumentDockReference,constructors:[()=>CustomDocumentDock::new],notify_property_changed:CustomDocumentDock});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <CustomDocumentDock as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<CustomDocumentDock>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<CustomDocumentDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<CustomDocumentDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<CustomDocumentDock>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<CustomDocumentDock>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference::new(
            model.clone(),
        )
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<CustomDocumentDock>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<CustomDocumentDock>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<CustomDocumentDock>, String>(
        |_| {
            spark_ui_base::metadata::MarkupType::find_by_handle(std::any::TypeId::of::<
                Rc<CustomDocumentDock>,
            >())
            .map(|meta| meta.full_name())
        },
    );
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<CustomDocumentDock>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DockBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DockBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<CustomDocumentDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<CustomDocumentDock>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DocumentDockReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DocumentDockReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<CustomDocumentDock>,
        Rc<dyn sparkdock_model::controls::IDocumentDock>,
    >(|model| model.clone());
}
