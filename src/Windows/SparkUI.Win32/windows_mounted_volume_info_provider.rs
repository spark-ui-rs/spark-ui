//! Port of `WindowsMountedVolumeInfoProvider.cs`.

use crate::windows_mounted_volume_info_listener::WindowsMountedVolumeInfoListener;
use spark_ui_base::collections::SparkList;
use spark_ui_base::reactive::IDisposable;
use spark_ui_controls::platform::{IMountedVolumeInfoProvider, MountedVolumeInfo};
use std::rc::Rc;

#[derive(Default)]
pub(crate) struct WindowsMountedVolumeInfoProvider;

impl IMountedVolumeInfoProvider for WindowsMountedVolumeInfoProvider {
    fn listen(&self, mounted_drives: SparkList<MountedVolumeInfo>) -> Rc<dyn IDisposable> {
        Rc::new(WindowsMountedVolumeInfoListener::new(mounted_drives))
    }
}
