//! Native metadata over original generated-container values and shared object conversion.
use std::rc::Rc;
/// Core-owned descriptor for the original optional generated-container metadata contract.
#[doc(hidden)]
pub trait IDockItemContainerMetadataDescriptor {}
spark_ui_base::spark_markup_type!(interface dyn IDockItemContainerMetadataDescriptor as "IDockItemContainerMetadata" {
    namespace:"SparkDock.Model.Core",
    this: Rc<dyn sparkdock_model::core::IDockItemContainerMetadata>,
    handles:[Rc<dyn sparkdock_model::core::IDockItemContainerMetadata>,Option<Rc<dyn sparkdock_model::core::IDockItemContainerMetadata>>],
    properties:[
        ItemContainerTheme:Option<spark_ui_base::BoxedValue>{
            get:|this:&Rc<dyn sparkdock_model::core::IDockItemContainerMetadata>|this.item_container_theme().as_ref().map(sparkdock_runtime::from_source_value),
            set:|this:&Rc<dyn sparkdock_model::core::IDockItemContainerMetadata>,value:Option<spark_ui_base::BoxedValue>|this.set_item_container_theme(value.map(sparkdock_runtime::to_source_value))
        },
        ItemTemplateSelector:Option<spark_ui_base::BoxedValue>{
            get:|this:&Rc<dyn sparkdock_model::core::IDockItemContainerMetadata>|this.item_template_selector().as_ref().map(sparkdock_runtime::from_source_value),
            set:|this:&Rc<dyn sparkdock_model::core::IDockItemContainerMetadata>,value:Option<spark_ui_base::BoxedValue>|this.set_item_template_selector(value.map(sparkdock_runtime::to_source_value))
        }
    ]
});

pub(crate) fn register() {
    use spark_ui_base::{
        data::core::ValueTypes,
        metadata::{MarkupType, MarkupTyped},
    };
    use sparkdock_model::core::IDockItemContainerMetadata;
    MarkupType::register_table(&[<dyn IDockItemContainerMetadataDescriptor>::MARKUP]);
    ValueTypes::register_nullable::<Rc<dyn IDockItemContainerMetadata>>();
    ValueTypes::register_reference_identity::<Rc<dyn IDockItemContainerMetadata>>(|value| {
        Rc::as_ptr(value).cast::<()>()
    });
}
