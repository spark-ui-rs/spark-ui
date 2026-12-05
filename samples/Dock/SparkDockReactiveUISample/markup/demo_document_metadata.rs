use crate::models::documents::DemoDocument;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class DemoDocument{namespace:"SparkDockReactiveUISample.Models.Documents",this:Rc<DemoDocument>,handles:[DemoDocument,Rc<DemoDocument>,Option<Rc<DemoDocument>>],constructors:[()=>DemoDocument::new]});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <DemoDocument as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<DemoDocument>();
    sparkdock_controls_recycling::register_value_type::<DemoDocument>();
}
