//! Port of `Automation/Actions/SetAutomationIdAction.cs`.

use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, ElementRef, Nullable,
    Ref, SparkObjectImpl, SparkProperty, StyledElementImpl, StyledProperty,
};
use spark_ui_controls::automation::AutomationProperties;
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::helpers::member_lookup::object_of;
use spark_ui_xaml_interactivity::{StyledElementAction, StyledElementActionImpl};
use std::rc::Rc;

/// Sets the `AutomationProperties.AutomationId` property on the target control when executed.
#[repr(C)]
pub struct SetAutomationIdAction {
    base: StyledElementAction,
}

spark_class!(SetAutomationIdAction: StyledElementAction);
spark_class_info!(SetAutomationIdAction {
    new: SetAutomationIdAction::new,
    markup: {
        property_attributes: [
            TargetControl: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(SetAutomationIdAction: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl SetAutomationIdAction {
        /// Identifies the `TargetControl` property.
        ///
        /// Deviation (DEVIATIONS.md, Behaviors): the action does not own the control, so the
        /// value is an element reference.
        pub fn target_control_property() -> StyledProperty<Option<ElementRef<Control>>> {
            ValueTypes::register_element_ref::<Control>();
            SparkProperty::register::<SetAutomationIdAction, _>("TargetControl", None)
        }

        /// Identifies the `AutomationId` property.
        pub fn automation_id_property() -> StyledProperty<Option<String>> {
            SparkProperty::register::<SetAutomationIdAction, _>("AutomationId", None)
        }
    }
}

impl StyledElementActionImpl for SetAutomationIdAction {
    fn execute(
        this: &Self,
        sender: Option<&BoxedValue>,
        _parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        if !this.is_enabled() {
            return Some(Rc::new(false));
        }

        let control = this.target_control().or_else(|| {
            sender
                .and_then(object_of)
                .and_then(|sender| sender.cast::<Control>())
        });
        let Some(control) = control else {
            return Some(Rc::new(false));
        };

        AutomationProperties::set_automation_id(&control, this.automation_id().as_deref());
        Some(Rc::new(true))
    }
}

impl SetAutomationIdAction {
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

    /// Gets or sets the target control. Markup resolves a name given for it to the named element.
    /// This is a property of the object model.
    pub fn target_control(&self) -> Option<Ref<Control>> {
        ElementRef::resolve(&self.get_value(Self::target_control_property()))
    }

    pub fn set_target_control(&self, value: impl Into<Nullable<Control>>) {
        self.set_value(
            Self::target_control_property(),
            ElementRef::from_nullable(value.into().0),
        )
    }

    /// Gets or sets the automation id value. This is a property of the object model.
    pub fn automation_id(&self) -> Option<String> {
        self.get_value(Self::automation_id_property())
    }

    pub fn set_automation_id(&self, value: Option<String>) {
        self.set_value(Self::automation_id_property(), value)
    }
}
