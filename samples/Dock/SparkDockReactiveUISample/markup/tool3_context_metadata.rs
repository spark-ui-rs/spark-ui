use crate::models::tools::Tool3;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class Tool3{namespace:"SparkDockReactiveUISample.Models.Tools",this:Rc<Tool3>,handles:[Tool3,Rc<Tool3>,Option<Rc<Tool3>>],constructors:[()=>Tool3::new]});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <Tool3 as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<Tool3>();
    sparkdock_controls_recycling::register_value_type::<Tool3>();
}
