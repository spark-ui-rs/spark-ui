//! Port of the sample object of the test project root: an object of the
//! object model with two registered properties whose names differ from the
//! names of their accessors.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, spark_properties, Ref,
    SparkObject, SparkObjectImpl, SparkProperty, StyledProperty,
};

#[repr(C)]
pub struct SampleSparkObject {
    base: SparkObject,
}

spark_class!(SampleSparkObject: SparkObject);
spark_impl_classes!(SampleSparkObject: SparkObjectImpl);
spark_class_info!(SampleSparkObject {
    new: SampleSparkObject::new,
    markup: {
        namespace: "SparkUI.Markup.Xaml.UnitTests",
        properties: [
            Int: i32 { get: SampleSparkObject::int, set: SampleSparkObject::set_int },
            String: String {
                get: SampleSparkObject::string,
                set: |this: &Ref<SampleSparkObject>, value: String| this.set_string(&value)
            },
        ],
    },
});

spark_properties! {
    impl SampleSparkObject {
        pub fn string_property() -> StyledProperty<String> {
            SparkProperty::register::<SparkObject, _>("StrProp", String::new())
        }

        pub fn int_property() -> StyledProperty<i32> {
            SparkProperty::register::<SparkObject, _>("IntProp", 0)
        }
    }
}

impl SampleSparkObject {
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    pub fn int(&self) -> i32 {
        self.get_value(Self::int_property())
    }

    pub fn set_int(&self, value: i32) {
        self.set_value(Self::int_property(), value)
    }

    pub fn string(&self) -> String {
        self.get_value(Self::string_property())
    }

    pub fn set_string(&self, value: &str) {
        self.set_value(Self::string_property(), value.to_string())
    }
}
