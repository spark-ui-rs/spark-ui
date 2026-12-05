//! The test types declared by the upstream test file `Xaml/ThemeDictionariesTests.cs`:
//! the test class itself, as the owner of the static theme variant its
//! documents name with `x:Static`.

use spark_ui_base::metadata::MarkupTyped;
use spark_ui_base::styling::ThemeVariant;
use spark_ui_base::{spark_markup_type, spark_static_type, StaticType};

use crate::support::TypeModule;

/// The owner of the custom theme variant of the tests.
pub struct ThemeDictionariesTests;

spark_static_type!(ThemeDictionariesTests);

impl ThemeDictionariesTests {
    /// The theme variant `Custom`, which inherits the light one.
    pub fn custom() -> ThemeVariant {
        spark_ui_base::spark_thread_local! {
            static CUSTOM: ThemeVariant = ThemeVariant::new("Custom", Some(ThemeVariant::light()));
        }
        CUSTOM.with(ThemeVariant::clone)
    }
}

spark_markup_type!(static ThemeDictionariesTests {
    type_info: ThemeDictionariesTests,
    namespace: "SparkUI.Markup.Xaml.UnitTests.Xaml",
    fields: [
        Custom: ThemeVariant => ThemeDictionariesTests::custom,
    ],
});

pub(crate) const MODULE: TypeModule = TypeModule {
    types: &[<ThemeDictionariesTests as StaticType>::TYPE],
    markup_types: &[<ThemeDictionariesTests as MarkupTyped>::MARKUP],
    value_types: || {},
};
