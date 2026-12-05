//! Port of `Core/ConditionCollection.cs`.

use crate::Condition;
use spark_ui_base::collections::SparkList;
use spark_ui_base::Ref;
use std::ops::Deref;

/// Represents a collection of [`Condition`] objects.
///
/// It is a reference object: clones refer to the same collection and compare by identity.
#[derive(Clone, PartialEq)]
pub struct ConditionCollection(SparkList<Ref<Condition>>);

spark_ui_base::styled_value!(ConditionCollection);

impl ConditionCollection {
    /// Creates an empty collection.
    pub fn new() -> Self {
        Self(SparkList::new())
    }

    /// The list of the collection.
    pub fn list(&self) -> &SparkList<Ref<Condition>> {
        &self.0
    }
}

impl Default for ConditionCollection {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for ConditionCollection {
    type Target = SparkList<Ref<Condition>>;

    fn deref(&self) -> &SparkList<Ref<Condition>> {
        &self.0
    }
}

impl std::fmt::Debug for ConditionCollection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ConditionCollection({})", self.0.count())
    }
}
