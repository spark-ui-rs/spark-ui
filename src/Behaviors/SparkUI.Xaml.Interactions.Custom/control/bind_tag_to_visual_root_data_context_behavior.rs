//! Port of `Control/BindTagToVisualRootDataContextBehavior.cs`.

use spark_ui_base::data::BindingPriority;
use spark_ui_base::reactive::IDisposable;
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObject, SparkObjectExtensions,
    SparkObjectImpl, StaticType, StyledElement, StyledElementImpl, Visual,
};
use spark_ui_controls::{Control, TopLevel};
use spark_ui_xaml_interactivity::{
    DisposableAction, DisposingBehavior, DisposingBehaviorImpl, StyledElementBehaviorImpl,
};
use std::rc::Rc;

/// Binds the tag of the associated control to the data context of its top level.
#[repr(C)]
pub struct BindTagToVisualRootDataContextBehavior {
    base: DisposingBehavior,
}

spark_class!(BindTagToVisualRootDataContextBehavior: DisposingBehavior);
spark_class_info!(BindTagToVisualRootDataContextBehavior {
    new: BindTagToVisualRootDataContextBehavior::new
});
spark_ui_base::spark_impl_classes!(
    BindTagToVisualRootDataContextBehavior: SparkObjectImpl,
    StyledElementImpl,
    StyledElementBehaviorImpl,
);

spark_ui_base::spark_overrides! {
    impl DisposingBehaviorImpl for BindTagToVisualRootDataContextBehavior {
        fn on_attached_override(this: &Self) -> Rc<dyn IDisposable> {
            let associated_object = this.associated_object_as::<Control>();
            let visual_root =
                TopLevel::get_top_level(associated_object.as_ref().map(|associated_object| {
                    let visual: &Visual = associated_object;
                    visual
                }));
            if let (Some(visual_root), Some(associated_object)) = (visual_root, associated_object) {
                return Self::bind_data_context_to_tag(&visual_root, &associated_object);
            }

            DisposableAction::empty()
        }
    }
}

impl BindTagToVisualRootDataContextBehavior {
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

    // The reference throws when the source or the target is null; both are references here.
    fn bind_data_context_to_tag(source: &StyledElement, target: &Control) -> Rc<dyn IDisposable> {
        let source_object: &SparkObject = source;
        target.bind(
            Control::tag_property(),
            SparkObjectExtensions::get_observable(
                source_object,
                StyledElement::data_context_property(),
            ),
            BindingPriority::LocalValue,
        )
    }
}
