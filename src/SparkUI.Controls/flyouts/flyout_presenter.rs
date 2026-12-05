use crate::primitives::{Popup, TemplatedControlImpl};
use crate::{ContentControl, ContentControlImpl, ControlImpl};
use spark_ui_base::input::{InputElementImpl, InputElementImplExt, Key, KeyEventArgs};
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl, StyledElementImpl,
    VisualImpl,
};

/// The control that hosts the content of a flyout.
#[repr(C)]
pub struct FlyoutPresenter {
    base: ContentControl,
}

spark_class!(FlyoutPresenter: ContentControl);
spark_ui_base::spark_class_info!(FlyoutPresenter {
    new: FlyoutPresenter::new
});
spark_impl_classes!(
    FlyoutPresenter: SparkObjectImpl,
    StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    ControlImpl,
    TemplatedControlImpl,
    ContentControlImpl
);

impl InputElementImpl for FlyoutPresenter {
    fn on_key_down(this: &Self, e: &KeyEventArgs) {
        if e.key == Key::Escape {
            let mut host = None;
            let mut parent = this.parent();
            while let Some(current) = parent {
                if let Some(popup) = current.cast::<Popup>() {
                    host = Some(popup);
                    break;
                }
                parent = current.parent();
            }

            if let Some(host) = host {
                host.set_is_open(false);
                e.set_handled(true);
            }
        }

        Self::parent_on_key_down(this, e);
    }
}

impl FlyoutPresenter {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: ContentControl::construct(),
        }
    }

    /// Creates a flyout presenter.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
