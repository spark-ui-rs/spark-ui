//! Selected source static API; installation methods remain explicitly unavailable.
use super::EmojiFontFallback;
use sparkboard_core::text::Utf16Text;
use spark_ui_base::metadata::{MarkupType, MarkupTyped};
spark_ui_base::spark_markup_type!(static EmojiFontFallback {
 namespace:"SparkBoard.Controls",
 fields:[
  FamilyName:Utf16Text => EmojiFontFallback::family_name,
  DefaultNotoColorEmojiUrl:Utf16Text => EmojiFontFallback::default_noto_color_emoji_url
 ],
 methods:[static fn IsEmojiCodePoint(i32)->bool => EmojiFontFallback::is_emoji_code_point]
});
spark_ui_base::spark_rust_paths! {classes:[],types:[crate::EmojiFontFallback],contracts:[],generics:[],generic_contracts:[]}
pub(crate) fn register() {
    register_rust_paths();
    MarkupType::register_all(&[EmojiFontFallback::MARKUP]);
}
