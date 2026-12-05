//! Standalone downstream integration through public SparkBoard/spark-ui APIs.
extern crate self as sparkboard_native_consumer;
pub mod consumer;
#[allow(clippy::clone_on_copy, clippy::if_same_then_else)]
mod generated {
    spark_ui_markup_xaml::include_compiled_xaml!();
}
pub use generated::{compiled_markup, compiled_xaml};
#[cfg(test)]
mod tests;
