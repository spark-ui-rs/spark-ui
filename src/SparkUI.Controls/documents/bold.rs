use super::TextElement;
use super::{InlineImpl, Span, TextElementImpl};
use spark_ui_base::media::FontWeight;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl, SparkObjectImplExt,
    StyledElementImpl,
};

/// `Bold` element - markup helper for indicating bolded content. Equivalent
/// to a `Span` with the `FontWeight` property set to bold. Can contain other
/// inline elements.
#[repr(C)]
pub struct Bold {
    base: Span,
}

spark_class!(Bold: Span);
spark_ui_base::spark_class_info!(Bold { new: Bold::new });
spark_impl_classes!(Bold: StyledElementImpl, TextElementImpl, InlineImpl);

impl SparkObjectImpl for Bold {
    fn constructed(this: &Self) {
        Self::parent_constructed(this);

        this.set_current_value(TextElement::font_weight_property(), FontWeight::Bold);
    }
}

impl Bold {
    fn static_constructor() {
        TextElement::font_weight_property().override_default_value::<Bold>(FontWeight::Bold);
    }

    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: Span::construct(),
        }
    }

    /// Initializes a new instance of the `Bold` class.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
