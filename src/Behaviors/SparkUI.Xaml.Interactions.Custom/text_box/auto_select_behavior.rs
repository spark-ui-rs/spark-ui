//! Port of `TextBox/AutoSelectBehavior.cs`.

use spark_ui_base::threading::{Dispatcher, DispatcherPriority};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, Ref, SparkObjectImpl, StaticType, StyledElementImpl,
};
use spark_ui_controls::TextBox;
use spark_ui_xaml_interactivity::{
    StyledElementBehaviorImpl, StyledElementBehaviorImplExt, StyledElementBehaviorOfT,
};

/// Automatically selects the entire content of the associated [`TextBox`] when it is loaded.
#[repr(C)]
pub struct AutoSelectBehavior {
    base: StyledElementBehaviorOfT,
}

spark_class!(AutoSelectBehavior: StyledElementBehaviorOfT);
spark_class_info!(AutoSelectBehavior {
    new: AutoSelectBehavior::new
});
spark_ui_base::spark_impl_classes!(AutoSelectBehavior: SparkObjectImpl, StyledElementImpl);

spark_ui_base::spark_overrides! {
    impl StyledElementBehaviorImpl for AutoSelectBehavior {
        fn on_loaded(this: &Self) {
            Self::parent_on_loaded(this);

            let behavior = this.to_ref().downgrade();
            Dispatcher::ui_thread().post_local(
                move || {
                    if let Some(text_box) =
                        behavior.upgrade().and_then(|behavior| behavior.associated_object_as::<TextBox>())
                    {
                        text_box.select_all();
                    }
                },
                DispatcherPriority::DEFAULT,
            );
        }
    }
}

impl AutoSelectBehavior {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementBehaviorOfT::construct(<TextBox as StaticType>::TYPE),
        }
    }

    /// Creates a behavior.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
