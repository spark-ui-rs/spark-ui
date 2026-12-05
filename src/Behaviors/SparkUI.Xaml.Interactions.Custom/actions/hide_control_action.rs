//! Port of `Actions/HideControlAction.cs`.

use super::control_of;
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, ElementRef, Nullable,
    Ref, SparkObjectImpl, SparkProperty, StyledElementImpl, StyledProperty, Visual,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{StyledElementAction, StyledElementActionImpl};
use std::rc::Rc;

/// Hides the target control (or the sender) by setting its `IsVisible` property to false.
#[repr(C)]
pub struct HideControlAction {
    base: StyledElementAction,
}

spark_class!(HideControlAction: StyledElementAction);
spark_class_info!(HideControlAction {
    new: HideControlAction::new,
    markup: {
        property_attributes: [
            TargetControl: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(HideControlAction: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl HideControlAction {
        /// Identifies the `TargetControl` property.
        ///
        /// Deviation (DEVIATIONS.md, Behaviors): the action does not own its target, so the value
        /// is an element reference.
        pub fn target_control_property() -> StyledProperty<Option<ElementRef<Control>>> {
            ValueTypes::register_element_ref::<Control>();
            SparkProperty::register::<HideControlAction, _>("TargetControl", None)
        }
    }
}

impl StyledElementActionImpl for HideControlAction {
    fn execute(
        this: &Self,
        sender: Option<&BoxedValue>,
        _parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        if !this.is_enabled() {
            return Some(Rc::new(false));
        }

        let control = this.target_control().or_else(|| control_of(sender));
        let Some(control) = control else {
            return Some(Rc::new(false));
        };

        if control.is_visible() {
            control.set_current_value(Visual::is_visible_property(), false);
        }

        Some(Rc::new(true))
    }
}

impl HideControlAction {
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

    /// Gets or sets the target control. If not set, the sender is used. Markup resolves a name
    /// given for it to the named element.
    pub fn target_control(&self) -> Option<Ref<Control>> {
        ElementRef::resolve(&self.get_value(Self::target_control_property()))
    }

    pub fn set_target_control(&self, value: impl Into<Nullable<Control>>) {
        self.set_value(
            Self::target_control_property(),
            ElementRef::from_nullable(value.into().0),
        )
    }
}
