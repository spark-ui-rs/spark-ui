//! The class of the document `App.xaml`: an application class with `new()` only.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
};
use spark_ui_controls::{Application, ApplicationImpl};

/// An application whose resources merge a dictionary of the library.
#[repr(C)]
pub struct App {
    base: Application,
}

spark_class!(App: Application);
spark_class_info!(App { new: App::new });
spark_impl_classes!(App: SparkObjectImpl);

impl ApplicationImpl for App {
    fn initialize(this: &Self) {
        crate::register_types();
        if let Err(error) = crate::compiled_app::populate(None, &this.to_ref()) {
            panic!("{error}");
        }
    }
}

impl App {
    /// Field initialisation.
    pub fn construct() -> Self {
        Self {
            base: Application::construct(),
        }
    }

    /// Creates the application; its document populates it when it is initialised.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
