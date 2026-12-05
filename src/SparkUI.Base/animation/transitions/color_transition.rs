use crate::animation::animators::ColorAnimator;
use crate::animation::{AnimatorDrivenTransition, Transition, TransitionBase};
use crate::media::Color;
use crate::reactive::IObservable;
use crate::spark_transition_class;
use std::rc::Rc;

spark_transition_class!(
    /// Transition class that handles properties with [`Color`] types.
    ColorTransition: Color
);

impl Transition<Color> for ColorTransition {
    fn do_transition(
        this: &Self,
        progress: Rc<dyn IObservable<f64>>,
        old_value: Color,
        new_value: Color,
    ) -> Rc<dyn IObservable<Color>> {
        AnimatorDrivenTransition::transition::<ColorAnimator>(
            this.easing(),
            progress,
            old_value,
            new_value,
        )
    }
}
