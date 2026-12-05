//! The benchmarks of the object model: getting, setting, binding and
//! observing the properties of objects, and creating objects.

use crate::harness::Registry;

pub mod direct_property_benchmark;
pub mod properties;
pub mod spark_object_binding;
pub mod spark_object_construct;
pub mod spark_object_get_observable;
pub mod spark_object_get_value;
pub mod spark_object_get_value_inherited;
pub mod spark_object_initialization_benchmark;
pub mod spark_object_set_value;
pub mod styled_property_benchmark;

pub fn register(registry: &mut Registry) {
    direct_property_benchmark::register(registry);
    spark_object_binding::register(registry);
    spark_object_construct::register(registry);
    spark_object_get_observable::register(registry);
    spark_object_get_value::register(registry);
    spark_object_get_value_inherited::register(registry);
    spark_object_initialization_benchmark::register(registry);
    spark_object_set_value::register(registry);
    properties::register(registry);
    styled_property_benchmark::register(registry);
}
