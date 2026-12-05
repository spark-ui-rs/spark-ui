//! Creating a button.

use crate::harness::Registry;
use spark_ui_base::Ref;
use spark_ui_controls::Button;

pub struct SparkObjectInitializationBenchmark;

impl SparkObjectInitializationBenchmark {
    pub fn new() -> Self {
        Self
    }

    pub fn initialize_button(&self) -> Ref<Button> {
        Button::new()
    }
}

pub fn register(registry: &mut Registry) {
    let mut class = registry.class("base", "SparkObjectInitializationBenchmark");
    class.benchmark(
        "initialize_button",
        "",
        SparkObjectInitializationBenchmark::new,
        |b| b.initialize_button(),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn spark_object_initialization_benchmark() {
        crate::harness::smoke_class(super::register, "SparkObjectInitializationBenchmark");
    }
}
