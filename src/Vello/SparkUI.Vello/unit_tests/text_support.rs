//! What the text suites share: the test fonts as manifest resources and the
//! services of upstream's `TestServices.MockPlatformRenderInterface`.
//!
//! The fonts are the ones of the Skia backend's unit tests
//! (`src/Skia/SparkUI.Skia/test_assets`, 31 MB): they are included from
//! there and not copied, and registered under the resource names of this
//! crate (`SparkUI.Vello.UnitTests.Assets.*` for the render test assets,
//! `SparkUI.Vello.UnitTests.Fonts.*` for the fonts of the test project) in
//! the assembly `spark-ui-vello`.

use super::TestFontManager;
use crate::VelloTypeface;
use spark_ui_base::media::fonts::testing::TestFontBuilder;
use spark_ui_base::media::{
    FontSimulations, FontStretch, FontStyle, FontWeight, IPlatformTypeface, Typeface,
};
use spark_ui_base::platform::{
    register_manifest_resources, IFontManagerImpl, IPlatformRenderInterface, ITextShaperImpl,
    StandardAssetLoader,
};
use spark_ui_base::rendering::testing::{DrawingLog, MockPlatformRenderInterface};
use spark_ui_base::utilities::Locale;
use spark_ui_controls::testing::TestServices;
use spark_ui_harfbuzz::HarfBuzzTextShaper;
use std::io::Read;
use std::rc::Rc;
use std::sync::Once;

/// The assembly the test fonts are manifest resources of.
pub(crate) const ASSEMBLY: &str = "spark-ui-vello";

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
/// Upstream's render interface is the headless one; here it is the mock
/// render interface of the base crate's render test doubles, as in the
/// suites of the Skia backend.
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

/// The `Platform CJK` face of the CJK layout tests, built in code.
pub(crate) fn platform_cjk() -> TestFontBuilder {
    TestFontBuilder::new("Platform CJK")
        .codepoints(&CJK_RANGES)
        .units_per_em(1000)
        .advance(1000)
}

const CJK_RANGES: [(u32, u32); 2] = [(0x3000, 0x303F), (0x4E00, 0x9FFF)];

/// A font manager that adds the `Platform CJK` face as the fallback of CJK characters to another one.
pub(crate) struct PlatformCjkFontManager {
    inner: Rc<dyn IFontManagerImpl>,
    cjk: Rc<VelloTypeface>,
}

impl PlatformCjkFontManager {
    pub(crate) fn new(inner: Rc<dyn IFontManagerImpl>) -> Self {
        let cjk = VelloTypeface::from_bytes(platform_cjk().build_bytes(), FontSimulations::None)
            .expect("the generated CJK face is read");

        Self { inner, cjk }
    }
}

impl IFontManagerImpl for PlatformCjkFontManager {
    fn get_default_font_family_name(&self) -> String {
        self.inner.get_default_font_family_name()
    }

    fn get_installed_font_family_names(&self, check_for_updates: bool) -> Vec<String> {
        self.inner
            .get_installed_font_family_names(check_for_updates)
    }

    fn try_match_character(
        &self,
        codepoint: i32,
        font_style: FontStyle,
        font_weight: FontWeight,
        font_stretch: FontStretch,
        family_name: Option<&str>,
        culture: Option<&Locale>,
    ) -> Option<Rc<dyn IPlatformTypeface>> {
        let in_cjk_range = u32::try_from(codepoint).is_ok_and(|codepoint| {
            CJK_RANGES
                .iter()
                .any(|&(low, high)| (low..=high).contains(&codepoint))
        });

        if in_cjk_range {
            return Some(self.cjk.clone());
        }

        self.inner.try_match_character(
            codepoint,
            font_style,
            font_weight,
            font_stretch,
            family_name,
            culture,
        )
    }

    fn try_create_glyph_typeface(
        &self,
        family_name: &str,
        style: FontStyle,
        weight: FontWeight,
        stretch: FontStretch,
    ) -> Option<Rc<dyn IPlatformTypeface>> {
        self.inner
            .try_create_glyph_typeface(family_name, style, weight, stretch)
    }

    fn try_create_glyph_typeface_from_stream(
        &self,
        stream: &mut dyn Read,
        font_simulations: FontSimulations,
    ) -> Option<Rc<dyn IPlatformTypeface>> {
        self.inner
            .try_create_glyph_typeface_from_stream(stream, font_simulations)
    }

    fn try_get_family_typefaces(&self, family_name: &str) -> Option<Vec<Typeface>> {
        self.inner.try_get_family_typefaces(family_name)
    }

    fn dispose(&self) {
        self.inner.dispose();
    }
}

macro_rules! test_fonts {
    ($(($folder:literal, $namespace:literal, $file:literal)),* $(,)?) => {
        &[$((
            concat!("SparkUI.Vello.UnitTests.", $namespace, ".", $file),
            include_bytes!(concat!("../../../Skia/SparkUI.Skia/test_assets/", $folder, "/", $file)) as &[u8],
        )),*]
    };
}

static RESOURCES: &[(&str, &[u8])] = test_fonts![
    ("assets", "Assets", "AdobeBlank2VF.ttf"),
    ("assets", "Assets", "Inter-Bold.ttf"),
    ("assets", "Assets", "Inter-Regular.ttf"),
    ("assets", "Assets", "InterVariable.ttf"),
    ("assets", "Assets", "Manrope-Light.ttf"),
    ("assets", "Assets", "NotoMono-Regular.ttf"),
    ("assets", "Assets", "NotoSans-Italic.ttf"),
    ("assets", "Assets", "NotoSansArabic-Regular.ttf"),
    ("assets", "Assets", "NotoSansDeseret-Regular.ttf"),
    ("assets", "Assets", "NotoSansHebrew-Regular.ttf"),
    ("assets", "Assets", "NotoSansMiao-Regular.ttf"),
    ("assets", "Assets", "NotoSansTamil-Regular.ttf"),
    ("assets", "Assets", "SourceSerif4_36pt-Italic.ttf"),
    ("assets", "Assets", "TwitterColorEmoji-SVGinOT.ttf"),
    ("fonts", "Fonts", "BareMinimum.ttf"),
    ("fonts", "Fonts", "CascadiaCode.ttf"),
    ("fonts", "Fonts", "DejaVuSans.ttf"),
    ("fonts", "Fonts", "Inter-Regular.LineGap800.ttf"),
    ("fonts", "Fonts", "Manrope-Light.ttf"),
    ("fonts", "Fonts", "NotoSansArabic-NoLayout.ttf"),
    ("fonts", "Fonts", "NotoSansJP-Subset.ttf"),
    ("fonts", "Fonts", "NotoSansSC-Subset.ttf"),
    ("fonts", "Fonts", "TestFontNoCmap412.ttf"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use skrifa::MetadataProvider;

    /// The strings of the six CJK layout tests of `text_formatter_tests.rs` and `text_layout_tests.rs`.
    const CJK_TEST_STRINGS: [&str; 5] = [
        "一二三四 TEXT 一二三四五六七八九十零",
        "一二三四五六七八九十一二三四五六七八九十",
        "一一一一一一一一一一",
        "一二三",
        "一二\u{3000}\u{3000}\u{3000}",
    ];

    fn glyph_of(face: &VelloTypeface, character: char) -> u32 {
        face.face()
            .font_ref()
            .charmap()
            .map(character)
            .map_or(0, |glyph| glyph.to_u32())
    }

    #[test]
    fn platform_cjk_covers_the_cjk_test_strings() {
        let face = VelloTypeface::from_bytes(platform_cjk().build_bytes(), FontSimulations::None)
            .expect("the generated CJK face is read");

        for character in CJK_TEST_STRINGS.iter().flat_map(|text| text.chars()) {
            if character.is_ascii() {
                assert_eq!(
                    0,
                    glyph_of(&face, character),
                    "{character:?} is Latin and stays with the default face"
                );
            } else {
                assert_ne!(
                    0,
                    glyph_of(&face, character),
                    "{character:?} has a glyph in the CJK face"
                );
            }
        }
    }

    #[test]
    fn platform_cjk_font_manager_matches_cjk_and_delegates_the_rest() {
        let inner = Rc::new(TestFontManager::new());
        let manager = PlatformCjkFontManager::new(inner.clone());

        let matched = |character: char| {
            manager.try_match_character(
                character as i32,
                FontStyle::Normal,
                FontWeight::Normal,
                FontStretch::Normal,
                None,
                None,
            )
        };

        let cjk = matched('一').expect("a CJK character is matched");
        assert_eq!("Platform CJK", cjk.family_name());
        assert!(matched('\u{3000}').is_some());

        assert!(
            matched('T').is_none(),
            "a Latin character is the inner manager's"
        );
        assert_eq!(
            inner.get_default_font_family_name(),
            manager.get_default_font_family_name()
        );
    }
}
