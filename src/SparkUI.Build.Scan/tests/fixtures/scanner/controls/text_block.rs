use spark_ui_base::{spark_class, spark_properties, Control, SparkProperty, StyledProperty};

pub struct TextBlock {
    base: Control,
}

spark_class!(TextBlock: Control);

spark_properties! {
    impl TextBlock {
        pub fn text_property() -> StyledProperty<Option<String>> {
            SparkProperty::register::<TextBlock, _>("Text", None)
        }
    }
}

pub mod documents {
    use spark_ui_base::{spark_class, Control};

    pub struct Run {
        base: Control,
    }

    spark_class!(Run: Control);

    #[cfg(feature = "inlines")]
    mod gated {
        use super::Run;
        use spark_ui_base::spark_class;

        pub struct Span {
            base: Run,
        }

        spark_class!(Span: Run);
    }
}
