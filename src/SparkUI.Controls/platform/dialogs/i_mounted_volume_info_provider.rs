use super::MountedVolumeInfo;
use spark_ui_base::collections::SparkList;
use spark_ui_base::reactive::IDisposable;
use std::rc::Rc;

/// Defines a platform-specific mount volumes info provider implementation.
///
/// This API is unstable: it may change with the platform backends.
pub trait IMountedVolumeInfoProvider {
    /// Listens to any changes in volume mounts and forwards updates to the
    /// referenced [`MountedVolumeInfo`] collection, until the returned
    /// handle is disposed.
    fn listen(&self, mounted_drives: SparkList<MountedVolumeInfo>) -> Rc<dyn IDisposable>;
}
