//! Native errors at spark-ui's string-valued markup boundary.
use spark_ui_base::metadata::MarkupInvokeError;

pub(crate) fn failure(error: impl std::fmt::Display) -> MarkupInvokeError {
    MarkupInvokeError::Failed(error.to_string())
}
