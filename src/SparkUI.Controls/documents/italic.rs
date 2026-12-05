use super::TextElement;
use super::{InlineImpl, Span, TextElementImpl};
use spark_ui_base::media::FontStyle;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl, SparkObjectImplExt,
    StyledElementImpl,
};

/// `Italic` element - markup helper for indicating italicized content.
/// Equivalent to a `Span` with the `FontStyle` property set to italic. Can
/// contain other inline elements.
#[repr(C)]
pub struct Italic {
    base: Span,
}

spark_class!(Italic: Span);
spark_ui_base::spark_class_info!(Italic { new: Italic::new });
spark_impl_classes!(Italic: StyledElementImpl, TextElementImpl, InlineImpl);

impl SparkObjectImpl for Italic {
    fn constructed(this: &Self) {
        Self::parent_constructed(this);

        this.set_current_value(TextElement::font_style_property(), FontStyle::Italic);
    }
}

impl Italic {
    fn static_constructor() {
        TextElement::font_style_property().override_default_value::<Italic>(FontStyle::Italic);
    }

    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: Span::construct(),
        }
    }

    /// Initializes a new instance of the `Italic` class.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
