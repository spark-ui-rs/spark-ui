// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::view_models::tools::Tool3ViewModel;
use sparkdock_model_reactiveui_ui::reactive_metadata::ToolReference;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class Tool3ViewModel{namespace:"SparkDockReactiveUISample.ViewModels.Tools",this:Rc<Tool3ViewModel>,handles:[Tool3ViewModel,Rc<Tool3ViewModel>,Option<Rc<Tool3ViewModel>>],base:ToolReference,constructors:[()=>Tool3ViewModel::new],notify_property_changed:Tool3ViewModel});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <Tool3ViewModel as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<Tool3ViewModel>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool3ViewModel>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<Tool3ViewModel>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<Tool3ViewModel>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool3ViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference::new(
            model.clone(),
        )
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool3ViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool3ViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<Tool3ViewModel>, String>(
        |_| {
            spark_ui_base::metadata::MarkupType::find_by_handle(std::any::TypeId::of::<
                Rc<Tool3ViewModel>,
            >())
            .map(|meta| meta.full_name())
        },
    );
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool3ViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ToolReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ToolReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool3ViewModel>,
        Rc<dyn sparkdock_model::controls::ITool>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool3ViewModel>,
        Rc<dyn sparkdock_model::controls::IDocument>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool3ViewModel>,
        Rc<dyn sparkdock_model::controls::IMdiDocument>,
    >(|model| model.clone());
}
