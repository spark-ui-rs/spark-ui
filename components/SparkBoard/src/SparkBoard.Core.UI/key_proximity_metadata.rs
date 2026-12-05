//! Native XAML carrier for a Rust callback. Closures are supplied at the composition root.
use sparkboard_core::text::KeyProximity;
use spark_ui_base::{
    data::core::ValueTypes,
    metadata::{MarkupType, MarkupTyped},
};
use std::rc::Rc;

#[derive(Clone)]
pub struct KeyProximityRef(KeyProximity);
impl KeyProximityRef {
    pub fn new(callback: KeyProximity) -> Self {
        Self(callback)
    }
    pub fn callback(&self) -> KeyProximity {
        self.0.clone()
    }
}
impl PartialEq for KeyProximityRef {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for KeyProximityRef {}
#[doc(hidden)]
pub struct KeyProximityMetadata;
spark_ui_base::spark_markup_type!(class KeyProximityMetadata as "KeyProximity" {
    namespace:"SparkBoard.Text",this:KeyProximityRef,
    handles:[KeyProximityRef,Option<KeyProximityRef>]
});
spark_ui_base::spark_rust_paths! {classes:[],types:[crate::KeyProximityMetadata],contracts:[],generics:[],generic_contracts:[]}
pub(crate) fn register() {
    register_rust_paths();
    MarkupType::register(KeyProximityMetadata::MARKUP);
    ValueTypes::register_global(register_values);
}
fn register_values() {
    ValueTypes::register_nullable::<KeyProximityRef>();
    spark_ui_base::__spark_compiler_metadata! {
        spark_ui_base::metadata::register_type_rust_paths(&[
            (||std::any::TypeId::of::<KeyProximityRef>(),"::sparkboard_core_ui::KeyProximityRef")
        ]);
    }
}
