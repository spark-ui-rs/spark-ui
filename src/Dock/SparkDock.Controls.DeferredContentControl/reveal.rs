// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
use spark_ui_base::animation::easings::{CubicEaseOut, Easing};
use spark_ui_base::animation::{DoubleTransition, SignedDuration, TransitionBaseImpl, Transitions};
use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl, Visual,
};
use spark_ui_controls::Control;
use std::time::Duration;
#[repr(C)]
struct DeferredRevealTransition {
    base: DoubleTransition,
}
spark_class!(DeferredRevealTransition:DoubleTransition);
spark_class_info!(DeferredRevealTransition {});
spark_impl_classes!(DeferredRevealTransition:SparkObjectImpl,TransitionBaseImpl);
fn create(duration: Duration) -> Ref<DeferredRevealTransition> {
    let transition = spark_ui_base::instantiate(DeferredRevealTransition {
        base: DoubleTransition::construct(),
    });
    transition.set_property(Some(Visual::opacity_property().as_property()));
    transition.set_duration(SignedDuration::from(duration));
    transition.set_easing(Easing::from(CubicEaseOut::new()));
    transition
}
pub(crate) fn apply(control: &Control, duration: Duration, should_reveal: bool) {
    if !should_reveal || duration.is_zero() {
        control.set_opacity(1.0);
        return;
    }
    ensure(control, duration);
    control.set_opacity(0.85);
    let control = control.to_ref();
    Dispatcher::ui_thread().post_local(
        move || control.set_current_value(Visual::opacity_property(), 1.0),
        DispatcherPriority::BACKGROUND,
    );
}
fn ensure(control: &Control, duration: Duration) {
    if let Some(transitions) = control.transitions() {
        for index in 0..transitions.count() {
            let transition = transitions.get(index);
            if let Some(object) = transition.as_object() {
                if let Some(reveal) = object.cast::<DeferredRevealTransition>() {
                    reveal.set_duration(SignedDuration::from(duration));
                    reveal.set_easing(Easing::from(CubicEaseOut::new()));
                    return;
                }
                if object.cast::<DoubleTransition>().is_some()
                    && transition.property() == Visual::opacity_property().as_property()
                {
                    return;
                }
            }
        }
        transitions.add(create(duration).into());
    } else {
        control.set_transitions(Some(Transitions::from_items([create(duration).into()])));
    }
}
