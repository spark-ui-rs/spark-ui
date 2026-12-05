//! Inherited typography attached properties over the shared font-feature pipeline.
//! The formatter consumes resolved values; these properties never rewrite text.

use super::{TextElement, TypographyFormat};
use spark_ui_base::media::{
    FontCapitals, FontEastAsianLanguage, FontEastAsianWidths, FontFeatureCollection, FontFraction,
    FontNumeralAlignment, FontNumeralStyle, FontVariants,
};
use spark_ui_base::{
    spark_properties, spark_static_type, AttachedProperty, Ref, SparkObject, SparkProperty,
    StyledPropertyOptions, TypeInfo,
};
use std::cell::Cell;

/// Selects named OpenType features through inherited attached properties.
///
/// Fonts supply the actual glyph substitutions and positioning. An unsupported
/// feature leaves the text as the font shapes it; no synthetic glyph or text
/// conversion is introduced. The existing raw `FontFeatures` collection is an
/// explicit final override layer and retains its original order and ranges.
pub struct Typography;

spark_static_type!(Typography);

/// What gives the effective font features of a text element from its inherited typography.
type Resolve = fn(&SparkObject) -> Option<FontFeatureCollection>;

spark_ui_base::spark_thread_local! {
    /// How the typography of an element is resolved, once a typography property changed on
    /// this thread. Until one does, the effective font features of a text element are its
    /// `FontFeatures`, read without the 43 inherited typography values.
    ///
    /// It is the function and not a flag so that what asks for the font features of every
    /// text (`effective_font_features`) does not name the resolution: an application that
    /// sets no typography property keeps neither it nor the 43 properties (docs/binary-size.md,
    /// 4.21).
    static TYPOGRAPHY_IN_USE: Cell<Option<Resolve>> = const { Cell::new(None) };
    /// The type that owns the typography properties, once one of them is registered on this
    /// thread: what `is_property` compares, for the same reason.
    static TYPOGRAPHY_TYPE: Cell<Option<&'static TypeInfo>> = const { Cell::new(None) };
}

/// The options of an inherited typography property, which marks typography in use
/// when its value changes.
fn options<T: spark_ui_base::StyledValue>(default_value: T) -> StyledPropertyOptions<T> {
    // A property is registered before it can change on an element.
    TYPOGRAPHY_TYPE.with(|type_| type_.set(Some(Typography::TYPE)));
    StyledPropertyOptions::new(default_value)
        .inherits(true)
        .notifying(|_, _| TYPOGRAPHY_IN_USE.with(|in_use| in_use.set(Some(resolve))))
}

/// The effective font features of `element` with its inherited typography.
fn resolve(element: &SparkObject) -> Option<FontFeatureCollection> {
    TypographyFormat::effective(element)
        .with_font_features(element.get_value(TextElement::font_features_property()))
}

spark_properties! {
    impl Typography {
        /// The inherited `AnnotationAlternates` property.
        pub fn annotation_alternates_property() -> AttachedProperty<i32> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "AnnotationAlternates", options(0),
            )
        }

        /// The inherited `EastAsianExpertForms` property.
        pub fn east_asian_expert_forms_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "EastAsianExpertForms", options(false),
            )
        }

        /// The inherited `EastAsianLanguage` property.
        pub fn east_asian_language_property() -> AttachedProperty<FontEastAsianLanguage> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "EastAsianLanguage", options(FontEastAsianLanguage::Normal),
            )
        }

        /// The inherited `EastAsianWidths` property.
        pub fn east_asian_widths_property() -> AttachedProperty<FontEastAsianWidths> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "EastAsianWidths", options(FontEastAsianWidths::Normal),
            )
        }

        /// The inherited `StandardLigatures` property.
        pub fn standard_ligatures_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StandardLigatures", options(true),
            )
        }

        /// The inherited `ContextualLigatures` property.
        pub fn contextual_ligatures_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "ContextualLigatures", options(true),
            )
        }

        /// The inherited `DiscretionaryLigatures` property.
        pub fn discretionary_ligatures_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "DiscretionaryLigatures", options(false),
            )
        }

        /// The inherited `HistoricalLigatures` property.
        pub fn historical_ligatures_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "HistoricalLigatures", options(false),
            )
        }

        /// The inherited `StandardSwashes` property.
        pub fn standard_swashes_property() -> AttachedProperty<i32> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StandardSwashes", options(0),
            )
        }

        /// The inherited `ContextualSwashes` property.
        pub fn contextual_swashes_property() -> AttachedProperty<i32> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "ContextualSwashes", options(0),
            )
        }

        /// The inherited `ContextualAlternates` property.
        pub fn contextual_alternates_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "ContextualAlternates", options(true),
            )
        }

        /// The inherited `StylisticAlternates` property.
        pub fn stylistic_alternates_property() -> AttachedProperty<i32> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticAlternates", options(0),
            )
        }

        /// The inherited `StylisticSet1` property.
        pub fn stylistic_set1_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet1", options(false),
            )
        }

        /// The inherited `StylisticSet2` property.
        pub fn stylistic_set2_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet2", options(false),
            )
        }

        /// The inherited `StylisticSet3` property.
        pub fn stylistic_set3_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet3", options(false),
            )
        }

        /// The inherited `StylisticSet4` property.
        pub fn stylistic_set4_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet4", options(false),
            )
        }

        /// The inherited `StylisticSet5` property.
        pub fn stylistic_set5_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet5", options(false),
            )
        }

        /// The inherited `StylisticSet6` property.
        pub fn stylistic_set6_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet6", options(false),
            )
        }

        /// The inherited `StylisticSet7` property.
        pub fn stylistic_set7_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet7", options(false),
            )
        }

        /// The inherited `StylisticSet8` property.
        pub fn stylistic_set8_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet8", options(false),
            )
        }

        /// The inherited `StylisticSet9` property.
        pub fn stylistic_set9_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet9", options(false),
            )
        }

        /// The inherited `StylisticSet10` property.
        pub fn stylistic_set10_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet10", options(false),
            )
        }

        /// The inherited `StylisticSet11` property.
        pub fn stylistic_set11_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet11", options(false),
            )
        }

        /// The inherited `StylisticSet12` property.
        pub fn stylistic_set12_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet12", options(false),
            )
        }

        /// The inherited `StylisticSet13` property.
        pub fn stylistic_set13_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet13", options(false),
            )
        }

        /// The inherited `StylisticSet14` property.
        pub fn stylistic_set14_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet14", options(false),
            )
        }

        /// The inherited `StylisticSet15` property.
        pub fn stylistic_set15_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet15", options(false),
            )
        }

        /// The inherited `StylisticSet16` property.
        pub fn stylistic_set16_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet16", options(false),
            )
        }

        /// The inherited `StylisticSet17` property.
        pub fn stylistic_set17_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet17", options(false),
            )
        }

        /// The inherited `StylisticSet18` property.
        pub fn stylistic_set18_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet18", options(false),
            )
        }

        /// The inherited `StylisticSet19` property.
        pub fn stylistic_set19_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet19", options(false),
            )
        }

        /// The inherited `StylisticSet20` property.
        pub fn stylistic_set20_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "StylisticSet20", options(false),
            )
        }

        /// The inherited `Capitals` property.
        pub fn capitals_property() -> AttachedProperty<FontCapitals> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "Capitals", options(FontCapitals::Normal),
            )
        }

        /// The inherited `CapitalSpacing` property.
        pub fn capital_spacing_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "CapitalSpacing", options(false),
            )
        }

        /// The inherited `Kerning` property.
        pub fn kerning_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "Kerning", options(true),
            )
        }

        /// The inherited `CaseSensitiveForms` property.
        pub fn case_sensitive_forms_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "CaseSensitiveForms", options(false),
            )
        }

        /// The inherited `HistoricalForms` property.
        pub fn historical_forms_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "HistoricalForms", options(false),
            )
        }

        /// The inherited `Fraction` property.
        pub fn fraction_property() -> AttachedProperty<FontFraction> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "Fraction", options(FontFraction::Normal),
            )
        }

        /// The inherited `NumeralStyle` property.
        pub fn numeral_style_property() -> AttachedProperty<FontNumeralStyle> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "NumeralStyle", options(FontNumeralStyle::Normal),
            )
        }

        /// The inherited `NumeralAlignment` property.
        pub fn numeral_alignment_property() -> AttachedProperty<FontNumeralAlignment> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "NumeralAlignment", options(FontNumeralAlignment::Normal),
            )
        }

        /// The inherited `SlashedZero` property.
        pub fn slashed_zero_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "SlashedZero", options(false),
            )
        }

        /// The inherited `MathematicalGreek` property.
        pub fn mathematical_greek_property() -> AttachedProperty<bool> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "MathematicalGreek", options(false),
            )
        }

        /// The inherited `Variants` property.
        pub fn variants_property() -> AttachedProperty<FontVariants> {
            SparkProperty::register_attached_with::<Typography, SparkObject, _>(
                "Variants", options(FontVariants::Normal),
            )
        }

    }
}

impl Typography {
    fn static_constructor() {}

    pub fn get_annotation_alternates(element: &SparkObject) -> i32 {
        element.get_value(Self::annotation_alternates_property())
    }

    pub fn set_annotation_alternates(element: &SparkObject, value: i32) {
        element.set_value(Self::annotation_alternates_property(), value);
    }

    pub fn get_east_asian_expert_forms(element: &SparkObject) -> bool {
        element.get_value(Self::east_asian_expert_forms_property())
    }

    pub fn set_east_asian_expert_forms(element: &SparkObject, value: bool) {
        element.set_value(Self::east_asian_expert_forms_property(), value);
    }

    pub fn get_east_asian_language(element: &SparkObject) -> FontEastAsianLanguage {
        element.get_value(Self::east_asian_language_property())
    }

    pub fn set_east_asian_language(element: &SparkObject, value: FontEastAsianLanguage) {
        element.set_value(Self::east_asian_language_property(), value);
    }

    pub fn get_east_asian_widths(element: &SparkObject) -> FontEastAsianWidths {
        element.get_value(Self::east_asian_widths_property())
    }

    pub fn set_east_asian_widths(element: &SparkObject, value: FontEastAsianWidths) {
        element.set_value(Self::east_asian_widths_property(), value);
    }

    pub fn get_standard_ligatures(element: &SparkObject) -> bool {
        element.get_value(Self::standard_ligatures_property())
    }

    pub fn set_standard_ligatures(element: &SparkObject, value: bool) {
        element.set_value(Self::standard_ligatures_property(), value);
    }

    pub fn get_contextual_ligatures(element: &SparkObject) -> bool {
        element.get_value(Self::contextual_ligatures_property())
    }

    pub fn set_contextual_ligatures(element: &SparkObject, value: bool) {
        element.set_value(Self::contextual_ligatures_property(), value);
    }

    pub fn get_discretionary_ligatures(element: &SparkObject) -> bool {
        element.get_value(Self::discretionary_ligatures_property())
    }

    pub fn set_discretionary_ligatures(element: &SparkObject, value: bool) {
        element.set_value(Self::discretionary_ligatures_property(), value);
    }

    pub fn get_historical_ligatures(element: &SparkObject) -> bool {
        element.get_value(Self::historical_ligatures_property())
    }

    pub fn set_historical_ligatures(element: &SparkObject, value: bool) {
        element.set_value(Self::historical_ligatures_property(), value);
    }

    pub fn get_standard_swashes(element: &SparkObject) -> i32 {
        element.get_value(Self::standard_swashes_property())
    }

    pub fn set_standard_swashes(element: &SparkObject, value: i32) {
        element.set_value(Self::standard_swashes_property(), value);
    }

    pub fn get_contextual_swashes(element: &SparkObject) -> i32 {
        element.get_value(Self::contextual_swashes_property())
    }

    pub fn set_contextual_swashes(element: &SparkObject, value: i32) {
        element.set_value(Self::contextual_swashes_property(), value);
    }

    pub fn get_contextual_alternates(element: &SparkObject) -> bool {
        element.get_value(Self::contextual_alternates_property())
    }

    pub fn set_contextual_alternates(element: &SparkObject, value: bool) {
        element.set_value(Self::contextual_alternates_property(), value);
    }

    pub fn get_stylistic_alternates(element: &SparkObject) -> i32 {
        element.get_value(Self::stylistic_alternates_property())
    }

    pub fn set_stylistic_alternates(element: &SparkObject, value: i32) {
        element.set_value(Self::stylistic_alternates_property(), value);
    }

    pub fn get_stylistic_set1(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set1_property())
    }

    pub fn set_stylistic_set1(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set1_property(), value);
    }

    pub fn get_stylistic_set2(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set2_property())
    }

    pub fn set_stylistic_set2(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set2_property(), value);
    }

    pub fn get_stylistic_set3(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set3_property())
    }

    pub fn set_stylistic_set3(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set3_property(), value);
    }

    pub fn get_stylistic_set4(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set4_property())
    }

    pub fn set_stylistic_set4(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set4_property(), value);
    }

    pub fn get_stylistic_set5(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set5_property())
    }

    pub fn set_stylistic_set5(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set5_property(), value);
    }

    pub fn get_stylistic_set6(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set6_property())
    }

    pub fn set_stylistic_set6(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set6_property(), value);
    }

    pub fn get_stylistic_set7(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set7_property())
    }

    pub fn set_stylistic_set7(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set7_property(), value);
    }

    pub fn get_stylistic_set8(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set8_property())
    }

    pub fn set_stylistic_set8(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set8_property(), value);
    }

    pub fn get_stylistic_set9(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set9_property())
    }

    pub fn set_stylistic_set9(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set9_property(), value);
    }

    pub fn get_stylistic_set10(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set10_property())
    }

    pub fn set_stylistic_set10(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set10_property(), value);
    }

    pub fn get_stylistic_set11(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set11_property())
    }

    pub fn set_stylistic_set11(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set11_property(), value);
    }

    pub fn get_stylistic_set12(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set12_property())
    }

    pub fn set_stylistic_set12(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set12_property(), value);
    }

    pub fn get_stylistic_set13(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set13_property())
    }

    pub fn set_stylistic_set13(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set13_property(), value);
    }

    pub fn get_stylistic_set14(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set14_property())
    }

    pub fn set_stylistic_set14(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set14_property(), value);
    }

    pub fn get_stylistic_set15(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set15_property())
    }

    pub fn set_stylistic_set15(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set15_property(), value);
    }

    pub fn get_stylistic_set16(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set16_property())
    }

    pub fn set_stylistic_set16(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set16_property(), value);
    }

    pub fn get_stylistic_set17(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set17_property())
    }

    pub fn set_stylistic_set17(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set17_property(), value);
    }

    pub fn get_stylistic_set18(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set18_property())
    }

    pub fn set_stylistic_set18(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set18_property(), value);
    }

    pub fn get_stylistic_set19(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set19_property())
    }

    pub fn set_stylistic_set19(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set19_property(), value);
    }

    pub fn get_stylistic_set20(element: &SparkObject) -> bool {
        element.get_value(Self::stylistic_set20_property())
    }

    pub fn set_stylistic_set20(element: &SparkObject, value: bool) {
        element.set_value(Self::stylistic_set20_property(), value);
    }

    pub fn get_capitals(element: &SparkObject) -> FontCapitals {
        element.get_value(Self::capitals_property())
    }

    pub fn set_capitals(element: &SparkObject, value: FontCapitals) {
        element.set_value(Self::capitals_property(), value);
    }

    pub fn get_capital_spacing(element: &SparkObject) -> bool {
        element.get_value(Self::capital_spacing_property())
    }

    pub fn set_capital_spacing(element: &SparkObject, value: bool) {
        element.set_value(Self::capital_spacing_property(), value);
    }

    pub fn get_kerning(element: &SparkObject) -> bool {
        element.get_value(Self::kerning_property())
    }

    pub fn set_kerning(element: &SparkObject, value: bool) {
        element.set_value(Self::kerning_property(), value);
    }

    pub fn get_case_sensitive_forms(element: &SparkObject) -> bool {
        element.get_value(Self::case_sensitive_forms_property())
    }

    pub fn set_case_sensitive_forms(element: &SparkObject, value: bool) {
        element.set_value(Self::case_sensitive_forms_property(), value);
    }

    pub fn get_historical_forms(element: &SparkObject) -> bool {
        element.get_value(Self::historical_forms_property())
    }

    pub fn set_historical_forms(element: &SparkObject, value: bool) {
        element.set_value(Self::historical_forms_property(), value);
    }

    pub fn get_fraction(element: &SparkObject) -> FontFraction {
        element.get_value(Self::fraction_property())
    }

    pub fn set_fraction(element: &SparkObject, value: FontFraction) {
        element.set_value(Self::fraction_property(), value);
    }

    pub fn get_numeral_style(element: &SparkObject) -> FontNumeralStyle {
        element.get_value(Self::numeral_style_property())
    }

    pub fn set_numeral_style(element: &SparkObject, value: FontNumeralStyle) {
        element.set_value(Self::numeral_style_property(), value);
    }

    pub fn get_numeral_alignment(element: &SparkObject) -> FontNumeralAlignment {
        element.get_value(Self::numeral_alignment_property())
    }

    pub fn set_numeral_alignment(element: &SparkObject, value: FontNumeralAlignment) {
        element.set_value(Self::numeral_alignment_property(), value);
    }

    pub fn get_slashed_zero(element: &SparkObject) -> bool {
        element.get_value(Self::slashed_zero_property())
    }

    pub fn set_slashed_zero(element: &SparkObject, value: bool) {
        element.set_value(Self::slashed_zero_property(), value);
    }

    pub fn get_mathematical_greek(element: &SparkObject) -> bool {
        element.get_value(Self::mathematical_greek_property())
    }

    pub fn set_mathematical_greek(element: &SparkObject, value: bool) {
        element.set_value(Self::mathematical_greek_property(), value);
    }

    pub fn get_variants(element: &SparkObject) -> FontVariants {
        element.get_value(Self::variants_property())
    }

    pub fn set_variants(element: &SparkObject, value: FontVariants) {
        element.set_value(Self::variants_property(), value);
    }

    /// Whether a typography property changed on this thread (see `TYPOGRAPHY_IN_USE`).
    pub(crate) fn is_in_use() -> bool {
        TYPOGRAPHY_IN_USE.with(|in_use| in_use.get().is_some())
    }

    /// Whether `property` is a typography property. Before one is registered none is, and the
    /// type of the properties is not named here (see `TYPOGRAPHY_TYPE`).
    pub(crate) fn is_property(property: &SparkProperty) -> bool {
        TYPOGRAPHY_TYPE
            .with(|type_| type_.get())
            .is_some_and(|type_| property.owner_type() == type_)
    }

    /// Resolves inherited typography before appending explicit font features.
    /// The assigned collection is not modified or retained by a derived collection.
    pub fn effective_font_features(element: &SparkObject) -> Option<FontFeatureCollection> {
        match TYPOGRAPHY_IN_USE.with(|in_use| in_use.get()) {
            None => element.get_value(TextElement::font_features_property()),
            Some(resolve) => resolve(element),
        }
    }
}

spark_ui_base::spark_markup_type!(static Typography {
    namespace: "SparkUI.Controls.Documents",
    type_info: Typography,
    methods: [
        static fn GetAnnotationAlternates(Ref<SparkObject>) -> i32 =>
            |element: Ref<SparkObject>| Typography::get_annotation_alternates(&element),
        static fn SetAnnotationAlternates(Ref<SparkObject>, i32) =>
            |element: Ref<SparkObject>, value: i32| Typography::set_annotation_alternates(&element, value),
        static fn GetEastAsianExpertForms(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_east_asian_expert_forms(&element),
        static fn SetEastAsianExpertForms(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_east_asian_expert_forms(&element, value),
        static fn GetEastAsianLanguage(Ref<SparkObject>) -> FontEastAsianLanguage =>
            |element: Ref<SparkObject>| Typography::get_east_asian_language(&element),
        static fn SetEastAsianLanguage(Ref<SparkObject>, FontEastAsianLanguage) =>
            |element: Ref<SparkObject>, value: FontEastAsianLanguage| Typography::set_east_asian_language(&element, value),
        static fn GetEastAsianWidths(Ref<SparkObject>) -> FontEastAsianWidths =>
            |element: Ref<SparkObject>| Typography::get_east_asian_widths(&element),
        static fn SetEastAsianWidths(Ref<SparkObject>, FontEastAsianWidths) =>
            |element: Ref<SparkObject>, value: FontEastAsianWidths| Typography::set_east_asian_widths(&element, value),
        static fn GetStandardLigatures(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_standard_ligatures(&element),
        static fn SetStandardLigatures(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_standard_ligatures(&element, value),
        static fn GetContextualLigatures(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_contextual_ligatures(&element),
        static fn SetContextualLigatures(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_contextual_ligatures(&element, value),
        static fn GetDiscretionaryLigatures(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_discretionary_ligatures(&element),
        static fn SetDiscretionaryLigatures(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_discretionary_ligatures(&element, value),
        static fn GetHistoricalLigatures(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_historical_ligatures(&element),
        static fn SetHistoricalLigatures(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_historical_ligatures(&element, value),
        static fn GetStandardSwashes(Ref<SparkObject>) -> i32 =>
            |element: Ref<SparkObject>| Typography::get_standard_swashes(&element),
        static fn SetStandardSwashes(Ref<SparkObject>, i32) =>
            |element: Ref<SparkObject>, value: i32| Typography::set_standard_swashes(&element, value),
        static fn GetContextualSwashes(Ref<SparkObject>) -> i32 =>
            |element: Ref<SparkObject>| Typography::get_contextual_swashes(&element),
        static fn SetContextualSwashes(Ref<SparkObject>, i32) =>
            |element: Ref<SparkObject>, value: i32| Typography::set_contextual_swashes(&element, value),
        static fn GetContextualAlternates(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_contextual_alternates(&element),
        static fn SetContextualAlternates(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_contextual_alternates(&element, value),
        static fn GetStylisticAlternates(Ref<SparkObject>) -> i32 =>
            |element: Ref<SparkObject>| Typography::get_stylistic_alternates(&element),
        static fn SetStylisticAlternates(Ref<SparkObject>, i32) =>
            |element: Ref<SparkObject>, value: i32| Typography::set_stylistic_alternates(&element, value),
        static fn GetStylisticSet1(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set1(&element),
        static fn SetStylisticSet1(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set1(&element, value),
        static fn GetStylisticSet2(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set2(&element),
        static fn SetStylisticSet2(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set2(&element, value),
        static fn GetStylisticSet3(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set3(&element),
        static fn SetStylisticSet3(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set3(&element, value),
        static fn GetStylisticSet4(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set4(&element),
        static fn SetStylisticSet4(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set4(&element, value),
        static fn GetStylisticSet5(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set5(&element),
        static fn SetStylisticSet5(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set5(&element, value),
        static fn GetStylisticSet6(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set6(&element),
        static fn SetStylisticSet6(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set6(&element, value),
        static fn GetStylisticSet7(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set7(&element),
        static fn SetStylisticSet7(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set7(&element, value),
        static fn GetStylisticSet8(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set8(&element),
        static fn SetStylisticSet8(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set8(&element, value),
        static fn GetStylisticSet9(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set9(&element),
        static fn SetStylisticSet9(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set9(&element, value),
        static fn GetStylisticSet10(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set10(&element),
        static fn SetStylisticSet10(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set10(&element, value),
        static fn GetStylisticSet11(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set11(&element),
        static fn SetStylisticSet11(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set11(&element, value),
        static fn GetStylisticSet12(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set12(&element),
        static fn SetStylisticSet12(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set12(&element, value),
        static fn GetStylisticSet13(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set13(&element),
        static fn SetStylisticSet13(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set13(&element, value),
        static fn GetStylisticSet14(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set14(&element),
        static fn SetStylisticSet14(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set14(&element, value),
        static fn GetStylisticSet15(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set15(&element),
        static fn SetStylisticSet15(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set15(&element, value),
        static fn GetStylisticSet16(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set16(&element),
        static fn SetStylisticSet16(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set16(&element, value),
        static fn GetStylisticSet17(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set17(&element),
        static fn SetStylisticSet17(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set17(&element, value),
        static fn GetStylisticSet18(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set18(&element),
        static fn SetStylisticSet18(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set18(&element, value),
        static fn GetStylisticSet19(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set19(&element),
        static fn SetStylisticSet19(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set19(&element, value),
        static fn GetStylisticSet20(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_stylistic_set20(&element),
        static fn SetStylisticSet20(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_stylistic_set20(&element, value),
        static fn GetCapitals(Ref<SparkObject>) -> FontCapitals =>
            |element: Ref<SparkObject>| Typography::get_capitals(&element),
        static fn SetCapitals(Ref<SparkObject>, FontCapitals) =>
            |element: Ref<SparkObject>, value: FontCapitals| Typography::set_capitals(&element, value),
        static fn GetCapitalSpacing(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_capital_spacing(&element),
        static fn SetCapitalSpacing(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_capital_spacing(&element, value),
        static fn GetKerning(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_kerning(&element),
        static fn SetKerning(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_kerning(&element, value),
        static fn GetCaseSensitiveForms(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_case_sensitive_forms(&element),
        static fn SetCaseSensitiveForms(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_case_sensitive_forms(&element, value),
        static fn GetHistoricalForms(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_historical_forms(&element),
        static fn SetHistoricalForms(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_historical_forms(&element, value),
        static fn GetFraction(Ref<SparkObject>) -> FontFraction =>
            |element: Ref<SparkObject>| Typography::get_fraction(&element),
        static fn SetFraction(Ref<SparkObject>, FontFraction) =>
            |element: Ref<SparkObject>, value: FontFraction| Typography::set_fraction(&element, value),
        static fn GetNumeralStyle(Ref<SparkObject>) -> FontNumeralStyle =>
            |element: Ref<SparkObject>| Typography::get_numeral_style(&element),
        static fn SetNumeralStyle(Ref<SparkObject>, FontNumeralStyle) =>
            |element: Ref<SparkObject>, value: FontNumeralStyle| Typography::set_numeral_style(&element, value),
        static fn GetNumeralAlignment(Ref<SparkObject>) -> FontNumeralAlignment =>
            |element: Ref<SparkObject>| Typography::get_numeral_alignment(&element),
        static fn SetNumeralAlignment(Ref<SparkObject>, FontNumeralAlignment) =>
            |element: Ref<SparkObject>, value: FontNumeralAlignment| Typography::set_numeral_alignment(&element, value),
        static fn GetSlashedZero(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_slashed_zero(&element),
        static fn SetSlashedZero(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_slashed_zero(&element, value),
        static fn GetMathematicalGreek(Ref<SparkObject>) -> bool =>
            |element: Ref<SparkObject>| Typography::get_mathematical_greek(&element),
        static fn SetMathematicalGreek(Ref<SparkObject>, bool) =>
            |element: Ref<SparkObject>, value: bool| Typography::set_mathematical_greek(&element, value),
        static fn GetVariants(Ref<SparkObject>) -> FontVariants =>
            |element: Ref<SparkObject>| Typography::get_variants(&element),
        static fn SetVariants(Ref<SparkObject>, FontVariants) =>
            |element: Ref<SparkObject>, value: FontVariants| Typography::set_variants(&element, value),
    ],
});

#[cfg(test)]
#[path = "typography_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "typography_layout_tests.rs"]
mod layout_tests;
