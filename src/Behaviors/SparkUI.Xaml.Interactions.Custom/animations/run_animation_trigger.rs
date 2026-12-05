//! Port of `Animations/RunAnimationTrigger.cs`.

use crate::{
    AnimationBuilderRef, AttachedToVisualTreeTriggerBase, AttachedToVisualTreeTriggerBaseImpl,
};
use spark_ui_base::animation::Animation;
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, Ref, SparkObjectImpl,
    SparkProperty, StaticType, StyledElementImpl, StyledProperty,
};
use spark_ui_controls::Control;
use spark_ui_xaml_behaviors_animations::AnimationRunner;
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingTriggerImpl, Interaction, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Runs an animation and invokes actions when the associated control is attached to the visual
/// tree.
#[repr(C)]
pub struct RunAnimationTrigger {
    base: AttachedToVisualTreeTriggerBase,
}

spark_class!(RunAnimationTrigger: AttachedToVisualTreeTriggerBase);
spark_class_info!(RunAnimationTrigger {
    new: RunAnimationTrigger::new
});
spark_ui_base::spark_impl_classes!(
    RunAnimationTrigger: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
    DisposingTriggerImpl,
);

spark_properties! {
    impl RunAnimationTrigger {
        /// Identifies the `Animation` property.
        pub fn animation_property() -> StyledProperty<Option<Ref<Animation>>> {
            SparkProperty::register::<RunAnimationTrigger, _>("Animation", None)
        }

        /// Identifies the `AnimationBuilder` property.
        pub fn animation_builder_property() -> StyledProperty<Option<AnimationBuilderRef>> {
            SparkProperty::register::<RunAnimationTrigger, _>("AnimationBuilder", None)
        }
    }
}

spark_ui_base::spark_overrides! {
    impl AttachedToVisualTreeTriggerBaseImpl for RunAnimationTrigger {
        fn on_attached_to_visual_tree_override(this: &Self) -> Rc<dyn IDisposable> {
            let Some(associated_object) = this.associated_object_as::<Control>() else {
                return DisposableAction::empty();
            };

            let animation = this.animation();
            let animation_builder = this.animation_builder();
            let task = AnimationRunner::try_build_and_run_async(
                Some(&*associated_object),
                animation.as_deref(),
                animation_builder.as_deref(),
            );
            if let Some(task) = task {
                // Deviation (DEVIATIONS.md, Behaviors): the `ContinueWith` of the task of the
                // reference is a continuation of the task of the animation.
                let trigger: Ref<RunAnimationTrigger> = this.to_ref();
                task.on_completed(move || {
                    Dispatcher::ui_thread().post_local(
                        move || {
                            let sender =
                                trigger.associated_object().map(|associated_object| Rc::new(associated_object) as BoxedValue);
                            Interaction::execute_actions(sender.as_ref(), trigger.actions().as_ref(), None);
                        },
                        DispatcherPriority::DEFAULT,
                    );
                });
            }

            DisposableAction::empty()
        }
    }
}

impl RunAnimationTrigger {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: AttachedToVisualTreeTriggerBase::construct(<Control as StaticType>::TYPE),
        }
    }

    /// Creates a trigger.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the animation to run.
    pub fn animation(&self) -> Option<Ref<Animation>> {
        self.get_value(Self::animation_property())
    }

    pub fn set_animation(&self, value: Option<Ref<Animation>>) {
        self.set_value(Self::animation_property(), value)
    }

    /// Gets or sets the animation builder used to create an animation.
    pub fn animation_builder(&self) -> Option<AnimationBuilderRef> {
        self.get_value(Self::animation_builder_property())
    }

    pub fn set_animation_builder(&self, value: Option<AnimationBuilderRef>) {
        self.set_value(Self::animation_builder_property(), value)
    }
}
