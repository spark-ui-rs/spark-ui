use spark_ui_base::{spark_class, SparkObject};

pub trait IBrush {}

pub struct Brush {
    base: SparkObject,
}

spark_class!(Brush: SparkObject);
