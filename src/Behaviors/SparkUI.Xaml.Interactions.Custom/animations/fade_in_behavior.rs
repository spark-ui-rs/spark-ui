//! Port of `Animations/FadeInBehavior.cs`.

use crate::{AttachedToVisualTreeBehavior, AttachedToVisualTreeBehaviorImpl};
use spark_ui_base::animation::{Animatable, SignedDuration};
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, Ref, SparkObjectImpl,
    SparkProperty, StaticType, StyledElementImpl, StyledProperty, Visual,
};
use spark_ui_xaml_behaviors_animations::{AnimationFactory, AnimationRunner};
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Plays a simple fade in animation when the associated control is attached.
#[repr(C)]
pub struct FadeInBehavior {
    base: AttachedToVisualTreeBehavior,
}

spark_class!(FadeInBehavior: AttachedToVisualTreeBehavior);
spark_class_info!(FadeInBehavior {
    new: FadeInBehavior::new
});
spark_ui_base::spark_impl_classes!(
    FadeInBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingBehaviorImpl,
);

spark_properties! {
    impl FadeInBehavior {
        /// Gets or sets the delay before the animation starts.
        pub fn initial_delay_property() -> StyledProperty<SignedDuration> {
            SparkProperty::register::<FadeInBehavior, _>("InitialDelay", SignedDuration::from_milliseconds(500.0))
        }

        /// Gets or sets the duration of the fade in animation.
        pub fn duration_property() -> StyledProperty<SignedDuration> {
            SparkProperty::register::<FadeInBehavior, _>("Duration", SignedDuration::from_milliseconds(250.0))
        }
    }
}

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeBehaviorImpl for FadeInBehavior {
        /// Called when the behavior is attached to the visual tree.
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            let Some(associated_object) = this.associated_object_as::<Visual>() else {
                return DisposableAction::empty();
            };

            let animation = AnimationFactory::create_fade_in(this.initial_delay(), this.duration());
            let target: &Animatable = &associated_object;
            AnimationRunner::try_run(Some(&*animation), Some(target));

            DisposableAction::empty()
        }
    }
}

impl FadeInBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: AttachedToVisualTreeBehavior::construct(<Visual as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// The delay before the animation starts.
    pub fn initial_delay(&self) -> SignedDuration {
        self.get_value(Self::initial_delay_property())
    }

    pub fn set_initial_delay(&self, value: SignedDuration) {
        self.set_value(Self::initial_delay_property(), value)
    }

    /// The duration of the fade in animation.
    pub fn duration(&self) -> SignedDuration {
        self.get_value(Self::duration_property())
    }

    pub fn set_duration(&self, value: SignedDuration) {
        self.set_value(Self::duration_property(), value)
    }
}
