//! Port of `Focus/AutoFocusBehavior.cs`.

use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StaticType, StyledElementImpl,
};
use spark_ui_controls::Control;
use spark_ui_xaml_interactivity::{
    StyledElementBehaviorImpl, StyledElementBehaviorImplExt, StyledElementBehaviorOfT,
};

/// Sets the keyboard focus on the associated control when it is loaded.
#[repr(C)]
pub struct AutoFocusBehavior {
    base: StyledElementBehaviorOfT,
}

spark_class!(AutoFocusBehavior: StyledElementBehaviorOfT);
spark_class_info!(AutoFocusBehavior {
    new: AutoFocusBehavior::new
});
spark_ui_base::spark_impl_classes!(AutoFocusBehavior: SparkObjectImpl, StyledElementImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for AutoFocusBehavior {
        fn on_loaded(this: &Self) {
            Self::parent_on_loaded(this);

            let behavior = this.to_ref().downgrade();
            Dispatcher::ui_thread().post_local(
                move || {
                    if let Some(associated_object) =
                        behavior.upgrade().and_then(|behavior| behavior.associated_object_as::<Control>())
                    {
                        associated_object.focus();
                    }
                },
                DispatcherPriority::DEFAULT,
            );
        }
    }
}

impl AutoFocusBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementBehaviorOfT::construct(<Control as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
