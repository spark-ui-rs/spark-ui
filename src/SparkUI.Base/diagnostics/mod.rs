//! Diagnostics of the object model: what the developer tools and tests read
//! about the state of a property on an object.

mod diagnostic_consts;
mod i_value_frame_diagnostic;
mod local_value_frame_diagnostic;
pub mod perf_counters;
mod spark_object_extensions;
mod spark_property_value;
mod style_value_frame_diagnostic;
mod value_frame_diagnostic;
mod value_store_diagnostic;

pub use diagnostic_consts::{DiagnosticMeters, DiagnosticTags};
pub use i_value_frame_diagnostic::{
    IValueFrameDiagnostic, IValueFrameDiagnosticFrameType, ValueEntryDiagnostic,
};
pub use spark_object_extensions::SparkObjectDiagnosticExtensions;
pub use spark_property_value::SparkPropertyValue;
pub use value_store_diagnostic::ValueStoreDiagnostic;

pub(crate) use local_value_frame_diagnostic::LocalValueFrameDiagnostic;
pub(crate) use style_value_frame_diagnostic::StyleValueFrameDiagnostic;
pub(crate) use value_frame_diagnostic::ValueFrameDiagnostic;

#[cfg(test)]
mod diagnostics_tests;
#[cfg(all(test, feature = "perf-counters"))]
mod perf_counters_tests;
