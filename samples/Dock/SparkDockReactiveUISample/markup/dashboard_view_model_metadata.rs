// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::view_models::views::DashboardViewModel;
use sparkdock_model_reactiveui_ui::reactive_metadata::DockBaseReference;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class DashboardViewModel{namespace:"SparkDockReactiveUISample.ViewModels.Views",this:Rc<DashboardViewModel>,handles:[DashboardViewModel,Rc<DashboardViewModel>,Option<Rc<DashboardViewModel>>],base:DockBaseReference,constructors:[()=>DashboardViewModel::new],notify_property_changed:DashboardViewModel});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <DashboardViewModel as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<DashboardViewModel>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DashboardViewModel>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<DashboardViewModel>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<DashboardViewModel>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DashboardViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference::new(
            model.clone(),
        )
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DashboardViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DashboardViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<DashboardViewModel>, String>(
        |_| {
            spark_ui_base::metadata::MarkupType::find_by_handle(std::any::TypeId::of::<
                Rc<DashboardViewModel>,
            >())
            .map(|meta| meta.full_name())
        },
    );
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DashboardViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DockBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DockBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DashboardViewModel>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
}
