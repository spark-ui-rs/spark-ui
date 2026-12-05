//! Port of `Properties/AnimationTypeForwards.cs`.
//!
//! The reference forwards the animation types, which moved to the animations project, from this
//! assembly (`[assembly: TypeForwardedTo(..)]`), so code built against the earlier assembly finds
//! them here. The port re-exports them: `spark_ui_xaml_interactions_custom::FadeAnimation` is the
//! type of `spark_ui_xaml_behaviors_animations`. Markup needs no forward: the animations crate
//! declares its types in the namespace `SparkUI.Xaml.Interactions.Custom` already.

pub use spark_ui_xaml_behaviors_animations::{
    AttentionAnimations, EntranceAnimations, ExitAnimations, FadeAnimation, FramerMotionAnimations,
    IAnimationBuilder, RotateAnimation, ScaleAnimation, SelectingItemsControlBehavior,
    SlidingAnimation, SpecialAnimations,
};
