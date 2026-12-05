//! Markup metadata of the enumerations (`Core/AsyncActionGroup.cs`).

use crate::AsyncActionMode;
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::metadata::{MarkupType, MarkupTyped};
use spark_ui_base::spark_markup_enum;

spark_markup_enum!(AsyncActionMode { Sequence, Parallel });

/// The enumerations.
pub(super) const TYPES: &[&MarkupType] = &[<AsyncActionMode as MarkupTyped>::MARKUP];

pub(super) fn register_value_types() {
    ValueTypes::register_nullable::<AsyncActionMode>();
}
