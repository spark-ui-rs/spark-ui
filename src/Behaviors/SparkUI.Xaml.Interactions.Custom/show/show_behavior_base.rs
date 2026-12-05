//! Port of `Show/ShowBehaviorBase.cs`.

use crate::{AttachedToVisualTreeBehavior, AttachedToVisualTreeBehaviorImpl};
use spark_ui_base::data::core::ValueTypes;
use spark_ui_base::interactivity::RoutingStrategies;
use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    spark_class, spark_class_info, spark_properties, ElementRef, Nullable, Ref, SparkObjectImpl,
    SparkProperty, StaticType, StyledElementImpl, StyledProperty, Visual,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{DisposingBehaviorImpl, StyledElementBehaviorImpl};

/// Base class for behaviors that show a control in response to an event.
///
/// The class is abstract: a deriving class implements
/// [`AttachedToVisualTreeBehaviorImpl::on_attached_to_visual_tree_override`] to listen for its
/// event, and calls [`show`](Self::show) when it fires.
#[repr(C)]
pub struct ShowBehaviorBase {
    base: AttachedToVisualTreeBehavior,
}

spark_class!(ShowBehaviorBase: AttachedToVisualTreeBehavior);
spark_class_info!(ShowBehaviorBase {
    markup: {
        property_attributes: [
            TargetControl: [ResolveByName],
        ],
    },
});
spark_ui_base::spark_impl_classes!(
    ShowBehaviorBase: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
    AttachedToVisualTreeBehaviorImpl,
);

spark_properties! {
    impl ShowBehaviorBase {
        /// Identifies the `TargetControl` property.
        ///
        /// Deviation (DEVIATIONS.md, Behaviors): the behavior does not own the control, so the
        /// value is an element reference.
        pub fn target_control_property() -> StyledProperty<Option<ElementRef<Control>>> {
            ValueTypes::register_element_ref::<Control>();
            SparkProperty::register::<ShowBehaviorBase, _>("TargetControl", None)
        }

        /// Identifies the `EventRoutingStrategy` property: the routing strategy used for the
        /// triggering event.
        pub fn event_routing_strategy_property() -> StyledProperty<RoutingStrategies> {
            SparkProperty::register::<ShowBehaviorBase, _>("EventRoutingStrategy", RoutingStrategies::BUBBLE)
        }
    }
}

impl ShowBehaviorBase {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: AttachedToVisualTreeBehavior::construct(<Control as StaticType>::TYPE),
        }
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

    /// Gets or sets the routing strategy used for the triggering event.
    pub fn event_routing_strategy(&self) -> RoutingStrategies {
        self.get_value(Self::event_routing_strategy_property())
    }

    pub fn set_event_routing_strategy(&self, value: RoutingStrategies) {
        self.set_value(Self::event_routing_strategy_property(), value)
    }

    /// Shows the [`target_control`](Self::target_control) when the behavior is triggered.
    ///
    /// Returns true if the control was shown; otherwise, false.
    pub fn show(&self) -> bool {
        if !self.is_enabled() {
            return false;
        }

        let Some(target_control) = self
            .target_control()
            .filter(|target_control| !target_control.is_visible())
        else {
            return false;
        };

        target_control.set_current_value(Visual::is_visible_property(), true);

        Dispatcher::ui_thread().post_local(
            move || {
                target_control.focus();
            },
            DispatcherPriority::DEFAULT,
        );

        true
    }
}
