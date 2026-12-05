//! The behaviors that validate a property of their control with a set of rules, the contract of
//! the rules and the rules (`Validation/`).

mod combo_box_validation_behavior;
mod contract;
mod numeric_up_down_validation_behavior;
mod property_validation_behavior;
mod rules;
mod slider_validation_behavior;
mod text_box_validation_behavior;

pub use self::combo_box_validation_behavior::ComboBoxValidationBehavior;
pub use self::contract::IValidationRule;
pub use self::numeric_up_down_validation_behavior::NumericUpDownValidationBehavior;
pub use self::property_validation_behavior::{PropertyValidationBehavior, ValidationRules};
pub use self::rules::{
    MaxValueValidationRule, MinLengthValidationRule, MinValueValidationRule, NotNullValidationRule,
    RangeValidationRule, RegexValidationRule, RequiredDateValidationRule,
    RequiredDecimalValidationRule, RequiredTextValidationRule,
};
pub use self::slider_validation_behavior::SliderValidationBehavior;
pub use self::text_box_validation_behavior::TextBoxValidationBehavior;

use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::metadata::{MarkupType, MarkupTyped};
use spark_ui_base::spark_markup_type;
use spark_ui_base::{Ref, SparkObject};

// The collection of the rules, whose items markup adds as the children of a validation behavior
// (its content).
spark_markup_type!(class ValidationRules {
    handles: [ValidationRules, Option<ValidationRules>],
    constructors: [() => ValidationRules::new],
    properties: [
        Count: i32 { get: |list: &ValidationRules| list.count() as i32 },
    ],
    methods: [fn Add(Ref<SparkObject>) => |list: &ValidationRules, item: Ref<SparkObject>| list.add(item)],
});

/// The markup types of the folder: the collection of the rules.
pub(super) const VALIDATION_MARKUP_TYPES: &[&MarkupType] =
    &[<ValidationRules as MarkupTyped>::MARKUP];

/// What the untyped value conversions must know about the types of the folder: the nullable form
/// of the collection of the rules.
pub(super) fn register_validation_value_types() {
    ValueTypes::register_nullable::<ValidationRules>();
}
