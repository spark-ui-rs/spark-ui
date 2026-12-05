//! Port of `Dialog/DialogOpenedTrigger.cs`.

use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::reactive::Subscription;
use spark_ui_base::utilities::EventArgs;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, ElementRef, Nullable,
    Ref, SparkObjectImpl, SparkProperty, StaticType, StyledElementImpl, StyledProperty,
};
use spark_ui_controls::{Control, Window};
use spark_ui_xaml_interactivity::{
    Interaction, StyledElementBehaviorImpl, StyledElementTriggerOfT,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Executes actions when the dialog window is opened.
///
/// The trigger listens to the window [`source_object`](Self::source_object) while the
/// associated control is in the visual tree; the actions run with the args of the event
/// ([`EventArgs`]) as the parameter.
#[repr(C)]
pub struct DialogOpenedTrigger {
    base: StyledElementTriggerOfT,
    // The subscription to the event of the window (the reference removes its delegate).
    // Deviation (DEVIATIONS.md, Behaviors): the subscription ends on the window it was made on; the
    // reference removes its delegate from the current source object.
    subscription: RefCell<Option<Subscription>>,
}

spark_class!(DialogOpenedTrigger: StyledElementTriggerOfT);
spark_class_info!(DialogOpenedTrigger {
    new: DialogOpenedTrigger::new,
    markup: {
        property_attributes: [
            SourceObject: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(DialogOpenedTrigger: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl DialogOpenedTrigger {
        /// Identifies the `SourceObject` property.
        ///
        /// Deviation (DEVIATIONS.md, Behaviors): the trigger does not own the window, so the value
        /// is an element reference.
        pub fn source_object_property() -> StyledProperty<Option<ElementRef<Window>>> {
            ValueTypes::register_element_ref::<Window>();
            SparkProperty::register::<DialogOpenedTrigger, _>("SourceObject", None)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for DialogOpenedTrigger {
        fn on_attached_to_visual_tree(this: &Self) {
            if let Some(window) = this.source_object() {
                let trigger = this.to_ref().downgrade();
                let subscription = window.opened(move || {
                    if let Some(trigger) = trigger.upgrade() {
                        trigger.on_opened();
                    }
                });
                let previous = this.subscription.borrow_mut().replace(subscription);
                if let Some(previous) = previous {
                    previous.dispose();
                }
            }
        }

        fn on_detached_from_visual_tree(this: &Self) {
            let subscription = this.subscription.borrow_mut().take();
            if let Some(subscription) = subscription {
                subscription.dispose();
            }
        }
    }
}

impl DialogOpenedTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementTriggerOfT::construct(<Control as StaticType>::TYPE),
            subscription: RefCell::new(None),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the source object from which this behavior listens for events. This is a
    /// property of the object model. Markup resolves a name given for it to the named element.
    pub fn source_object(&self) -> Option<Ref<Window>> {
        ElementRef::resolve(&self.get_value(Self::source_object_property()))
    }

    pub fn set_source_object(&self, value: impl Into<Nullable<Window>>) {
        self.set_value(
            Self::source_object_property(),
            ElementRef::from_nullable(value.into().0),
        )
    }

    fn on_opened(&self) {
        let e: BoxedValue = Rc::new(EventArgs::EMPTY);
        self.execute(Some(&e));
    }

    fn execute(&self, parameter: Option<&BoxedValue>) {
        if !self.is_enabled() {
            return;
        }

        if let Some(associated_object) = self.associated_object() {
            let sender: BoxedValue = Rc::new(associated_object);
            Interaction::execute_actions(Some(&sender), self.actions().as_ref(), parameter);
        }
    }
}
