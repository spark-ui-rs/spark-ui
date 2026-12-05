//! Original static field/method metadata, sharing the actual attached property registrations.
use super::ScreenKeyboardInput;
use spark_ui_base::{
    BoxedValue, SparkObject, SparkProperty, Ref,
    metadata::{MarkupType, MarkupTyped},
};
spark_ui_base::spark_markup_type!(static ScreenKeyboardInput {
 namespace:"SparkBoard.Controls",type_info:ScreenKeyboardInput,
 fields:[
 InputKindProperty:&'static SparkProperty => ScreenKeyboardInput::input_kind_property,
 EnterActionProperty:&'static SparkProperty => ScreenKeyboardInput::enter_action_property,
 CapitalizationProperty:&'static SparkProperty => ScreenKeyboardInput::capitalization_property,
 SuggestionsEnabledProperty:&'static SparkProperty => ScreenKeyboardInput::suggestions_enabled_property,
 IsPrivateProperty:&'static SparkProperty => ScreenKeyboardInput::is_private_property,
 IsEnabledProperty:&'static SparkProperty => ScreenKeyboardInput::is_enabled_property
 ],methods:[
 static try fn GetInputKind(Option<Ref<SparkObject>>)->Option<BoxedValue> =>(|element:Option<Ref<SparkObject>>|ScreenKeyboardInput::get_input_kind_nullable(element.as_deref())),
 static try fn SetInputKind(Option<Ref<SparkObject>>,Option<BoxedValue>) =>(|element:Option<Ref<SparkObject>>,value|ScreenKeyboardInput::set_input_kind_nullable(element.as_deref(),value)),
 static try fn GetEnterAction(Option<Ref<SparkObject>>)->Option<BoxedValue> =>(|element:Option<Ref<SparkObject>>|ScreenKeyboardInput::get_enter_action_nullable(element.as_deref())),
 static try fn SetEnterAction(Option<Ref<SparkObject>>,Option<BoxedValue>) =>(|element:Option<Ref<SparkObject>>,value|ScreenKeyboardInput::set_enter_action_nullable(element.as_deref(),value)),
 static try fn GetCapitalization(Option<Ref<SparkObject>>)->Option<BoxedValue> =>(|element:Option<Ref<SparkObject>>|ScreenKeyboardInput::get_capitalization_nullable(element.as_deref())),
 static try fn SetCapitalization(Option<Ref<SparkObject>>,Option<BoxedValue>) =>(|element:Option<Ref<SparkObject>>,value|ScreenKeyboardInput::set_capitalization_nullable(element.as_deref(),value)),
 static try fn GetSuggestionsEnabled(Option<Ref<SparkObject>>)->bool =>(|element:Option<Ref<SparkObject>>|ScreenKeyboardInput::get_suggestions_enabled_nullable(element.as_deref())),
 static try fn SetSuggestionsEnabled(Option<Ref<SparkObject>>,bool) =>(|element:Option<Ref<SparkObject>>,value|ScreenKeyboardInput::set_suggestions_enabled_nullable(element.as_deref(),value)),
 static try fn GetIsPrivate(Option<Ref<SparkObject>>)->bool =>(|element:Option<Ref<SparkObject>>|ScreenKeyboardInput::get_is_private_nullable(element.as_deref())),
 static try fn SetIsPrivate(Option<Ref<SparkObject>>,bool) =>(|element:Option<Ref<SparkObject>>,value|ScreenKeyboardInput::set_is_private_nullable(element.as_deref(),value)),
 static try fn GetIsEnabled(Option<Ref<SparkObject>>)->bool =>(|element:Option<Ref<SparkObject>>|ScreenKeyboardInput::get_is_enabled_nullable(element.as_deref())),
 static try fn SetIsEnabled(Option<Ref<SparkObject>>,bool) =>(|element:Option<Ref<SparkObject>>,value|ScreenKeyboardInput::set_is_enabled_nullable(element.as_deref(),value))
 ]
});
spark_ui_base::spark_rust_paths! {classes:[],types:[crate::input::ScreenKeyboardInput],contracts:[],generics:[],generic_contracts:[]}
pub(crate) fn register() {
    register_rust_paths();
    MarkupType::register_all(&[ScreenKeyboardInput::MARKUP]);
}
