//! XAML carrier of an actual Rust clock callback, supplied at the composition root.
use sparkboard_core::editor::EditorClock;
use spark_ui_base::{
    data::core::ValueTypes,
    metadata::{MarkupType, MarkupTyped},
};
use std::rc::Rc;

#[derive(Clone)]
pub struct ClockRef(EditorClock);
impl ClockRef {
    pub fn new(callback: EditorClock) -> Self {
        Self(callback)
    }
    pub fn callback(&self) -> EditorClock {
        self.0.clone()
    }
}
impl PartialEq for ClockRef {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ClockRef {}
#[doc(hidden)]
pub struct EditorClockMetadata;
spark_ui_base::spark_markup_type!(class EditorClockMetadata as "EditorClock" {
    namespace:"SparkBoard.Editor",this:ClockRef,handles:[ClockRef,Option<ClockRef>]
});
spark_ui_base::spark_rust_paths! {classes:[],types:[crate::EditorClockMetadata],contracts:[],generics:[],generic_contracts:[]}
pub(crate) fn register() {
    register_rust_paths();
    MarkupType::register(EditorClockMetadata::MARKUP);
    ValueTypes::register_global(ValueTypes::register_nullable::<ClockRef>);
}
