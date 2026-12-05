use crate::models::tools::Tool2;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class Tool2{namespace:"SparkDockReactiveUISample.Models.Tools",this:Rc<Tool2>,handles:[Tool2,Rc<Tool2>,Option<Rc<Tool2>>],constructors:[()=>Tool2::new]});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <Tool2 as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<Tool2>();
    sparkdock_controls_recycling::register_value_type::<Tool2>();
}
