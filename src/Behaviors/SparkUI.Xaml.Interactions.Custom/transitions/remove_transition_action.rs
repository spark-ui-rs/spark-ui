//! Port of `Transitions/RemoveTransitionAction.cs`.

use spark_ui_base::animation::TransitionBase;
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, ElementRef, Nullable,
    Ref, SparkObjectImpl, SparkProperty, StyledElement, StyledElementImpl, StyledProperty,
};
use spark_ui_xaml_behaviors_animations::TransitionOperations;
use spark_ui_xaml_interactivity::{StyledElementAction, StyledElementActionImpl};
use std::rc::Rc;

/// Removes a [`TransitionBase`] from the transitions collection on the target element.
#[repr(C)]
pub struct RemoveTransitionAction {
    base: StyledElementAction,
}

spark_class!(RemoveTransitionAction: StyledElementAction);
spark_class_info!(RemoveTransitionAction {
    new: RemoveTransitionAction::new,
    markup: {
        property_attributes: [
            StyledElement: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(RemoveTransitionAction: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl RemoveTransitionAction {
        /// Identifies the `Transition` property.
        pub fn transition_property() -> StyledProperty<Option<Ref<TransitionBase>>> {
            SparkProperty::register::<RemoveTransitionAction, _>("Transition", None)
        }

        /// Identifies the `StyledElement` property.
        ///
        /// Deviation (DEVIATIONS.md, Behaviors): the action does not own the element, so the value
        /// is an element reference.
        pub fn styled_element_property() -> StyledProperty<Option<ElementRef<StyledElement>>> {
            ValueTypes::register_element_ref::<StyledElement>();
            SparkProperty::register::<RemoveTransitionAction, _>("StyledElement", None)
        }
    }
}

impl StyledElementActionImpl for RemoveTransitionAction {
    fn execute(
        this: &Self,
        sender: Option<&BoxedValue>,
        _parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        if !this.is_enabled() {
            return Some(Rc::new(false));
        }

        let target = this
            .styled_element()
            .or_else(|| crate::part_c::sender_as::<StyledElement>(sender));
        let transition = this.transition();
        Some(Rc::new(TransitionOperations::remove(
            target.as_deref(),
            transition.as_ref(),
        )))
    }
}

impl RemoveTransitionAction {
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

    /// Gets or sets the transition to remove. This is a property of the object model.
    pub fn transition(&self) -> Option<Ref<TransitionBase>> {
        self.get_value(Self::transition_property())
    }

    pub fn set_transition(&self, value: Option<Ref<TransitionBase>>) {
        self.set_value(Self::transition_property(), value)
    }

    /// Gets or sets the target styled element. This is a property of the object model; markup
    /// resolves a name given for it to the named element.
    pub fn styled_element(&self) -> Option<Ref<StyledElement>> {
        ElementRef::resolve(&self.get_value(Self::styled_element_property()))
    }

    pub fn set_styled_element(&self, value: impl Into<Nullable<StyledElement>>) {
        self.set_value(
            Self::styled_element_property(),
            ElementRef::from_nullable(value.into().0),
        )
    }
}
