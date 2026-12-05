//! Port of `TabControl/TabControlPreviousAction.cs`.

use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, ElementRef, Nullable,
    Ref, SparkObjectImpl, SparkProperty, StyledElementImpl, StyledProperty,
};
use spark_ui_controls::TabControl;
use spark_ui_xaml_interactivity::helpers::member_lookup::object_of;
use spark_ui_xaml_interactivity::{StyledElementAction, StyledElementActionImpl};
use std::rc::Rc;

/// Moves the target [`TabControl`] to the previous tab.
#[repr(C)]
pub struct TabControlPreviousAction {
    base: StyledElementAction,
}

spark_class!(TabControlPreviousAction: StyledElementAction);
spark_class_info!(TabControlPreviousAction {
    new: TabControlPreviousAction::new,
    markup: {
        property_attributes: [
            TabControl: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(TabControlPreviousAction: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl TabControlPreviousAction {
        /// Identifies the `TabControl` property.
        ///
        /// Deviation (DEVIATIONS.md, Behaviors): the action does not own the tab control, so the
        /// value is an element reference.
        pub fn tab_control_property() -> StyledProperty<Option<ElementRef<TabControl>>> {
            ValueTypes::register_element_ref::<TabControl>();
            SparkProperty::register::<TabControlPreviousAction, _>("TabControl", None)
        }
    }
}

impl StyledElementActionImpl for TabControlPreviousAction {
    fn execute(
        this: &Self,
        sender: Option<&BoxedValue>,
        _parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        if !this.is_enabled() {
            return Some(Rc::new(false));
        }

        let tab_control = this.tab_control().or_else(|| {
            sender
                .and_then(object_of)
                .and_then(|sender| sender.cast::<TabControl>())
        });
        let Some(tab_control) = tab_control else {
            return Some(Rc::new(false));
        };

        if tab_control.selected_index() > 0 {
            tab_control.set_selected_index(tab_control.selected_index() - 1);
        }

        None
    }
}

impl TabControlPreviousAction {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementAction::construct(),
        }
    }

    /// Creates an action.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the tab control instance this action will operate on. This is a property of
    /// the object model. Markup resolves a name given for it to the named element.
    pub fn tab_control(&self) -> Option<Ref<TabControl>> {
        ElementRef::resolve(&self.get_value(Self::tab_control_property()))
    }

    pub fn set_tab_control(&self, value: impl Into<Nullable<TabControl>>) {
        self.set_value(
            Self::tab_control_property(),
            ElementRef::from_nullable(value.into().0),
        )
    }
}
