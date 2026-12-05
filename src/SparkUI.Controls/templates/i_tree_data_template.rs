use super::IDataTemplate;
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{BoxedValue, SparkObject, SparkProperty};
use std::rc::Rc;

/// Interface representing a template used to build hierarchical data.
pub trait ITreeDataTemplate: IDataTemplate {
    /// Binds the children of the specified item to a property on a target
    /// object.
    fn bind_children(
        &self,
        target: &SparkObject,
        target_property: &'static SparkProperty,
        item: &BoxedValue,
    ) -> Rc<dyn IDisposable>;
}

/// Handles compare by identity (reference equality), so that they can be
/// held in property and untyped values.
impl PartialEq for dyn ITreeDataTemplate {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        std::ptr::addr_eq(self as *const Self, other as *const Self)
    }
}
