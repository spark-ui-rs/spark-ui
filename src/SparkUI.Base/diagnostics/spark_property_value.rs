//! Port of `Diagnostics/SparkPropertyValue.cs`.

use crate::data::BindingPriority;
use crate::{BoxedValue, SparkProperty};

/// Holds diagnostic-related information about the value of a
/// [`SparkProperty`] on a [`SparkObject`](crate::SparkObject).
#[derive(Clone)]
pub struct SparkPropertyValue {
    property: &'static SparkProperty,
    value: BoxedValue,
    priority: BindingPriority,
    diagnostic: Option<String>,
    is_overridden_current_value: bool,
}

impl SparkPropertyValue {
    pub(crate) fn new(
        property: &'static SparkProperty,
        value: BoxedValue,
        priority: BindingPriority,
        diagnostic: Option<String>,
        is_overridden_current_value: bool,
    ) -> Self {
        Self {
            property,
            value,
            priority,
            diagnostic,
            is_overridden_current_value,
        }
    }

    /// Gets the property.
    pub fn property(&self) -> &'static SparkProperty {
        self.property
    }

    /// Gets the current property value: a value of the type of the property.
    pub fn value(&self) -> &BoxedValue {
        &self.value
    }

    /// Gets the priority of the current value.
    pub fn priority(&self) -> BindingPriority {
        self.priority
    }

    /// Gets a diagnostic string.
    pub fn diagnostic(&self) -> Option<&str> {
        self.diagnostic.as_deref()
    }

    /// Gets a value indicating whether the [`value`](Self::value) was
    /// overridden by a call to
    /// [`SparkObject::set_current_value`](crate::SparkObject::set_current_value).
    pub fn is_overridden_current_value(&self) -> bool {
        self.is_overridden_current_value
    }
}
