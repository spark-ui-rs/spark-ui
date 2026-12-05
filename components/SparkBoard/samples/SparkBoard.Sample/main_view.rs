//! Passive shared sample view for desktop content and single-view platform lifetimes.
use spark_ui_base::{
    SparkObjectImpl, Ref, StyledElementImpl, VisualImpl, input::InputElementImpl,
    interactivity::InteractiveImpl, layout::LayoutableImpl,
};
use spark_ui_controls::{
    ContentControlImpl, ControlImpl, UserControl, primitives::TemplatedControlImpl,
};
#[repr(C)]
pub struct MainView {
    base: UserControl,
}
spark_ui_base::spark_class!(MainView:UserControl);
spark_ui_base::spark_class_info!(MainView { new: MainView::new });
spark_ui_base::spark_impl_classes!(MainView:SparkObjectImpl,StyledElementImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,ControlImpl,TemplatedControlImpl,ContentControlImpl);
impl MainView {
    pub fn new() -> Ref<Self> {
        let this = spark_ui_base::instantiate(Self {
            base: UserControl::construct(),
        });
        crate::compiled_main_view::populate(None, &this).unwrap_or_else(|error| panic!("{error}"));
        this
    }
}
