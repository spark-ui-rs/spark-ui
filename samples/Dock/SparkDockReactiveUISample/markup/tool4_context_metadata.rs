use crate::models::tools::Tool4;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class Tool4{namespace:"SparkDockReactiveUISample.Models.Tools",this:Rc<Tool4>,handles:[Tool4,Rc<Tool4>,Option<Rc<Tool4>>],constructors:[()=>Tool4::new]});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <Tool4 as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<Tool4>();
    sparkdock_controls_recycling::register_value_type::<Tool4>();
}
