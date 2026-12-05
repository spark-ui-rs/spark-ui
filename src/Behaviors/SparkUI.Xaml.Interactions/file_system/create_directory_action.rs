//! Port of `FileSystem/CreateDirectoryAction.cs`.

use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_properties, BoxedValue, Ref, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty,
};
use spark_ui_xaml_interactivity::{StyledElementAction, StyledElementActionImpl};
use std::rc::Rc;

/// An action that creates a directory at the specified path (and the directories above it).
#[repr(C)]
pub struct CreateDirectoryAction {
    base: StyledElementAction,
}

spark_class!(CreateDirectoryAction: StyledElementAction);
spark_class_info!(CreateDirectoryAction {
    new: CreateDirectoryAction::new
});
spark_ui_base::spark_impl_classes!(CreateDirectoryAction: SparkObjectImpl, StyledElementImpl);

spark_properties! {
    impl CreateDirectoryAction {
        /// Identifies the `Path` property.
        pub fn path_property() -> StyledProperty<Option<String>> {
            SparkProperty::register::<CreateDirectoryAction, _>("Path", None)
        }
    }
}

impl StyledElementActionImpl for CreateDirectoryAction {
    /// Creates the directory. Returns true if it exists afterwards; else false.
    fn execute(
        this: &Self,
        _sender: Option<&BoxedValue>,
        _parameter: Option<&BoxedValue>,
    ) -> Option<BoxedValue> {
        let Some(path) = this.path().filter(|path| !path.is_empty()) else {
            return Some(Rc::new(false));
        };

        Some(Rc::new(std::fs::create_dir_all(path).is_ok()))
    }
}

impl CreateDirectoryAction {
    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: StyledElementAction::construct(),
        }
    }

    /// Creates an action.
    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets or sets the path of the directory to create.
    pub fn path(&self) -> Option<String> {
        self.get_value(Self::path_property())
    }

    pub fn set_path(&self, value: Option<String>) {
        self.set_value(Self::path_property(), value)
    }
}
