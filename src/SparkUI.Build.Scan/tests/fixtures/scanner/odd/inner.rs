use spark_ui_base::spark_static_type;

pub struct Deep;

spark_static_type!(Deep);

/// A type whose runtime type is written by hand.
pub struct Root;

impl spark_ui_base::StaticType for Root {
    const TYPE: &'static spark_ui_base::TypeInfo = &ROOT;
}

unsafe impl spark_ui_base::ObjectType for Root {
    type Parent = Root;
}
