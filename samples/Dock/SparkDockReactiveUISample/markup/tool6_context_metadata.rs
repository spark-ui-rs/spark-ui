use crate::models::tools::Tool6;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class Tool6{namespace:"SparkDockReactiveUISample.Models.Tools",this:Rc<Tool6>,handles:[Tool6,Rc<Tool6>,Option<Rc<Tool6>>],constructors:[()=>Tool6::new]});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <Tool6 as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<Tool6>();
    sparkdock_controls_recycling::register_value_type::<Tool6>();
}
