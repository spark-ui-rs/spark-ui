//! Port of `Behaviors/InteractiveBehaviorBase.cs`.

use crate::{StyledElementBehaviorImpl, StyledElementBehaviorOfT};
use spark_ui_base::interactivity::{Interactive, RoutingStrategies};
use spark_ui_base::{
    spark_class, spark_properties, SparkObjectImpl, SparkProperty, StaticType, StyledElementImpl,
    StyledProperty,
};

/// Base class for behaviors that listen for routed events (a behavior attached to an
/// [`Interactive`]).
#[repr(C)]
pub struct InteractiveBehaviorBase {
    base: StyledElementBehaviorOfT,
}

spark_class!(InteractiveBehaviorBase: StyledElementBehaviorOfT);
spark_ui_base::spark_impl_classes!(InteractiveBehaviorBase: SparkObjectImpl, StyledElementImpl, StyledElementBehaviorImpl);

spark_properties! {
    impl InteractiveBehaviorBase {
        /// Identifies the `RoutingStrategies` property.
        pub fn routing_strategies_property() -> StyledProperty<RoutingStrategies> {
            SparkProperty::register::<InteractiveBehaviorBase, _>("RoutingStrategies", RoutingStrategies::BUBBLE)
        }
    }
}

impl InteractiveBehaviorBase {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementBehaviorOfT::construct(<Interactive as StaticType>::TYPE),
        }
    }

    /// Gets or sets the routing strategies used when subscribing to events.
    pub fn routing_strategies(&self) -> RoutingStrategies {
        self.get_value(Self::routing_strategies_property())
    }

    pub fn set_routing_strategies(&self, value: RoutingStrategies) {
        self.set_value(Self::routing_strategies_property(), value)
    }
}
