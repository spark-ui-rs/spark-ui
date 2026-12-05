//! Closed metadata facts for the original engine model classes.
use sparkdock_model_reactiveui::controls::{Document, DocumentDock, RootDock, Tool};
use std::rc::Rc;
pub(crate) fn register() {
    spark_ui_base::data::core::ValueTypes::register_reference::<Document>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Document>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<Document>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<Document>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Document>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Document>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Document>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<Document>, String>(|_| {
        spark_ui_base::metadata::MarkupType::find_by_handle(std::any::TypeId::of::<Rc<Document>>())
            .map(|meta| meta.full_name())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Document>,
        crate::reactive_metadata::DocumentReference,
    >(|model| crate::reactive_metadata::DocumentReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Document>,
        Rc<dyn sparkdock_model::controls::IDocument>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Document>,
        Rc<dyn sparkdock_model::controls::IMdiDocument>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_reference::<Tool>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<Tool>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<Tool>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<Tool>, String>(|_| {
        spark_ui_base::metadata::MarkupType::find_by_handle(std::any::TypeId::of::<Rc<Tool>>())
            .map(|meta| meta.full_name())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool>,
        crate::reactive_metadata::ToolReference,
    >(|model| crate::reactive_metadata::ToolReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool>,
        Rc<dyn sparkdock_model::controls::ITool>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool>,
        Rc<dyn sparkdock_model::controls::IDocument>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<Tool>,
        Rc<dyn sparkdock_model::controls::IMdiDocument>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_reference::<RootDock>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<RootDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<RootDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<RootDock>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<RootDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<RootDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<RootDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<RootDock>, String>(|_| {
        spark_ui_base::metadata::MarkupType::find_by_handle(std::any::TypeId::of::<Rc<RootDock>>())
            .map(|meta| meta.full_name())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<RootDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<RootDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<RootDock>,
        crate::reactive_metadata::RootDockReference,
    >(|model| crate::reactive_metadata::RootDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<RootDock>,
        Rc<dyn sparkdock_model::controls::IRootDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_reference::<DocumentDock>();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentDock>,
        Rc<dyn sparkdock_model::controls::IDocumentDockFactory>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<DocumentDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<DocumentDock>>()
            .cloned()
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_conversion::<Rc<DocumentDock>, String>(|_| {
        spark_ui_base::metadata::MarkupType::find_by_handle(
            std::any::TypeId::of::<Rc<DocumentDock>>(),
        )
        .map(|meta| meta.full_name())
    });
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentDock>,
        crate::reactive_metadata::DocumentDockReference,
    >(|model| crate::reactive_metadata::DocumentDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<DocumentDock>,
        Rc<dyn sparkdock_model::controls::IDocumentDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::ToolDock,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
        Rc<dyn sparkdock_model::controls::IToolDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
        Rc<dyn sparkdock_model::core::ILocalTarget>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
        crate::reactive_metadata::ToolDockReference,
    >(|model| crate::reactive_metadata::ToolDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::ToolDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::ToolDock>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::ToolDock>>(<crate::reactive_metadata::ToolDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::ToolDock>(<crate::reactive_metadata::ToolDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::ProportionalDock,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
        Rc<dyn sparkdock_model::controls::IProportionalDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
        Rc<dyn sparkdock_model::core::IGlobalTarget>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
        crate::reactive_metadata::ProportionalDockReference,
    >(|model| crate::reactive_metadata::ProportionalDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::ProportionalDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::ProportionalDock>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::ProportionalDock>>(<crate::reactive_metadata::ProportionalDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::ProportionalDock>(<crate::reactive_metadata::ProportionalDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::StackDock,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::StackDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::StackDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::StackDock>,
        Rc<dyn sparkdock_model::controls::IStackDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::StackDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::StackDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::StackDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::StackDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::StackDock>,
        crate::reactive_metadata::StackDockReference,
    >(|model| crate::reactive_metadata::StackDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::StackDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::StackDock>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::StackDock>>(<crate::reactive_metadata::StackDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::StackDock>(<crate::reactive_metadata::StackDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::GridDock,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDock>,
        Rc<dyn sparkdock_model::controls::IGridDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDock>,
        crate::reactive_metadata::GridDockReference,
    >(|model| crate::reactive_metadata::GridDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::GridDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::GridDock>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::GridDock>>(<crate::reactive_metadata::GridDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::GridDock>(<crate::reactive_metadata::GridDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::DockDock,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::DockDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::DockDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::DockDock>,
        Rc<dyn sparkdock_model::controls::IDockDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::DockDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::DockDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::DockDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::DockDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::DockDock>,
        crate::reactive_metadata::DockDockReference,
    >(|model| crate::reactive_metadata::DockDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::DockDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::DockDock>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::DockDock>>(<crate::reactive_metadata::DockDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::DockDock>(<crate::reactive_metadata::DockDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::WrapDock,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::WrapDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::WrapDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::WrapDock>,
        Rc<dyn sparkdock_model::controls::IWrapDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::WrapDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::WrapDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::WrapDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::WrapDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::WrapDock>,
        crate::reactive_metadata::WrapDockReference,
    >(|model| crate::reactive_metadata::WrapDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::WrapDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::WrapDock>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::WrapDock>>(<crate::reactive_metadata::WrapDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::WrapDock>(<crate::reactive_metadata::WrapDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::UniformGridDock,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::UniformGridDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::UniformGridDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::UniformGridDock>,
        Rc<dyn sparkdock_model::controls::IUniformGridDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::UniformGridDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::UniformGridDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::UniformGridDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::UniformGridDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::UniformGridDock>,
        crate::reactive_metadata::UniformGridDockReference,
    >(|model| crate::reactive_metadata::UniformGridDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::UniformGridDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::UniformGridDock>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::UniformGridDock>>(<crate::reactive_metadata::UniformGridDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::UniformGridDock>(<crate::reactive_metadata::UniformGridDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::SplitViewDock,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::SplitViewDock>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::SplitViewDock>,
        Rc<dyn sparkdock_model::core::IDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::SplitViewDock>,
        Rc<dyn sparkdock_model::controls::ISplitViewDock>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::SplitViewDock>,
        crate::reactive_metadata::DockBaseReference,
    >(|model| crate::reactive_metadata::DockBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::SplitViewDock>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::SplitViewDock>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::SplitViewDock>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::SplitViewDock>,
        crate::reactive_metadata::SplitViewDockReference,
    >(|model| crate::reactive_metadata::SplitViewDockReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::SplitViewDock>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::SplitViewDock>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::SplitViewDock>>(<crate::reactive_metadata::SplitViewDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::SplitViewDock>(<crate::reactive_metadata::SplitViewDockReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::ProportionalDockSplitter,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>,
        Rc<dyn sparkdock_model::controls::IProportionalDockSplitter>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>,
        Rc<dyn sparkdock_model::controls::ISplitter>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>,
        crate::reactive_metadata::ProportionalDockSplitterReference,
    >(|model| crate::reactive_metadata::ProportionalDockSplitterReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>>(<crate::reactive_metadata::ProportionalDockSplitterReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::ProportionalDockSplitter>(<crate::reactive_metadata::ProportionalDockSplitterReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    spark_ui_base::data::core::ValueTypes::register_reference::<
        sparkdock_model_reactiveui::controls::GridDockSplitter,
    >();
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>,
        Rc<dyn sparkdock_model::core::IDockable>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>,
        Rc<dyn sparkdock_model::controls::IGridDockSplitter>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>,
        Rc<dyn sparkdock_model::controls::ISplitter>,
    >(|model| model.clone());
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>,
        crate::reactive_metadata::DockableBaseReference,
    >(|model| crate::reactive_metadata::DockableBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>,
        crate::reactive_metadata::ReactiveBaseReference,
    >(|model| crate::reactive_metadata::ReactiveBaseReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>,
        crate::reactive_metadata::ReactiveObjectReference,
    >(|model| crate::reactive_metadata::ReactiveObjectReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_cast::<
        Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>,
        crate::reactive_metadata::GridDockSplitterReference,
    >(|model| crate::reactive_metadata::GridDockSplitterReference::new(model.clone()));
    spark_ui_base::data::core::ValueTypes::register_boxed_cast::<
        Rc<dyn sparkdock_model::core::IDockable>,
        Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>,
    >(|value| {
        value
            .downcast_ref::<Rc<dyn sparkdock_model::core::IDockable>>()?
            .clone()
            .boxed_reference()
            .downcast_ref::<Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>>()
            .cloned()
    });
    spark_ui_base::metadata::MarkupType::register_handle::<Rc<sparkdock_model_reactiveui::controls::GridDockSplitter>>(<crate::reactive_metadata::GridDockSplitterReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
    crate::reactive_metadata::register_model_name::<sparkdock_model_reactiveui::controls::GridDockSplitter>(<crate::reactive_metadata::GridDockSplitterReference as spark_ui_base::metadata::MarkupTyped>::MARKUP);
}
