//! Video surface specialization of the portable texture presenter. All imports,
//! resize, generation cancellation and GPU retirement stay in TexturePresenter.
use spark_ui_base::{
    input::InputElementImpl, instantiate, interactivity::InteractiveImpl, layout::LayoutableImpl,
    spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl, StyledElementImpl,
    VisualImpl,
};
use spark_ui_controls::ControlImpl;
use spark_ui_media_controls::TexturePresenter;
#[repr(C)]
pub struct MediaPlayerPresenter {
    base: TexturePresenter,
}
spark_class!(MediaPlayerPresenter:TexturePresenter);
spark_class_info!(MediaPlayerPresenter {
    new: MediaPlayerPresenter::new
});
spark_impl_classes!(MediaPlayerPresenter:SparkObjectImpl,StyledElementImpl,VisualImpl,LayoutableImpl,InteractiveImpl,InputElementImpl,ControlImpl);
impl MediaPlayerPresenter {
    pub fn construct() -> Self {
        Self {
            base: TexturePresenter::construct(),
        }
    }
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
