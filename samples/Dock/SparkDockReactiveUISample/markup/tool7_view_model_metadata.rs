// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::view_models::tools::Tool7ViewModel;
use sparkdock_model_reactiveui_ui::reactive_metadata::ToolReference;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class Tool7ViewModel{namespace:"SparkDockReactiveUISample.ViewModels.Tools",this:Rc<Tool7ViewModel>,handles:[Tool7ViewModel,Rc<Tool7ViewModel>,Option<Rc<Tool7ViewModel>>],base:ToolReference,constructors:[()=>Tool7ViewModel::new],notify_property_changed:Tool7ViewModel});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <Tool7ViewModel as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<Tool7ViewModel>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool7ViewModel>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<Tool7ViewModel>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<Tool7ViewModel>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool7ViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference::new(
            model.clone(),
        )
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool7ViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool7ViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<Tool7ViewModel>, String>(
        |_| {
            spark_ui_base::metadata::MarkupType::find_by_handle(std::any::TypeId::of::<
                Rc<Tool7ViewModel>,
            >())
            .map(|meta| meta.full_name())
        },
    );
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool7ViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ToolReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ToolReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool7ViewModel>,
        Rc<dyn sparkdock_model::controls::ITool>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool7ViewModel>,
        Rc<dyn sparkdock_model::controls::IDocument>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool7ViewModel>,
        Rc<dyn sparkdock_model::controls::IMdiDocument>,
    >(|model| model.clone());
}
