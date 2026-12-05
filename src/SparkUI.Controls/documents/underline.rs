use super::Inline;
use super::{InlineImpl, Span, TextElementImpl};
use spark_ui_base::media::TextDecorations;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl, SparkObjectImplExt,
    StyledElementImpl,
};

/// `Underline` element - markup helper for indicating underlined content.
/// Equivalent to a `Span` with the `TextDecorations` property set to
/// underline. Can contain other inline elements.
#[repr(C)]
pub struct Underline {
    base: Span,
}

spark_class!(Underline: Span);
spark_ui_base::spark_class_info!(Underline {
    new: Underline::new
});
spark_impl_classes!(Underline: StyledElementImpl, TextElementImpl, InlineImpl);

impl SparkObjectImpl for Underline {
    fn constructed(this: &Self) {
        Self::parent_constructed(this);

        this.set_current_value(
            Inline::text_decorations_property(),
            Some(TextDecorations::underline()),
        );
    }
}

impl Underline {
    fn static_constructor() {
        Inline::text_decorations_property()
            .override_default_value::<Underline>(Some(TextDecorations::underline()));
    }

    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: Span::construct(),
        }
    }

    /// Initializes a new instance of the `Underline` class.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
