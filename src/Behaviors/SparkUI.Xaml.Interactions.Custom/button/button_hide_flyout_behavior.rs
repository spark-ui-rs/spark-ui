//! Port of `Button/ButtonHideFlyoutBehavior.cs`.

use spark_ui_base::reactive::{IDisposable, ObservableExt};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, Ref, SparkObject,
    SparkObjectExtensions, SparkObjectImpl, SparkProperty, StaticType, StyledElementImpl,
    StyledProperty,
};
use spark_ui_controls::Button;
use spark_ui_xaml_interactivity::{
    DisposingBehavior, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Behavior that hides a button's flyout when [`is_flyout_open`](Self::is_flyout_open) becomes
/// false.
#[repr(C)]
pub struct ButtonHideFlyoutBehavior {
    base: DisposingBehavior,
}

spark_class!(ButtonHideFlyoutBehavior: DisposingBehavior);
spark_class_info!(ButtonHideFlyoutBehavior {
    new: ButtonHideFlyoutBehavior::new
});
spark_ui_base::spark_impl_classes!(
    ButtonHideFlyoutBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
);

spark_properties! {
    impl ButtonHideFlyoutBehavior {
        /// Gets or sets a value indicating whether the flyout is open.
        pub fn is_flyout_open_property() -> StyledProperty<bool> {
            SparkProperty::register::<ButtonHideFlyoutBehavior, _>("IsFlyoutOpen", false)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl DisposingBehaviorImpl for ButtonHideFlyoutBehavior {
        /// Subscribes to [`is_flyout_open`](Self::is_flyout_open) changes.
        ///
        /// Returns a disposable that removes the subscription.
        fn on_attached_override(this: &Self) -> Rc<dyn IDisposable> {
            // The behavior is held weakly: the subscription lives in the behavior.
            let behavior = this.to_ref().downgrade();
            let object: &SparkObject = this;
            SparkObjectExtensions::get_observable(object, Self::is_flyout_open_property()).subscribe_fn(
                move |is_open: bool| {
                    if is_open {
                        return;
                    }

                    let flyout = behavior
                        .upgrade()
                        .and_then(|behavior| behavior.associated_object_as::<Button>())
                        .and_then(|button| button.flyout());
                    if let Some(flyout) = flyout {
                        flyout.hide();
                    }
                },
            )
        }
    }
}

impl ButtonHideFlyoutBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: DisposingBehavior::construct(<Button as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Whether the flyout is open.
    pub fn is_flyout_open(&self) -> bool {
        self.get_value(Self::is_flyout_open_property())
    }

    pub fn set_is_flyout_open(&self, value: bool) {
        self.set_value(Self::is_flyout_open_property(), value)
    }
}
