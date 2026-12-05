//! Port of upstream's Skia unit test project (`tests/*.Skia.UnitTests`):
//! the suites under their upstream names, one module per upstream file, and
//! the test doubles they share.
//!
//! The fonts upstream embeds as manifest resources are registered here
//! under the same resource names (`SparkUI.Skia.UnitTests.Assets.*` for the
//! render test assets, `SparkUI.Skia.UnitTests.Fonts.*` for the fonts of
//! the project) in the assembly `spark-ui-skia`. Upstream's `Win32Fact` and
//! `Win32Theory` (skipped unless the tests run on Windows) are
//! `#[cfg_attr(not(windows), ignore = "...")]` with upstream's message.

mod combined_geometry_impl_tests;
mod drawing_context_helper_tests;
mod drawing_context_impl_tests;
mod drawing_context_transform_tests;
mod hit_testing;
mod media;
mod path_geometry_tests;
mod render_bounds_tests;
mod skia_options_tests;
mod test_font_manager;
mod two_level_cache_tests;

pub(crate) use test_font_manager::TestFontManager;

use spark_ui_base::platform::{
    register_manifest_resources, IPlatformRenderInterface, ITextShaperImpl, StandardAssetLoader,
};
use spark_ui_base::rendering::testing::{DrawingLog, MockPlatformRenderInterface};
use spark_ui_controls::testing::TestServices;
use spark_ui_harfbuzz::HarfBuzzTextShaper;
use std::rc::Rc;
use std::sync::Once;

/// The assembly the test fonts are manifest resources of.
pub(crate) const ASSEMBLY: &str = "spark-ui-skia";

/// Registers the embedded test fonts and loads the Inter font assembly,
/// which upstream's test project references. Idempotent.
pub(crate) fn register_test_assets() {
    static REGISTERED: Once = Once::new();

    REGISTERED.call_once(|| {
        register_manifest_resources(ASSEMBLY, RESOURCES);

        // The assets of a referenced assembly are there from the start.
        spark_ui_fonts_inter::register_assets();
    });
}

/// Upstream's `TestServices.MockPlatformRenderInterface`: the standard asset
/// loader, a render interface that records nothing, the test font manager
/// and the HarfBuzz text shaper. Tests replace services with the `with_*`
/// methods, as upstream's `With(...)`.
///
/// Upstream's render interface is the headless one; the port has no
/// headless platform, so it is the mock render interface of the base
/// crate's render test doubles.
pub(crate) fn mock_platform_render_interface() -> TestServices {
    register_test_assets();

    TestServices {
        asset_loader: Some(Rc::new(StandardAssetLoader::new(None))),
        render_interface: Some(
            MockPlatformRenderInterface::new(DrawingLog::new()) as Rc<dyn IPlatformRenderInterface>
        ),
        font_manager_impl: Some(Rc::new(TestFontManager::new())),
        text_shaper_impl: Some(Rc::new(HarfBuzzTextShaper::new()) as Rc<dyn ITextShaperImpl>),
        ..TestServices::default()
    }
}

static RESOURCES: &[(&str, &[u8])] = &[
    (
        "SparkUI.Skia.UnitTests.Assets.AdobeBlank2VF.ttf",
        include_bytes!("../test_assets/assets/AdobeBlank2VF.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.Inter-Bold.ttf",
        include_bytes!("../test_assets/assets/Inter-Bold.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.Inter-Regular.ttf",
        include_bytes!("../test_assets/assets/Inter-Regular.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.InterVariable.ttf",
        include_bytes!("../test_assets/assets/InterVariable.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.Manrope-Light.ttf",
        include_bytes!("../test_assets/assets/Manrope-Light.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.NotoMono-Regular.ttf",
        include_bytes!("../test_assets/assets/NotoMono-Regular.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.NotoSans-Italic.ttf",
        include_bytes!("../test_assets/assets/NotoSans-Italic.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.NotoSansArabic-Regular.ttf",
        include_bytes!("../test_assets/assets/NotoSansArabic-Regular.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.NotoSansDeseret-Regular.ttf",
        include_bytes!("../test_assets/assets/NotoSansDeseret-Regular.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.NotoSansHebrew-Regular.ttf",
        include_bytes!("../test_assets/assets/NotoSansHebrew-Regular.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.NotoSansMiao-Regular.ttf",
        include_bytes!("../test_assets/assets/NotoSansMiao-Regular.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.NotoSansTamil-Regular.ttf",
        include_bytes!("../test_assets/assets/NotoSansTamil-Regular.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.SourceSerif4_36pt-Italic.ttf",
        include_bytes!("../test_assets/assets/SourceSerif4_36pt-Italic.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Assets.TwitterColorEmoji-SVGinOT.ttf",
        include_bytes!("../test_assets/assets/TwitterColorEmoji-SVGinOT.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Fonts.BareMinimum.ttf",
        include_bytes!("../test_assets/fonts/BareMinimum.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Fonts.CascadiaCode.ttf",
        include_bytes!("../test_assets/fonts/CascadiaCode.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Fonts.DejaVuSans.ttf",
        include_bytes!("../test_assets/fonts/DejaVuSans.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Fonts.Inter-Regular.LineGap800.ttf",
        include_bytes!("../test_assets/fonts/Inter-Regular.LineGap800.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Fonts.Manrope-Light.ttf",
        include_bytes!("../test_assets/fonts/Manrope-Light.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Fonts.NotoSansArabic-NoLayout.ttf",
        include_bytes!("../test_assets/fonts/NotoSansArabic-NoLayout.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Fonts.NotoSansJP-Subset.ttf",
        include_bytes!("../test_assets/fonts/NotoSansJP-Subset.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Fonts.NotoSansSC-Subset.ttf",
        include_bytes!("../test_assets/fonts/NotoSansSC-Subset.ttf"),
    ),
    (
        "SparkUI.Skia.UnitTests.Fonts.TestFontNoCmap412.ttf",
        include_bytes!("../test_assets/fonts/TestFontNoCmap412.ttf"),
    ),
];
