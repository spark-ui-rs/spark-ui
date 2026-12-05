//! Port of `XamlIl/Runtime/ISparkXamlIlControlTemplateProvider.cs`.

use spark_ui_base::spark_markup_type;
use std::rc::Rc;

/// A marker service: present in the service provider while the content of
/// a control template is being built.
pub trait ISparkXamlIlControlTemplateProvider {}

impl PartialEq for dyn ISparkXamlIlControlTemplateProvider {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::addr_eq(self, other)
    }
}

spark_markup_type!(interface dyn ISparkXamlIlControlTemplateProvider as "ISparkXamlIlControlTemplateProvider" {
    this: Rc<dyn ISparkXamlIlControlTemplateProvider>,
    handles: [Rc<dyn ISparkXamlIlControlTemplateProvider>, Option<Rc<dyn ISparkXamlIlControlTemplateProvider>>],
});
