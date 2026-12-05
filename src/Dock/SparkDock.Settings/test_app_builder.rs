//! Original settings test application and Headless builder fixture.
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
};
use spark_ui_controls::{AppBuilder, Application, ApplicationImpl, NewApplication};
use spark_ui_headless::{SparkHeadlessPlatformExtensions, SparkHeadlessPlatformOptions};
#[repr(C)]
pub(crate) struct App {
    base: Application,
}
spark_class!(App:Application);
spark_class_info!(App {});
spark_impl_classes!(App:SparkObjectImpl,ApplicationImpl);
impl NewApplication for App {
    fn new_application() -> Ref<Self> {
        instantiate(Self {
            base: Application::construct(),
        })
    }
}
pub(crate) struct TestAppBuilder;
impl TestAppBuilder {
    pub(crate) fn build_spark_app() -> AppBuilder {
        AppBuilder::configure::<App>().use_headless(SparkHeadlessPlatformOptions::default())
    }
}
