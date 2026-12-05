use crate::platform::{DefaultMenuInteractionHandler, IMenuInteractionHandler};
use crate::primitives::{Popup, SelectingItemsControlImpl, TemplatedControlImpl};
use crate::{ControlImpl, ItemsControlImpl, MenuBase, MenuBaseImpl, MenuItem};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::spark_property;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
    StyledElement, StyledElementImpl, VisualImpl, VisualImplExt, VisualTreeAttachmentEventArgs,
};
use std::rc::Rc;

/// The control that hosts the items of a menu flyout.
#[repr(C)]
pub struct MenuFlyoutPresenter {
    base: MenuBase,
    /// The system backdrop of the presenter (winui-materials.md).
    element_backdrop: crate::media::ElementSystemBackdrop,
}

spark_class!(MenuFlyoutPresenter: MenuBase);
spark_class_info!(MenuFlyoutPresenter {
    new: MenuFlyoutPresenter::new
});

spark_impl_classes!(
    MenuFlyoutPresenter: StyledElementImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    TemplatedControlImpl,
    ItemsControlImpl,
    SelectingItemsControlImpl
);

impl SparkObjectImpl for MenuFlyoutPresenter {
    fn on_property_changed(this: &Self, change: &spark_ui_base::SparkPropertyChangedEventArgs<'_>) {
        <Self as spark_ui_base::SparkObjectImplExt>::parent_on_property_changed(this, change);
        if change.property() == Self::system_backdrop_property().as_property()
            && this.is_attached_to_visual_tree()
        {
            this.element_backdrop.connect(this, this.system_backdrop());
        }
    }
}

impl VisualImpl for MenuFlyoutPresenter {
    fn on_attached_to_visual_tree(this: &Self, e: &VisualTreeAttachmentEventArgs) {
        Self::parent_on_attached_to_visual_tree(this, e);
        this.element_backdrop.connect(this, this.system_backdrop());
    }

    fn on_detached_from_visual_tree(this: &Self, e: &VisualTreeAttachmentEventArgs) {
        Self::parent_on_detached_from_visual_tree(this, e);
        this.element_backdrop.disconnect();

        let children = StyledElement::logical_children(this).to_vec();
        for i in children {
            if let Some(menu_item) = i.cast::<MenuItem>() {
                menu_item.set_is_sub_menu_open(false);
            }
        }
    }
}

spark_ui_base::spark_properties! { impl MenuFlyoutPresenter {
    spark_property!(
        /// Defines the `SystemBackdrop` property.
        pub fn system_backdrop_property() -> spark_ui_base::StyledProperty<Option<Ref<crate::media::SystemBackdrop>>> {
            spark_ui_base::SparkProperty::register::<MenuFlyoutPresenter, _>("SystemBackdrop", None)
        }
    );
} }

impl MenuBaseImpl for MenuFlyoutPresenter {
    fn close(this: &Self) {
        // The default menu interaction handler calls this
        let host = this.find_logical_ancestor_of_type::<Popup>(false);
        if let Some(host) = host {
            this.set_selected_index(-1);
            host.set_is_open(false);
        }
    }

    fn open(_this: &Self) {
        panic!("Use MenuFlyout.ShowAt(Control) instead");
    }
}

impl MenuFlyoutPresenter {
    /// Creates the class data of a presenter that uses the default menu
    /// interaction handler of context menus; see
    /// [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self::construct_with(DefaultMenuInteractionHandler::new(true))
    }

    /// Creates the class data of a presenter that uses
    /// `menu_interaction_handler`.
    pub fn construct_with(menu_interaction_handler: Rc<dyn IMenuInteractionHandler>) -> Self {
        Self {
            base: MenuBase::construct_with(menu_interaction_handler),
            element_backdrop: Default::default(),
        }
    }

    /// `SystemBackdrop` (WinUI `MenuFlyoutPresenter.SystemBackdrop`): the
    /// system backdrop drawn as the background of the presenter.
    pub fn system_backdrop(&self) -> Option<Ref<crate::media::SystemBackdrop>> {
        self.get_value(Self::system_backdrop_property())
    }

    pub fn set_system_backdrop(&self, value: Option<Ref<crate::media::SystemBackdrop>>) {
        self.set_value(Self::system_backdrop_property(), value)
    }

    /// Creates a menu flyout presenter.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Creates a menu flyout presenter that uses `menu_interaction_handler`.
    pub fn with_interaction_handler(
        menu_interaction_handler: Rc<dyn IMenuInteractionHandler>,
    ) -> Ref<Self> {
        instantiate(Self::construct_with(menu_interaction_handler))
    }
}
