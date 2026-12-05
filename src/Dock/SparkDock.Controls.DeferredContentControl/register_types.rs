//! Source assembly, namespace and native metadata registration.
use crate::{DeferredContentControl, DeferredContentPresenter, DeferredContentScheduling};
use crate::{DeferredContentPresentationBudgetMode, DeferredContentPresentationTimeline};
use spark_ui_base::metadata::{
    MarkupAssembly, MarkupType, MarkupTyped, XmlnsDefinition, SPARK_XML_NAMESPACE,
};
use spark_ui_base::{StaticType, TypeInfo};
const NAMESPACES: &[(&str, &str)] = &[(
    "sparkdock_controls_deferred_content_control",
    "SparkDock.Controls.DeferredContentControl",
)];
/// The deferred-content library identity and original framework XML namespace mapping.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.Controls.DeferredContentControl",
    crate_name: "sparkdock_controls_deferred_content_control",
    xmlns_definitions: &[XmlnsDefinition {
        xml_namespace: SPARK_XML_NAMESPACE,
        namespace: "SparkDock.Controls.DeferredContentControl",
    }],
    xmlns_prefixes: &[],
    metadata: &[],
};
spark_ui_base::spark_rust_paths! {classes:[crate::DeferredContentControl,crate::DeferredContentPresenter],types:[crate::DeferredContentPresentationSettings,crate::DeferredContentScheduling,crate::DeferredContentPresentationBudgetMode,crate::DeferredContentPresentationTimeline],contracts:[crate::IDeferredContentPresentation],generics:[],generic_contracts:[]}
/// Registers native presentation metadata in the shared framework type system.
pub fn register_types() {
    spark_ui_controls::register_types();
    spark_ui_base::data::core::ValueTypes::register_nullable::<
        std::rc::Rc<DeferredContentPresentationTimeline>,
    >();
    TypeInfo::register_namespaces(NAMESPACES);
    TypeInfo::register_table(&[
        <DeferredContentControl as StaticType>::TYPE,
        <DeferredContentPresenter as StaticType>::TYPE,
        <DeferredContentScheduling as StaticType>::TYPE,
    ]);
    register_rust_paths();
    MarkupType::register_table(&[
        <crate::DeferredContentPresentationSettings as MarkupTyped>::MARKUP,
        <dyn crate::IDeferredContentPresentation as MarkupTyped>::MARKUP,
        <DeferredContentPresentationBudgetMode as MarkupTyped>::MARKUP,
        <DeferredContentPresentationTimeline as MarkupTyped>::MARKUP,
    ]);
    MarkupAssembly::register_table(&ASSEMBLY);
}
