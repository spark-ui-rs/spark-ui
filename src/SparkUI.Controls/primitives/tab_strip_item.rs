use super::TemplatedControlImpl;
use crate::{ContentControlImpl, ControlImpl, ListBoxItem};
use spark_ui_base::input::{FocusChangedEventArgs, InputElementImpl, InputElementImplExt};
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl, StyledElementImpl,
    VisualImpl,
};

/// Represents a tab in a `TabStrip`.
#[repr(C)]
pub struct TabStripItem {
    base: ListBoxItem,
}

spark_class!(TabStripItem: ListBoxItem);
spark_ui_base::spark_class_info!(TabStripItem {
    new: TabStripItem::new
});
spark_impl_classes!(
    TabStripItem: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    ControlImpl,
    TemplatedControlImpl,
    ContentControlImpl
);

impl InputElementImpl for TabStripItem {
    fn on_got_focus(this: &Self, e: &FocusChangedEventArgs) {
        Self::parent_on_got_focus(this, e);
        this.update_selection_from_event(e);
    }
}

impl TabStripItem {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: ListBoxItem::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
