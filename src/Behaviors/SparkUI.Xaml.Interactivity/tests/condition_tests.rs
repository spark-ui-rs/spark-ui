//! Ported from `tests/Xaml.Behaviors.Interactivity.UnitTests/ConditionTests.cs` of Xaml.Behaviors
//! (`ConditionTests` and `ConditionCollectionTests`).

use super::support::start_app;
use crate::{Condition, ConditionCollection};
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::data::BindingBase;
use spark_ui_base::{
    instantiate, spark_class, spark_properties, BoxedValue, Ref, SparkObject, SparkObjectImpl,
    SparkProperty, StyledProperty,
};
use spark_ui_controls::TextBlock;
use spark_ui_markup::data::Binding;
use std::rc::Rc;

/// `BindingSource`: an object with a `Value` property.
#[repr(C)]
struct BindingSource {
    base: SparkObject,
}

spark_class!(BindingSource: SparkObject);
spark_ui_base::spark_impl_classes!(BindingSource: SparkObjectImpl);

spark_properties! {
    impl BindingSource {
        fn value_property() -> StyledProperty<Option<String>> {
            SparkProperty::register::<BindingSource, _>("Value", None)
        }
    }
}

impl BindingSource {
    fn new() -> Ref<Self> {
        instantiate(Self {
            base: SparkObject::construct(),
        })
    }

    fn set_source_value(&self, value: Option<String>) {
        self.set_value(Self::value_property(), value)
    }
}

/// The text an untyped value holds (the value of a binding to a text property).
fn text_of(value: Option<BoxedValue>) -> Option<String> {
    let value = value.and_then(ValueTypes::normalize)?;
    value
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| value.downcast_ref::<Option<String>>().cloned().flatten())
}

fn binding(path: &str, source: Option<&Ref<BindingSource>>) -> Rc<dyn BindingBase> {
    let binding = Binding::with_path(path);
    if let Some(source) = source {
        binding.set_source(Some(Rc::new(source.clone()) as BoxedValue));
    }
    binding
}

#[test]
fn binding_updates_binding_value() {
    let _app = start_app();
    let source = BindingSource::new();
    source.set_source_value(Some("Initial".to_string()));
    let condition = Condition::new();
    condition.set_binding(Some(binding("Value", Some(&source))));

    assert_eq!(
        Some("Initial".to_string()),
        text_of(condition.binding_value())
    );

    source.set_source_value(Some("Updated".to_string()));

    assert_eq!(
        Some("Updated".to_string()),
        text_of(condition.binding_value())
    );
}

#[test]
fn setting_property_after_binding_throws() {
    let _app = start_app();
    let source = BindingSource::new();
    let condition = Condition::new();
    condition.set_binding(Some(binding("Value", Some(&source))));

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        condition.set_property(Some(TextBlock::text_property().as_property()))
    }));

    assert!(result.is_err());
}

#[test]
fn setting_binding_after_property_throws() {
    let _app = start_app();
    let condition = Condition::new();
    condition.set_property(Some(TextBlock::text_property().as_property()));

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        condition.set_binding(Some(binding("Value", None)))
    }));

    assert!(result.is_err());
}

#[test]
fn can_add_conditions() {
    let _app = start_app();
    let collection = ConditionCollection::new();
    let condition = Condition::new();

    collection.add(condition.clone());

    assert_eq!(1, collection.count());
    assert_eq!(condition, collection.get(0));
}

#[test]
fn clear_removes_all_items() {
    let _app = start_app();
    let collection = ConditionCollection::new();
    collection.add(Condition::new());
    collection.add(Condition::new());

    collection.clear();

    assert!(collection.is_empty());
}
