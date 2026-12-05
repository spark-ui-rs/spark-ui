use crate::data::core::IndexerBindingExpression;
use crate::data::{BindingBase, BindingExpressionBase, BindingMode};
use crate::{Ref, SparkObject, SparkProperty};
use std::rc::Rc;

/// A binding to a registered property of another object: what the binding
/// indexer of [`SparkObject`] ([`SparkObject::indexer`]) produces.
#[derive(Clone)]
pub struct IndexerBinding {
    source: Ref<SparkObject>,
    /// The property of the source being bound.
    pub property: &'static SparkProperty,
    mode: BindingMode,
}

impl IndexerBinding {
    pub fn new(
        source: Ref<SparkObject>,
        property: &'static SparkProperty,
        mode: BindingMode,
    ) -> Self {
        Self {
            source,
            property,
            mode,
        }
    }

    pub fn source(&self) -> &Ref<SparkObject> {
        &self.source
    }

    pub fn mode(&self) -> BindingMode {
        self.mode
    }
}

impl BindingBase for IndexerBinding {
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn create_instance(
        &self,
        target: &SparkObject,
        target_property: Option<&'static SparkProperty>,
        _anchor: Option<&Ref<SparkObject>>,
    ) -> Rc<dyn BindingExpressionBase> {
        IndexerBindingExpression::new(
            &self.source,
            self.property,
            target,
            target_property,
            self.mode,
        )
    }
}
