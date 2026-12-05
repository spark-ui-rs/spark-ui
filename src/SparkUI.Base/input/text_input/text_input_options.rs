use super::{TextInputContentType, TextInputReturnKeyType};
use crate::input::InputScopeNameValue;
use crate::{
    spark_property, AttachedProperty, SparkProperty, StyledElement, StyledPropertyOptions,
};
use std::rc::Rc;

/// Describes how a text input wants the input method of the platform to
/// behave: the properties are attached to a text editing control (they are
/// inherited) and gathered into a `TextInputOptions` value for the input
/// method.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextInputOptions {
    /// The content type (mostly for determining the shape of the virtual keyboard).
    pub content_type: TextInputContentType,

    /// Determines what the Return key says and how it behaves.
    pub return_key_type: TextInputReturnKeyType,

    /// Text is multiline.
    pub multiline: bool,

    /// Text is in lower case.
    pub lowercase: bool,

    /// Text is in upper case.
    pub uppercase: bool,

    /// Automatically capitalize letters at the start of the sentence.
    pub auto_capitalization: bool,

    /// Text contains sensitive data like card numbers and should not be stored.
    pub is_sensitive: bool,

    /// Determines whether text suggestions are shown; `None` leaves the decision to the platform.
    pub show_suggestions: Option<bool>,

    /// Hints about the locales (BCP 47 language tags) the user is expected to type in.
    pub locale_hints: Option<Rc<[String]>>,
}

crate::spark_static_type!(TextInputOptions);

crate::spark_properties! {
    impl TextInputOptions, also [
        TextInputOptions::content_type_property,
        TextInputOptions::input_scope_names_property,
        TextInputOptions::return_key_type_property,
        TextInputOptions::multiline_property,
        TextInputOptions::lowercase_property,
        TextInputOptions::uppercase_property,
        TextInputOptions::auto_capitalization_property,
        TextInputOptions::is_sensitive_property,
        TextInputOptions::show_suggestions_property,
        TextInputOptions::locale_hints_property,
    ] {}
}

impl TextInputOptions {
    /// Creates the options from the values of the attached properties of a
    /// control.
    pub fn from_styled_element(spark_object: &StyledElement) -> TextInputOptions {
        TextInputOptions {
            content_type: Self::get_content_type(spark_object),
            return_key_type: Self::get_return_key_type(spark_object),
            multiline: Self::get_multiline(spark_object),
            auto_capitalization: Self::get_auto_capitalization(spark_object),
            is_sensitive: Self::get_is_sensitive(spark_object),
            lowercase: Self::get_lowercase(spark_object),
            uppercase: Self::get_uppercase(spark_object),
            show_suggestions: Self::get_show_suggestions(spark_object),
            locale_hints: Self::get_locale_hints(spark_object),
        }
    }

    /// The default options.
    pub fn default_options() -> TextInputOptions {
        TextInputOptions::default()
    }

    spark_property!(for TextInputOptions;
        /// Defines the `InputScopeNames` attached property: the ordered, immutable input-scope
        /// hints of WinUI's `InputScope` (an addition, `docs/porting/winui-rich-text.md`). `None`
        /// or an empty list leaves the input method to `ContentType`.
        ///
        /// Within 0.4 the value is not a field of [`TextInputOptions`]: a backend reads it from
        /// the element, through [`TextInputMethodConnection::input_scope_names`](super::TextInputMethodConnection::input_scope_names)
        /// of a client that opted in to the connection.
        pub fn input_scope_names_property() -> AttachedProperty<Option<Rc<[InputScopeNameValue]>>> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "InputScopeNames",
                StyledPropertyOptions::new(None).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `InputScopeNames` property on a control.
    pub fn set_input_scope_names(
        spark_object: &StyledElement,
        value: Option<Rc<[InputScopeNameValue]>>,
    ) {
        spark_object.set_value(Self::input_scope_names_property(), value)
    }

    /// Gets the value of the attached `InputScopeNames` property of a control.
    pub fn get_input_scope_names(
        spark_object: &StyledElement,
    ) -> Option<Rc<[InputScopeNameValue]>> {
        spark_object.get_value(Self::input_scope_names_property())
    }

    /// The first input scope of a control, the one a platform with a single hint uses.
    pub fn get_effective_input_scope(spark_object: &StyledElement) -> Option<InputScopeNameValue> {
        Self::get_input_scope_names(spark_object).and_then(|names| names.first().copied())
    }

    /// The content type that best matches the first input scope of a control, or its
    /// `ContentType` without one: for a platform that has content types and no input scopes.
    pub fn get_effective_content_type(spark_object: &StyledElement) -> TextInputContentType {
        Self::get_effective_input_scope(spark_object).map_or_else(
            || Self::get_content_type(spark_object),
            InputScopeNameValue::content_type,
        )
    }

    spark_property!(for TextInputOptions;
        /// Defines the `ContentType` attached property.
        pub fn content_type_property() -> AttachedProperty<TextInputContentType> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "ContentType",
                StyledPropertyOptions::new(TextInputContentType::Normal).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `ContentType` property on a control.
    pub fn set_content_type(spark_object: &StyledElement, value: TextInputContentType) {
        spark_object.set_value(Self::content_type_property(), value)
    }

    /// Gets the value of the attached `ContentType` property of a control.
    pub fn get_content_type(spark_object: &StyledElement) -> TextInputContentType {
        spark_object.get_value(Self::content_type_property())
    }

    spark_property!(for TextInputOptions;
        /// Defines the `ReturnKeyType` attached property.
        pub fn return_key_type_property() -> AttachedProperty<TextInputReturnKeyType> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "ReturnKeyType",
                StyledPropertyOptions::new(TextInputReturnKeyType::Default).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `ReturnKeyType` property on a control.
    pub fn set_return_key_type(spark_object: &StyledElement, value: TextInputReturnKeyType) {
        spark_object.set_value(Self::return_key_type_property(), value)
    }

    /// Gets the value of the attached `ReturnKeyType` property of a control.
    pub fn get_return_key_type(spark_object: &StyledElement) -> TextInputReturnKeyType {
        spark_object.get_value(Self::return_key_type_property())
    }

    spark_property!(for TextInputOptions;
        /// Defines the `Multiline` attached property.
        pub fn multiline_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "Multiline",
                StyledPropertyOptions::new(false).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `Multiline` property on a control.
    pub fn set_multiline(spark_object: &StyledElement, value: bool) {
        spark_object.set_value(Self::multiline_property(), value)
    }

    /// Gets the value of the attached `Multiline` property of a control.
    pub fn get_multiline(spark_object: &StyledElement) -> bool {
        spark_object.get_value(Self::multiline_property())
    }

    spark_property!(for TextInputOptions;
        /// Defines the `Lowercase` attached property.
        pub fn lowercase_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "Lowercase",
                StyledPropertyOptions::new(false).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `Lowercase` property on a control.
    pub fn set_lowercase(spark_object: &StyledElement, value: bool) {
        spark_object.set_value(Self::lowercase_property(), value)
    }

    /// Gets the value of the attached `Lowercase` property of a control.
    pub fn get_lowercase(spark_object: &StyledElement) -> bool {
        spark_object.get_value(Self::lowercase_property())
    }

    spark_property!(for TextInputOptions;
        /// Defines the `Uppercase` attached property.
        pub fn uppercase_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "Uppercase",
                StyledPropertyOptions::new(false).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `Uppercase` property on a control.
    pub fn set_uppercase(spark_object: &StyledElement, value: bool) {
        spark_object.set_value(Self::uppercase_property(), value)
    }

    /// Gets the value of the attached `Uppercase` property of a control.
    pub fn get_uppercase(spark_object: &StyledElement) -> bool {
        spark_object.get_value(Self::uppercase_property())
    }

    spark_property!(for TextInputOptions;
        /// Defines the `AutoCapitalization` attached property.
        pub fn auto_capitalization_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "AutoCapitalization",
                StyledPropertyOptions::new(false).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `AutoCapitalization` property on a control.
    pub fn set_auto_capitalization(spark_object: &StyledElement, value: bool) {
        spark_object.set_value(Self::auto_capitalization_property(), value)
    }

    /// Gets the value of the attached `AutoCapitalization` property of a control.
    pub fn get_auto_capitalization(spark_object: &StyledElement) -> bool {
        spark_object.get_value(Self::auto_capitalization_property())
    }

    spark_property!(for TextInputOptions;
        /// Defines the `IsSensitive` attached property.
        pub fn is_sensitive_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "IsSensitive",
                StyledPropertyOptions::new(false).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `IsSensitive` property on a control.
    pub fn set_is_sensitive(spark_object: &StyledElement, value: bool) {
        spark_object.set_value(Self::is_sensitive_property(), value)
    }

    /// Gets the value of the attached `IsSensitive` property of a control.
    pub fn get_is_sensitive(spark_object: &StyledElement) -> bool {
        spark_object.get_value(Self::is_sensitive_property())
    }

    spark_property!(for TextInputOptions;
        /// Defines the `ShowSuggestions` attached property.
        pub fn show_suggestions_property() -> AttachedProperty<Option<bool>> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "ShowSuggestions",
                StyledPropertyOptions::new(None).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `ShowSuggestions` property on a control.
    pub fn set_show_suggestions(spark_object: &StyledElement, value: Option<bool>) {
        spark_object.set_value(Self::show_suggestions_property(), value)
    }

    /// Gets the value of the attached `ShowSuggestions` property of a control.
    pub fn get_show_suggestions(spark_object: &StyledElement) -> Option<bool> {
        spark_object.get_value(Self::show_suggestions_property())
    }

    spark_property!(for TextInputOptions;
        /// Defines the `LocaleHints` attached property.
        pub fn locale_hints_property() -> AttachedProperty<Option<Rc<[String]>>> {
            SparkProperty::register_attached_with::<TextInputOptions, StyledElement, _>(
                "LocaleHints",
                StyledPropertyOptions::new(None).inherits(true),
            )
        }
    );

    /// Sets the value of the attached `LocaleHints` property on a control.
    pub fn set_locale_hints(spark_object: &StyledElement, value: Option<Rc<[String]>>) {
        spark_object.set_value(Self::locale_hints_property(), value)
    }

    /// Gets the value of the attached `LocaleHints` property of a control.
    pub fn get_locale_hints(spark_object: &StyledElement) -> Option<Rc<[String]>> {
        spark_object.get_value(Self::locale_hints_property())
    }
}
