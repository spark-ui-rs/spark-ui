//! UI-independent native metadata over the original recycling model interfaces.
mod contract_metadata;
#[doc(hidden)]
pub use contract_metadata::{IControlRecyclingIdProviderMetadata, IControlRecyclingMetadata};
use spark_ui_base::{
    data::core::ValueTypes,
    metadata::{MarkupAssembly, MarkupType, MarkupTyped},
};
pub use sparkdock_controls_recycling_model::{IControlRecycling, IControlRecyclingIdProvider};
use std::rc::Rc;
/// Original logical recycling-model assembly identity.
pub static ASSEMBLY: MarkupAssembly = MarkupAssembly {
    name: "SparkDock.Controls.Recycling.Model",
    crate_name: "sparkdock_controls_recycling_model_ui",
    xmlns_definitions: &[],
    xmlns_prefixes: &[],
    metadata: &[],
};
spark_ui_base::spark_rust_paths! {classes:[],types:[],contracts:[crate::IControlRecyclingMetadata,crate::IControlRecyclingIdProviderMetadata],generics:[],generic_contracts:[]}
/// Registers source contract metadata and identities without importing UI controls.
pub fn register_types() {
    spark_ui_base::register_types();
    register_rust_paths();
    MarkupAssembly::register_table(&ASSEMBLY);
    MarkupType::register_table(&[
        <dyn IControlRecyclingMetadata>::MARKUP,
        <dyn IControlRecyclingIdProviderMetadata>::MARKUP,
    ]);
    ValueTypes::register_nullable::<Rc<dyn IControlRecycling>>();
    ValueTypes::register_nullable::<Rc<dyn IControlRecyclingIdProvider>>();
    ValueTypes::register_reference_identity::<Rc<dyn IControlRecycling>>(|value| {
        Rc::as_ptr(value).cast::<()>()
    });
    ValueTypes::register_reference_identity::<Rc<dyn IControlRecyclingIdProvider>>(|value| {
        Rc::as_ptr(value).cast::<()>()
    });
}

#[cfg(test)]
mod metadata_tests;
