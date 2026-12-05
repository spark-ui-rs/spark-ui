//! The provider of the mounted volumes for the managed file dialogs (the
//! port of `LinuxMountedVolumeInfoProvider.cs`).

use crate::linux_mounted_volume_info_listener::LinuxMountedVolumeInfoListener;
use spark_ui_base::collections::SparkList;
use spark_ui_base::reactive::IDisposable;
use spark_ui_controls::platform::{IMountedVolumeInfoProvider, MountedVolumeInfo};
use std::rc::Rc;

#[derive(Default)]
pub struct LinuxMountedVolumeInfoProvider;

impl LinuxMountedVolumeInfoProvider {
    pub fn new() -> Self {
        Self
    }
}

impl IMountedVolumeInfoProvider for LinuxMountedVolumeInfoProvider {
    fn listen(&self, mounted_drives: SparkList<MountedVolumeInfo>) -> Rc<dyn IDisposable> {
        LinuxMountedVolumeInfoListener::new(mounted_drives)
    }
}
