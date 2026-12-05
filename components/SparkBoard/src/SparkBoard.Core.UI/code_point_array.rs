//! Native metadata over the actual fixed-length code-point buffer.
use sparkboard_core::layouts::CodePointArray;
use spark_ui_base::{
    data::core::ValueTypes,
    metadata::{MarkupType, MarkupTyped},
};
#[doc(hidden)]
pub struct CodePointArrayMetadata;
spark_ui_base::spark_markup_type!(class CodePointArrayMetadata as "CodePointArray" {
 namespace:"SparkBoard.Layouts",this:CodePointArray,handles:[CodePointArray,Option<CodePointArray>],
 properties:[Length:usize{get:CodePointArray::len},IsEmpty:bool{get:CodePointArray::is_empty}],
 indexers:[(i32)->i32{try_get:CodePointArray::get,try_set:CodePointArray::set}]
});
spark_ui_base::spark_rust_paths! {classes:[],types:[crate::CodePointArrayMetadata],contracts:[],generics:[],generic_contracts:[]}
pub(crate) fn register() {
    register_rust_paths();
    MarkupType::register(CodePointArrayMetadata::MARKUP);
    ValueTypes::register_global(ValueTypes::register_nullable::<CodePointArray>);
}
