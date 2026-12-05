use super::TemplatedControl;
use spark_ui_base::controls::NameScopeRef;
use spark_ui_base::interactivity::RoutedEventArgs;
use spark_ui_base::spark_routed_event_args;

/// Holds the details of the `TemplateApplied` event.
#[derive(Clone)]
pub struct TemplateAppliedEventArgs {
    base: RoutedEventArgs,
    name_scope: NameScopeRef,
}

spark_routed_event_args!(TemplateAppliedEventArgs: RoutedEventArgs);

impl TemplateAppliedEventArgs {
    /// Creates the args for the name scope of the applied template.
    pub fn new(name_scope: NameScopeRef) -> Self {
        Self {
            base: RoutedEventArgs::with_event(TemplatedControl::template_applied_event()),
            name_scope,
        }
    }

    /// The name scope of the applied template.
    pub fn name_scope(&self) -> &NameScopeRef {
        &self.name_scope
    }
}
