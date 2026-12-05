use crate::models::tools::Tool5;
use std::rc::Rc;
spark_ui_base::spark_markup_type!(class Tool5{namespace:"SparkDockReactiveUISample.Models.Tools",this:Rc<Tool5>,handles:[Tool5,Rc<Tool5>,Option<Rc<Tool5>>],constructors:[()=>Tool5::new]});
pub(crate) fn register() {
    spark_ui_base::metadata::MarkupType::register(
        <Tool5 as spark_ui_base::metadata::MarkupTyped>::MARKUP,
    );
    spark_ui_base::data::core::ValueTypes::register_reference::<Tool5>();
    sparkdock_controls_recycling::register_value_type::<Tool5>();
}
