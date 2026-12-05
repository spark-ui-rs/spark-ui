//! Activating and deactivating a style by adding and removing the class its
//! selector names, on a control whose properties all have local values: the
//! value of the style never becomes the value of the property.

use crate::harness::Registry;
use crate::test_types::{Struct1, Struct2, Struct3, Struct4, Struct5, Struct6, Struct7, Struct8};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::styling::testing::try_attach;
use spark_ui_base::styling::{Selectors, Setter, Style};
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, spark_properties, Ref, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty, VisualImpl,
};
use spark_ui_controls::{Control, ControlImpl};

pub struct StyleNonActive {
    target: Ref<StyleNonActiveTestClass>,
    /// The style attached to the target: what is attached refers to its
    /// style weakly.
    _style: Ref<Style>,
}

impl StyleNonActive {
    pub fn new() -> Self {
        StyleNonActiveTestClass::TYPE.ensure_class_init();

        let target = StyleNonActiveTestClass::new();

        let style = Style::with_setters(
            Selectors::of_type::<StyleNonActiveTestClass>().class("foo"),
            [Setter::new(
                StyleNonActiveTestClass::string_property(),
                Some("foo".to_string()),
            )],
        );

        try_attach(&style, &target, None);
        target.set_value(
            StyleNonActiveTestClass::string_property(),
            Some("foo".to_string()),
        );
        target.set_value(StyleNonActiveTestClass::struct1_property(), Struct1::new(1));
        target.set_value(StyleNonActiveTestClass::struct2_property(), Struct2::new(1));
        target.set_value(StyleNonActiveTestClass::struct3_property(), Struct3::new(1));
        target.set_value(StyleNonActiveTestClass::struct4_property(), Struct4::new(1));
        target.set_value(StyleNonActiveTestClass::struct5_property(), Struct5::new(1));
        target.set_value(StyleNonActiveTestClass::struct6_property(), Struct6::new(1));
        target.set_value(StyleNonActiveTestClass::struct7_property(), Struct7::new(1));
        target.set_value(StyleNonActiveTestClass::struct8_property(), Struct8::new(1));

        Self {
            target,
            _style: style,
        }
    }

    pub fn toggle_non_active_style_activation(&self) {
        for _ in 0..100 {
            self.target.classes().add("foo");
            self.target.classes().remove("foo");
        }
    }
}

/// The control of the benchmark (`TestClass` upstream): a control with a
/// text property and eight properties of value types of growing size.
#[repr(C)]
struct StyleNonActiveTestClass {
    base: Control,
}

spark_class!(StyleNonActiveTestClass: Control);
spark_impl_classes!(
    StyleNonActiveTestClass: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl
);

spark_properties! {
    impl StyleNonActiveTestClass {
        pub fn string_property() -> StyledProperty<Option<String>> {
            SparkProperty::register::<StyleNonActiveTestClass, _>("String", None)
        }

        pub fn struct1_property() -> StyledProperty<Struct1> {
            SparkProperty::register::<StyleNonActiveTestClass, _>("Struct1", Struct1::default())
        }

        pub fn struct2_property() -> StyledProperty<Struct2> {
            SparkProperty::register::<StyleNonActiveTestClass, _>("Struct2", Struct2::default())
        }

        pub fn struct3_property() -> StyledProperty<Struct3> {
            SparkProperty::register::<StyleNonActiveTestClass, _>("Struct3", Struct3::default())
        }

        pub fn struct4_property() -> StyledProperty<Struct4> {
            SparkProperty::register::<StyleNonActiveTestClass, _>("Struct4", Struct4::default())
        }

        pub fn struct5_property() -> StyledProperty<Struct5> {
            SparkProperty::register::<StyleNonActiveTestClass, _>("Struct5", Struct5::default())
        }

        pub fn struct6_property() -> StyledProperty<Struct6> {
            SparkProperty::register::<StyleNonActiveTestClass, _>("Struct6", Struct6::default())
        }

        pub fn struct7_property() -> StyledProperty<Struct7> {
            SparkProperty::register::<StyleNonActiveTestClass, _>("Struct7", Struct7::default())
        }

        pub fn struct8_property() -> StyledProperty<Struct8> {
            SparkProperty::register::<StyleNonActiveTestClass, _>("Struct8", Struct8::default())
        }
    }
}

impl StyleNonActiveTestClass {
    fn construct() -> Self {
        Self {
            base: Control::construct(),
        }
    }

    fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}

pub fn register(registry: &mut Registry) {
    let mut class = registry.class("styling", "StyleNonActive");
    class.benchmark(
        "toggle_non_active_style_activation",
        "",
        StyleNonActive::new,
        |b| b.toggle_non_active_style_activation(),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn style_non_active() {
        crate::harness::smoke_class(super::register, "StyleNonActive");
    }
}
