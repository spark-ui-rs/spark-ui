use crate::models::DemoData;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class DemoData{namespace:"SparkDockReactiveUISample.Models",this:Rc<DemoData>,handles:[DemoData,Rc<DemoData>,Option<Rc<DemoData>>],constructors:[()=>DemoData::new]});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <DemoData as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<DemoData>();
    sparkdock_controls_recycling::register_value_type::<DemoData>();
}
