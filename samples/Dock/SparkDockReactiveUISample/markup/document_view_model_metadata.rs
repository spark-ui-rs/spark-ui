// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::view_models::documents::DocumentViewModel;
use sparkdock_model_reactiveui_ui::reactive_metadata::DocumentReference;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class DocumentViewModel{namespace:"SparkDockReactiveUISample.ViewModels.Documents",this:Rc<DocumentViewModel>,handles:[DocumentViewModel,Rc<DocumentViewModel>,Option<Rc<DocumentViewModel>>],base:DocumentReference,constructors:[()=>DocumentViewModel::new],notify_property_changed:DocumentViewModel});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <DocumentViewModel as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<DocumentViewModel>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentViewModel>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<DocumentViewModel>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<DocumentViewModel>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference::new(
            model.clone(),
        )
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<DocumentViewModel>, String>(
        |_| {
            spark_ui_base::metadata::MarkupType::find_by_handle(std::any::TypeId::of::<
                Rc<DocumentViewModel>,
            >())
            .map(|meta| meta.full_name())
        },
    );
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DocumentReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DocumentReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentViewModel>,
        Rc<dyn sparkdock_model::controls::IDocument>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentViewModel>,
        Rc<dyn sparkdock_model::controls::IMdiDocument>,
    >(|model| model.clone());
}
