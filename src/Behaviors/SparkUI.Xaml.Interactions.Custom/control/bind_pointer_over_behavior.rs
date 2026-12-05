//! Port of `Control/BindPointerOverBehavior.cs`.

use spark_ui_base::data::BindingMode;
use spark_ui_base::input::InputElement;
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, Ref, SparkObjectImpl,
    SparkProperty, SparkPropertyChangedEventArgs, StaticType, StyledElementImpl, StyledProperty,
    StyledPropertyOptions,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehavior, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Binds [`is_pointer_over`](Self::is_pointer_over) to whether the pointer is over the associated
/// control.
#[repr(C)]
pub struct BindPointerOverBehavior {
    base: DisposingBehavior,
}

spark_class!(BindPointerOverBehavior: DisposingBehavior);
spark_class_info!(BindPointerOverBehavior {
    new: BindPointerOverBehavior::new
});
spark_ui_base::spark_impl_classes!(BindPointerOverBehavior: SparkObjectImpl, StyledElementImpl, StyledElementBehaviorImpl);

spark_properties! {
    impl BindPointerOverBehavior {
        /// Identifies the `IsPointerOver` property.
        pub fn is_pointer_over_property() -> StyledProperty<bool> {
            SparkProperty::register_with::<BindPointerOverBehavior, _>(
                "IsPointerOver",
                StyledPropertyOptions::new(false).default_binding_mode(BindingMode::TwoWay),
            )
        }
    }
}

spark_ui_base::spark_overrides! {
    impl DisposingBehaviorImpl for BindPointerOverBehavior {
        fn on_attached_override(this: &Self) -> Rc<dyn IDisposable> {
            let Some(control) = this.associated_object_as::<Control>() else {
                return DisposableAction::empty();
            };

            let behavior = this.to_ref().downgrade();
            let subscription = control.property_changed(move |e: &SparkPropertyChangedEventArgs<'_>| {
                if e.property() == InputElement::is_pointer_over_property().as_property() {
                    if let Some(behavior) = behavior.upgrade() {
                        behavior.set_is_pointer_over(e.new_value().downcast_ref::<bool>() == Some(&true));
                    }
                }
            });

            let behavior = this.to_ref().downgrade();
            DisposableAction::create(move || {
                subscription.dispose();
                if let Some(behavior) = behavior.upgrade() {
                    behavior.set_is_pointer_over(false);
                }
            })
        }
    }
}

impl BindPointerOverBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: DisposingBehavior::construct(<Control as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets whether the pointer is over the associated control. This is a property of
    /// the object model, bound in both directions by default.
    pub fn is_pointer_over(&self) -> bool {
        self.get_value(Self::is_pointer_over_property())
    }

    pub fn set_is_pointer_over(&self, value: bool) {
        self.set_value(Self::is_pointer_over_property(), value)
    }
}
