//! Port of `Diagnostics/SparkObjectExtensions.cs` (with the parts of
//! `SparkObject.GetDiagnosticInternal` and `ValueStore.GetDiagnostic` it
//! is built on).

use super::{SparkPropertyValue, ValueStoreDiagnostic};
use crate::data::BindingPriority;
use crate::{SparkObject, SparkProperty};

/// Defines diagnostic extensions on [`SparkObject`]s.
pub trait SparkObjectDiagnosticExtensions {
    /// Gets a diagnostic for a [`SparkProperty`] on a [`SparkObject`]: a
    /// [`SparkPropertyValue`] that can be used to diagnose the state of the
    /// property on the object.
    fn get_diagnostic(&self, property: &'static SparkProperty) -> SparkPropertyValue;

    /// Gets a [`ValueStoreDiagnostic`]: the frames of values that are
    /// applied to the object.
    fn get_value_store_diagnostic(&self) -> ValueStoreDiagnostic;
}

impl SparkObjectDiagnosticExtensions for SparkObject {
    fn get_diagnostic(&self, property: &'static SparkProperty) -> SparkPropertyValue {
        // `SparkObject.GetDiagnosticInternal`
        if property.is_direct() {
            return SparkPropertyValue::new(
                property,
                self.get_value_untyped(property),
                BindingPriority::LocalValue,
                None,
                false,
            );
        }

        // `ValueStore.GetDiagnostic`: the effective value of the object, else
        // the value it inherits, else the default value of the property.
        let values = self.values();
        let (value, priority, overridden) = match values.get_effective_value(property) {
            Some(effective) => (
                effective.boxed_value(),
                effective.priority(),
                effective.is_overriden_current_value(),
            ),
            None => {
                let inherited = if property.inherits() {
                    values.try_get_inherited_value(property)
                } else {
                    None
                };
                match inherited {
                    Some(inherited) => (inherited.boxed_value(), BindingPriority::Inherited, false),
                    None => (
                        self.get_value_untyped(property),
                        BindingPriority::Unset,
                        false,
                    ),
                }
            }
        };

        SparkPropertyValue::new(property, value, priority, None, overridden)
    }

    fn get_value_store_diagnostic(&self) -> ValueStoreDiagnostic {
        self.values().get_store_diagnostic()
    }
}
