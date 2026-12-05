//! Port of `Xaml/WindowTests.cs`.

use spark_ui_base::Ref;
use spark_ui_controls::{Window, WindowTransparencyLevel};

use crate::support::app::mock_windowing_platform_application;
use crate::support::loader::parse;

#[test]
fn can_specify_transparency_level_hint() {
    let _app = mock_windowing_platform_application();
    let xaml = "<Window xmlns='https://github.com/spark-ui-rs' TransparencyLevelHint='Blur,Transparent,None'/>";

    let target = parse::<Ref<Window>>(xaml);

    assert_eq!(
        &[
            WindowTransparencyLevel::blur(),
            WindowTransparencyLevel::transparent(),
            WindowTransparencyLevel::none()
        ][..],
        &*target.transparency_level_hint()
    );
}
