//! Port of `StorageProvider/MenuItem/MenuItemOpenFilePickerBehavior.cs`.

use crate::action_task::ActionTask;
use crate::{OpenFilePickerBehaviorBase, OpenFilePickerBehaviorBaseImpl};
use spark_ui_base::interactivity::{
    IRoutedEventArgs, Interactive, RoutedEventArgs, RoutedEventHandlerToken,
};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, BoxedValue, Ref, SparkObjectImpl, StyledElementImpl,
};
use spark_ui_controls::MenuItem;
use spark_ui_xaml_interactivity::{StyledElementBehaviorImpl, StyledElementBehaviorImplExt};
use std::cell::Cell;
use std::rc::Rc;

/// Open file picker behavior for [`MenuItem`]: the picker opens when the menu item is clicked.
#[repr(C)]
pub struct MenuItemOpenFilePickerBehavior {
    base: OpenFilePickerBehaviorBase,
    click_handler: Cell<Option<RoutedEventHandlerToken>>,
}

spark_class!(MenuItemOpenFilePickerBehavior: OpenFilePickerBehaviorBase);
spark_class_info!(MenuItemOpenFilePickerBehavior {
    new: MenuItemOpenFilePickerBehavior::new
});
spark_ui_base::spark_impl_classes!(MenuItemOpenFilePickerBehavior: SparkObjectImpl, StyledElementImpl, OpenFilePickerBehaviorBaseImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for MenuItemOpenFilePickerBehavior {
        fn on_attached_to_visual_tree(this: &Self) {
            Self::parent_on_attached_to_visual_tree(this);

            if let Some(menu_item) = this.associated_object().and_then(|associated_object| associated_object.cast::<MenuItem>()) {
                let behavior = this.to_ref().downgrade();
                let token = menu_item.click(move |sender: &Interactive, e: &RoutedEventArgs| {
                    if let Some(behavior) = behavior.upgrade() {
                        behavior.on_click(sender, e);
                    }
                });
                if let Some(previous) = this.click_handler.replace(Some(token)) {
                    menu_item.remove_handler(MenuItem::click_event(), previous);
                }
            }
        }

        fn on_detached_from_visual_tree(this: &Self) {
            Self::parent_on_detached_from_visual_tree(this);

            if let Some(menu_item) = this.associated_object().and_then(|associated_object| associated_object.cast::<MenuItem>()) {
                if let Some(token) = this.click_handler.take() {
                    menu_item.remove_handler(MenuItem::click_event(), token);
                }
            }
        }
    }
}

impl MenuItemOpenFilePickerBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: OpenFilePickerBehaviorBase::construct(),
            click_handler: Cell::new(None),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Opens the picker (an `async void` handler in the reference): the operation runs in a job of
    /// the dispatcher.
    fn on_click(&self, sender: &Interactive, e: &RoutedEventArgs) {
        let behavior: Ref<MenuItemOpenFilePickerBehavior> = self.to_ref();
        let sender: BoxedValue = Rc::new(sender.to_ref());
        let event_args: BoxedValue = Rc::new(e.share());
        drop(ActionTask::spawn(async move {
            behavior.execute(Some(&sender), Some(&event_args)).await;
        }));
    }
}
