use super::{Inline, InlineImpl, TextElementImpl};
use spark_ui_base::data::BindingMode;
use spark_ui_base::media::text_formatting::{TextCharacters, TextRun};
use spark_ui_base::{
    instantiate, spark_class, spark_property, Ref, SparkObjectImpl, SparkObjectImplExt,
    SparkProperty, SparkPropertyChangedEventArgs, StyledElementImpl, StyledProperty,
    StyledPropertyOptions,
};
use std::rc::Rc;

/// A terminal element in text flow hierarchy - contains a uniformatted run
/// of unicode characters.
#[repr(C)]
pub struct Run {
    base: Inline,
}

spark_class!(Run: Inline);
spark_ui_base::spark_class_info!(Run { new: Run::new });

spark_ui_base::spark_impl_classes!(Run: StyledElementImpl);
spark_ui_base::spark_impl_classes!(Run: TextElementImpl);

impl SparkObjectImpl for Run {
    fn on_property_changed(this: &Self, change: &SparkPropertyChangedEventArgs<'_>) {
        Self::parent_on_property_changed(this, change);

        if change.property().name() == "Text" {
            if let Some(host) = this.inline_host() {
                host.invalidate();
            }
        }
    }
}

impl InlineImpl for Run {
    fn build_text_run(this: &Self, text_runs: &mut Vec<Rc<dyn TextRun>>) {
        let text = this.text().unwrap_or_default();

        if text.is_empty() {
            return;
        }

        let text_run_properties = this.create_text_run_properties();

        let text_characters = TextCharacters::from_str(&text, text_run_properties);

        text_runs.push(Rc::new(text_characters));
    }

    fn append_text(this: &Self, string_builder: &mut String) {
        let text = this.text().unwrap_or_default();

        string_builder.push_str(&text);
    }
}

spark_ui_base::spark_properties! { impl Run {
    spark_property!(
        /// Dependency property backing `Text`.
        pub fn text_property() -> StyledProperty<Option<String>> {
            SparkProperty::register_with::<Run, _>(
                "Text",
                StyledPropertyOptions::new(None).default_binding_mode(BindingMode::TwoWay),
            )
        }
    );
} }

impl Run {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: Inline::construct(),
        }
    }

    /// Initializes an instance of the `Run` class.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Initializes an instance of the `Run` class specifying its text
    /// content.
    pub fn with_text(text: Option<&str>) -> Ref<Self> {
        let run = Self::new();
        run.set_text(text);
        run
    }

    /// The content spanned by this text pointer.
    pub fn text(&self) -> Option<String> {
        self.get_value(Self::text_property())
    }

    pub fn set_text(&self, value: Option<&str>) {
        self.set_value(Self::text_property(), value.map(str::to_owned))
    }
}
