use crate::primitives::TemplatedControlImpl;
use crate::{ComboBox, ContentControlImpl, ControlImpl, ListBoxItem};
use spark_ui_base::input::{InputElement, InputElementImpl};
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::reactive::ObservableExt;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObject, SparkObjectExtensions,
    SparkObjectImpl, SparkObjectImplExt, StyledElementImpl, VisualImpl,
};

/// A selectable item in a [`ComboBox`].
#[repr(C)]
pub struct ComboBoxItem {
    base: ListBoxItem,
}

spark_class!(ComboBoxItem: ListBoxItem);
spark_ui_base::spark_class_info!(ComboBoxItem {
    new: ComboBoxItem::new
});
spark_impl_classes!(
    ComboBoxItem: StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    TemplatedControlImpl,
    ContentControlImpl
);

impl SparkObjectImpl for ComboBoxItem {
    fn constructed(this: &Self) {
        Self::parent_constructed(this);

        let weak = this.to_ref().downgrade();
        let object: &SparkObject = this;
        SparkObjectExtensions::get_observable(object, InputElement::is_focused_property())
            .subscribe_fn(move |focused| {
                if focused {
                    let Some(this) = weak.upgrade() else { return };
                    if let Some(parent) = this.parent().and_then(|parent| parent.cast::<ComboBox>())
                    {
                        parent.item_focused(&this);
                    }
                }
            });
    }
}

impl ComboBoxItem {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: ListBoxItem::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    fn static_constructor() {
        crate::automation::AutomationProperties::control_type_override_property()
            .override_default_value::<ComboBoxItem>(Some(
                crate::automation::peers::AutomationControlType::ComboBoxItem,
            ));
    }
}
