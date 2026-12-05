//! spark-ui-dialogs
//!
//! The managed dialogs: the managed file chooser ([`ManagedFileChooser`]
//! over a [`ManagedFileChooserViewModel`](internal::ManagedFileChooserViewModel)),
//! the storage provider that shows it ([`ManagedStorageProvider`]), the
//! application builder extension that makes it the file picker of every top
//! level ([`ManagedFileDialogExtensions::use_managed_system_dialogs`]).
//!
//! The control themes of the file chooser are part of the themes
//! (`Controls/ManagedFileChooser.xaml` of the Fluent and the Simple theme).
//! The font of the crate is embedded by its build (`build.rs`) as an asset of
//! the assembly `SparkUI.Dialogs`.
//!
//! ```ignore
//! AppBuilder::configure::<App>().use_platform_detect().use_managed_system_dialogs()
//! ```

// `compiled_markup` (the embedded assets, the loader table of the crate and `register()`),
// which the build script of the crate generates (docs/porting/xaml.md, 9.5.13 and 9.6).
spark_ui_markup_xaml::include_compiled_xaml!();
pub mod internal;
mod managed_file_chooser;
mod managed_file_chooser_overwrite_prompt;
// The storage provider works on the local file system, which the browser does not have (as
// the file-system storage of the base library).
#[cfg(not(target_arch = "wasm32"))]
mod managed_file_dialog_extensions;
mod managed_file_dialog_options;
#[cfg(not(target_arch = "wasm32"))]
mod managed_storage_provider;
mod register_types;
mod rust_paths;
#[cfg(not(target_arch = "wasm32"))]
mod task_completion_source;

pub use managed_file_chooser::ManagedFileChooser;
pub use managed_file_chooser_overwrite_prompt::ManagedFileChooserOverwritePrompt;
#[cfg(not(target_arch = "wasm32"))]
pub use managed_file_dialog_extensions::ManagedFileDialogExtensions;
pub use managed_file_dialog_options::ManagedFileDialogOptions;
#[cfg(not(target_arch = "wasm32"))]
pub use managed_storage_provider::ManagedStorageProvider;
pub use register_types::{register_types, ASSEMBLY};

#[cfg(test)]
mod tests;
