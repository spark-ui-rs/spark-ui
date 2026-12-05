// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use crate::view_models::views::HomeViewModel;
use sparkdock_model_reactiveui_ui::reactive_metadata::RootDockReference;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class HomeViewModel{namespace:"SparkDockReactiveUISample.ViewModels.Views",this:Rc<HomeViewModel>,handles:[HomeViewModel,Rc<HomeViewModel>,Option<Rc<HomeViewModel>>],base:RootDockReference,constructors:[()=>HomeViewModel::new],notify_property_changed:HomeViewModel});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <HomeViewModel as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<HomeViewModel>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<HomeViewModel>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<HomeViewModel>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<HomeViewModel>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<HomeViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveObjectReference::new(
            model.clone(),
        )
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<HomeViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::ReactiveBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<HomeViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DockableBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<HomeViewModel>, String>(|_| {
        spark_ui_base::metadata::MarkupType::find_by_handle(
            std::any::TypeId::of::<Rc<HomeViewModel>>(),
        )
        .map(|meta| meta.full_name())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<HomeViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::DockBaseReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::DockBaseReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<HomeViewModel>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<HomeViewModel>,
        sparkdock_model_reactiveui_ui::reactive_metadata::RootDockReference,
    >(|model| {
        sparkdock_model_reactiveui_ui::reactive_metadata::RootDockReference::new(model.clone())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<HomeViewModel>,
        Rc<dyn sparkdock_model::controls::IRootDock>,
    >(|model| model.clone());
}
