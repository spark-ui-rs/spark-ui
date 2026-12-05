//! The benchmarks of the utilities.

use crate::harness::Registry;

pub mod spark_property_dictionary_benchmarks;

pub fn register(registry: &mut Registry) {
    spark_property_dictionary_benchmarks::register(registry);
}
