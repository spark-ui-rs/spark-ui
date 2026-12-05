//! Port of upstream's `Media/FontCollectionTryMatchCharacterTests.cs` of the
//! Skia unit tests.
//!
//! Exercises the tiered `FontCollectionBase.TryMatchCharacter` algorithm
//! (Tier A to Tier E) using a small set of embedded test fonts and a stub
//! subclass that intercepts the platform-fallback hook.

use crate::unit_tests::mock_platform_render_interface;
use crate::FontManagerImpl;
use spark_ui_base::media::fonts::{
    FontCollectionBase, FontCollectionBaseImpl, FontCollectionKey, IFontCollection,
    IFontCollectionBase,
};
use spark_ui_base::media::{
    FontSimulations, FontStretch, FontStyle, FontWeight, GlyphTypeface, Typeface,
};
use spark_ui_base::platform::{IAssetLoader, IFontManagerImpl};
use spark_ui_base::utilities::{locale, Locale, UriRef};
use spark_ui_base::{LocatorExtensions, SparkLocator};
use spark_ui_controls::testing::{UnitTestApplication, UnitTestApplicationScope};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

const ASSETS_NAMESPACE: &str = "SparkUI.Vello.UnitTests.Assets";

const ARABIC_ALEF: i32 = 0x0627; // 'ا' — Arabic
const HEBREW_ALEF: i32 = 0x05D0; // 'א' — Hebrew
const CJK_ICHI: i32 = 0x4E00; // '一' — not covered by any loaded test font

#[test]
fn tier_a_returns_requested_family_when_it_covers_the_codepoint() {
    let _app = start_app();

    let collection = build_collection(&[
        "Inter-Regular.ttf",
        "NotoSans-Italic.ttf",
        "NotoSansArabic-Regular.ttf",
    ]);

    let matched = collection
        .try_match_character(
            ARABIC_ALEF,
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
            Some("Noto Sans Arabic"),
            None,
        )
        .expect("a match");

    assert_eq!("Noto Sans Arabic", family_of(&matched));
}

#[test]
fn tier_a_falls_through_when_requested_family_does_not_cover_codepoint() {
    // "Noto Mono" sorts alphabetically before "Noto Sans Arabic" so a non-coverage-checked
    // implementation that simply returned the requested family would yield Noto Mono.
    let _app = start_app();

    let collection = build_collection(&["NotoMono-Regular.ttf", "NotoSansArabic-Regular.ttf"]);

    let matched = collection
        .try_match_character(
            ARABIC_ALEF,
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
            Some("Noto Mono"),
            None,
        )
        .expect("a match");

    assert_eq!("Noto Sans Arabic", family_of(&matched));
}

#[test]
fn tier_b_subsequent_calls_return_the_same_family() {
    let _app = start_app();

    let collection = build_collection(&[
        "Inter-Regular.ttf",
        "NotoSansArabic-Regular.ttf",
        "NotoSansHebrew-Regular.ttf",
    ]);

    let first = collection
        .try_match_character(
            ARABIC_ALEF,
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
            None,
            Some(&locale!("ar-SA")),
        )
        .expect("a match");

    for i in 0..25 {
        let subsequent = collection
            .try_match_character(
                ARABIC_ALEF,
                FontStyle::Normal,
                FontWeight::Normal,
                FontStretch::Normal,
                None,
                Some(&locale!("ar-SA")),
            )
            .expect("a match");

        assert_eq!(family_of(&first), family_of(&subsequent), "{i}");
    }
}

#[test]
fn tier_c_skips_families_that_do_not_cover_the_codepoint() {
    let _app = start_app();

    let collection = build_collection(&[
        "NotoMono-Regular.ttf",       // Latin only
        "Inter-Regular.ttf",          // Latin only
        "NotoSansArabic-Regular.ttf", // covers ا
    ]);

    let matched = collection
        .try_match_character(
            ARABIC_ALEF,
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
            None,
            None,
        )
        .expect("a match");

    assert_eq!("Noto Sans Arabic", family_of(&matched));
}

#[test]
fn tier_c_picks_a_covering_family_even_when_no_culture_is_supplied() {
    let _app = start_app();

    let collection = build_collection(&[
        "Inter-Regular.ttf",
        "NotoSans-Italic.ttf",
        "NotoSansHebrew-Regular.ttf",
    ]);

    let matched = collection
        .try_match_character(
            HEBREW_ALEF,
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
            None,
            None,
        )
        .expect("a match");

    assert_eq!("Noto Sans Hebrew", family_of(&matched));
}

#[test]
fn tier_c_prefers_culture_matched_family_over_alphabetical_order() {
    let _app = start_app();

    // Both Hebrew and Arabic fonts are loaded but neither covers the requested codepoint;
    // the only family that does is "Noto Sans Arabic". Even if the algorithm did not
    // filter by coverage, the requested ar-SA culture should still resolve to it.
    let collection = build_collection(&[
        "NotoSansHebrew-Regular.ttf",
        "NotoSansArabic-Regular.ttf",
        "Inter-Regular.ttf",
    ]);

    let matched = collection
        .try_match_character(
            ARABIC_ALEF,
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
            None,
            Some(&locale!("ar-SA")),
        )
        .expect("a match");

    assert_eq!("Noto Sans Arabic", family_of(&matched));
}

#[test]
fn tier_d_platform_fallback_is_invoked_when_cache_sweep_has_no_covering_family() {
    let _app = start_app();

    let collection =
        RecordingFontCollection::new(UriRef::parse_absolute("fonts:tierD-positive").unwrap());
    load_fonts(&*collection, &["Inter-Regular.ttf"]);

    // The fallback resolves to a known typeface that is *also* registered in the cache
    // (so BuildTypefaceWithSynthesis succeeds against the returned glyph typeface).
    let inter_gt = collection
        .try_get_glyph_typeface(
            "Inter",
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
        )
        .expect("Inter");

    collection.set_platform_fallback_result(Some(inter_gt));

    let matched = collection
        .try_match_character(
            CJK_ICHI,
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
            None,
            Some(&locale!("ja-JP")),
        )
        .expect("a match");

    assert_eq!("Inter", family_of(&matched));
    assert_eq!(1, collection.platform_call_count());
}

#[test]
fn tier_d_platform_fallback_is_invoked_at_most_once_per_script_culture_pair() {
    let _app = start_app();

    let collection =
        RecordingFontCollection::new(UriRef::parse_absolute("fonts:tierD-cache").unwrap());
    load_fonts(&*collection, &["Inter-Regular.ttf"]);
    collection.set_platform_fallback_result(None); // negative platform answer

    for _ in 0..5 {
        collection.try_match_character(
            CJK_ICHI,
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
            None,
            Some(&locale!("ja-JP")),
        );
    }

    assert_eq!(1, collection.platform_call_count());
}

#[test]
fn tier_d_negative_platform_result_is_cached_per_script_culture() {
    let _app = start_app();

    let collection =
        RecordingFontCollection::new(UriRef::parse_absolute("fonts:tierD-negcache").unwrap());
    load_fonts(&*collection, &["Inter-Regular.ttf"]);
    collection.set_platform_fallback_result(None);

    collection.try_match_character(
        CJK_ICHI,
        FontStyle::Normal,
        FontWeight::Normal,
        FontStretch::Normal,
        None,
        Some(&locale!("ja-JP")),
    );

    collection.try_match_character(
        CJK_ICHI,
        FontStyle::Normal,
        FontWeight::Normal,
        FontStretch::Normal,
        None,
        Some(&locale!("ko-KR")),
    );

    collection.try_match_character(
        CJK_ICHI,
        FontStyle::Normal,
        FontWeight::Normal,
        FontStretch::Normal,
        None,
        Some(&locale!("ja-JP")),
    );

    // ja-JP: 1 call + cached. ko-KR: 1 call. ja-JP again: cached. Total 2.
    assert_eq!(2, collection.platform_call_count());
}

#[test]
fn returns_false_when_no_family_covers_and_platform_has_no_fallback() {
    let _app = start_app();

    let collection =
        RecordingFontCollection::new(UriRef::parse_absolute("fonts:no-match").unwrap());
    load_fonts(&*collection, &["Inter-Regular.ttf"]);
    collection.set_platform_fallback_result(None);

    assert!(collection
        .try_match_character(
            CJK_ICHI,
            FontStyle::Normal,
            FontWeight::Normal,
            FontStretch::Normal,
            None,
            None
        )
        .is_none());
}

#[test]
fn match_typeface_carries_the_requested_style_weight_and_stretch() {
    let _app = start_app();

    let collection = build_collection(&["Inter-Regular.ttf", "NotoSansArabic-Regular.ttf"]);

    let matched = collection
        .try_match_character(
            ARABIC_ALEF,
            FontStyle::Italic,
            FontWeight::Bold,
            FontStretch::Condensed,
            None,
            None,
        )
        .expect("a match");

    assert_eq!(FontStyle::Italic, matched.style());
    assert_eq!(FontWeight::Bold, matched.weight());
    assert_eq!(FontStretch::Condensed, matched.stretch());
}

// Regression for the "Normal CJK fallback renders bold" report, generalized across the whole
// FontCollectionKey. The (script, culture) bucket is key-agnostic, so once one face of a fallback
// family is resolved, a later request that differs in ANY axis (weight via Bold, style via
// Oblique) must still resolve its own face, not reuse the cached neighbour. Stretch travels the
// same path. The leak is order-dependent, so both orders are checked.
#[test]
fn fallback_resolves_the_requested_typeface_not_a_cached_neighbour() {
    for (first, second) in [
        (FontSimulations::Bold, FontSimulations::None), // weight: Bold then upright Normal (Sandbox order)
        (FontSimulations::None, FontSimulations::Bold), // weight: reverse
        (FontSimulations::Oblique, FontSimulations::None), // style: Italic then upright
        (FontSimulations::None, FontSimulations::Oblique), // style: reverse
    ] {
        let row = format!("({first:?}, {second:?})");

        let _app = start_app();

        const ALEPH: i32 = 0x05D0; // Hebrew — absent from any Latin primary, so it needs fallback.

        // One family ("Noto Sans Hebrew") exposed by the platform as several faces (Regular plus a
        // synthetic Bold and Oblique), modelling a .ttc whose styles/weights are separate faces. All
        // cover aleph (same underlying font).
        let faces: HashMap<FontSimulations, Rc<GlyphTypeface>> = HashMap::from([
            (
                FontSimulations::None,
                create_glyph_typeface(FontSimulations::None),
            ),
            (
                FontSimulations::Bold,
                create_glyph_typeface(FontSimulations::Bold),
            ),
            (
                FontSimulations::Oblique,
                create_glyph_typeface(FontSimulations::Oblique),
            ),
        ]);

        let collection =
            KeyedFallbackCollection::new(UriRef::parse_absolute("fonts:key").unwrap(), ALEPH);

        for face in faces.values() {
            collection.add_platform_face(face.clone());
        }

        let first_face = &faces[&first];
        let second_face = &faces[&second];
        let culture = locale!("he-IL");

        // First face: resolved via the platform (Tier D) and pins the bucket to the family.
        assert!(
            collection
                .try_match_character(
                    ALEPH,
                    first_face.style(),
                    first_face.weight(),
                    FontStretch::Normal,
                    None,
                    Some(&culture)
                )
                .is_some(),
            "{row}"
        );

        // Second face: same family, same bucket, different key. It must come back as its own key.
        assert!(
            collection
                .try_match_character(
                    ALEPH,
                    second_face.style(),
                    second_face.weight(),
                    FontStretch::Normal,
                    None,
                    Some(&culture)
                )
                .is_some(),
            "{row}"
        );

        let second_result = collection
            .try_get_glyph_typeface(
                second_face.family_name(),
                second_face.style(),
                second_face.weight(),
                FontStretch::Normal,
            )
            .unwrap_or_else(|| panic!("{row}"));
        assert_eq!(
            FontCollectionKey::from(&**second_face),
            FontCollectionKey::from(&*second_result),
            "{row}"
        );

        // The first face stays correct too.
        let first_result = collection
            .try_get_glyph_typeface(
                first_face.family_name(),
                first_face.style(),
                first_face.weight(),
                FontStretch::Normal,
            )
            .unwrap_or_else(|| panic!("{row}"));
        assert_eq!(
            FontCollectionKey::from(&**first_face),
            FontCollectionKey::from(&*first_result),
            "{row}"
        );
    }
}

// Regression for "中华人民共和国: the first glyph is Normal but 华人民共和国 stay bold". A codepoint
// the bucket family cannot cover (the Simplified-only 华 when the bucket is a JP font) skips Tier B
// and lands in the Tier C sweep, where only a neighbouring-key face cached by an earlier run is
// available. The exact-key upgrade must run in Tier C too. Modelled with Tamil, which is not
// locale-sensitive, so resolving with no culture skips Tier B and drives the request into Tier C.
#[test]
fn tier_c_sweep_resolves_the_requested_weight_not_a_cached_neighbour() {
    for (first, second) in [
        (FontSimulations::Bold, FontSimulations::None), // Sandbox order: Bold block above Normal one
        (FontSimulations::None, FontSimulations::Bold), // reverse
    ] {
        let row = format!("({first:?}, {second:?})");

        let _app = start_app();

        const TAMIL_KA: i32 = 0x0B95; // க — Tamil; not locale-sensitive, so culture=null skips Tier B.
        const TAMIL: &str = "SparkUI.Vello.UnitTests.Assets.NotoSansTamil-Regular.ttf";

        let faces: HashMap<FontSimulations, Rc<GlyphTypeface>> = HashMap::from([
            (
                FontSimulations::None,
                create_glyph_typeface_from(TAMIL, FontSimulations::None),
            ),
            (
                FontSimulations::Bold,
                create_glyph_typeface_from(TAMIL, FontSimulations::Bold),
            ),
        ]);

        assert_eq!(
            FontWeight::Normal,
            faces[&FontSimulations::None].weight(),
            "{row}"
        );
        assert_eq!(
            FontWeight::Bold,
            faces[&FontSimulations::Bold].weight(),
            "{row}"
        );

        let collection =
            KeyedFallbackCollection::new(UriRef::parse_absolute("fonts:tierc").unwrap(), TAMIL_KA);

        for face in faces.values() {
            collection.add_platform_face(face.clone());
        }

        let first_face = &faces[&first];
        let second_face = &faces[&second];

        // culture=null on a non-locale-sensitive script skips Tier B, so the second request lands in
        // the Tier C sweep, where only the first (neighbouring-key) face is cached.
        assert!(
            collection
                .try_match_character(
                    TAMIL_KA,
                    first_face.style(),
                    first_face.weight(),
                    FontStretch::Normal,
                    None,
                    None
                )
                .is_some(),
            "{row}"
        );
        assert!(
            collection
                .try_match_character(
                    TAMIL_KA,
                    second_face.style(),
                    second_face.weight(),
                    FontStretch::Normal,
                    None,
                    None
                )
                .is_some(),
            "{row}"
        );

        let second_result = collection
            .try_get_glyph_typeface(
                second_face.family_name(),
                second_face.style(),
                second_face.weight(),
                FontStretch::Normal,
            )
            .unwrap_or_else(|| panic!("{row}"));
        assert_eq!(
            FontCollectionKey::from(&**second_face),
            FontCollectionKey::from(&*second_result),
            "{row}"
        );
    }
}

fn start_app() -> UnitTestApplicationScope {
    UnitTestApplication::start(
        mock_platform_render_interface().with_font_manager_impl(Rc::new(FontManagerImpl::new())),
    )
}

fn build_collection(asset_file_names: &[&str]) -> Rc<TestFontCollection> {
    let collection = TestFontCollection::new(UriRef::parse_absolute("fonts:test").unwrap());
    load_fonts(&*collection, asset_file_names);
    collection
}

fn load_fonts(collection: &dyn IFontCollectionBase, asset_file_names: &[&str]) {
    let loader = SparkLocator::current().get_required_service::<dyn IAssetLoader>();

    for file_name in asset_file_names {
        let uri = UriRef::parse(&format!(
            "resm:{ASSETS_NAMESPACE}.{file_name}?assembly=spark-ui-vello"
        ))
        .unwrap();
        let mut stream = loader.open(&uri, None).expect("the font stream");
        assert!(
            FontCollectionBase::try_add_glyph_typeface_from_stream(collection, &mut *stream)
                .is_some(),
            "{file_name}"
        );
    }
}

// Builds a Noto Sans Hebrew glyph typeface at the requested simulations. None is the Regular
// face; Bold and Oblique report weight Bold / style Italic respectively while keeping the same
// family name and cmap, so the faces model one family at several keys.
fn create_glyph_typeface(simulations: FontSimulations) -> Rc<GlyphTypeface> {
    create_glyph_typeface_from(
        &format!("{ASSETS_NAMESPACE}.NotoSansHebrew-Regular.ttf"),
        simulations,
    )
}

fn create_glyph_typeface_from(
    resource_name: &str,
    simulations: FontSimulations,
) -> Rc<GlyphTypeface> {
    let loader = SparkLocator::current().get_required_service::<dyn IAssetLoader>();
    let font_manager_impl = SparkLocator::current().get_required_service::<dyn IFontManagerImpl>();

    let mut stream = loader
        .open(
            &UriRef::parse(&format!("resm:{resource_name}?assembly=spark-ui-vello")).unwrap(),
            None,
        )
        .expect("the font stream");

    let platform_typeface = font_manager_impl
        .try_create_glyph_typeface_from_stream(&mut *stream, simulations)
        .expect("the platform typeface");

    GlyphTypeface::try_create(platform_typeface, simulations).expect("the glyph typeface")
}

fn family_of(typeface: &Typeface) -> &str {
    // Fallback typefaces are returned with FontFamily.Name == "<collectionKey>#<familyName>".
    let name = typeface.font_family().name();

    match name.rfind('#') {
        Some(hash_index) => &name[hash_index + 1..],
        None => name,
    }
}

struct TestFontCollection {
    base: FontCollectionBase,
    key: url::Url,
}

impl TestFontCollection {
    fn new(key: url::Url) -> Rc<Self> {
        Rc::new(Self {
            base: FontCollectionBase::new(),
            key,
        })
    }
}

impl FontCollectionBaseImpl for TestFontCollection {
    fn base(this: &Self) -> &FontCollectionBase {
        &this.base
    }

    fn key(this: &Self) -> url::Url {
        this.key.clone()
    }
}

struct RecordingFontCollection {
    base: FontCollectionBase,
    key: url::Url,
    platform_call_count: Cell<i32>,
    platform_fallback_result: RefCell<Option<Rc<GlyphTypeface>>>,
}

impl RecordingFontCollection {
    fn new(key: url::Url) -> Rc<Self> {
        Rc::new(Self {
            base: FontCollectionBase::new(),
            key,
            platform_call_count: Cell::new(0),
            platform_fallback_result: RefCell::new(None),
        })
    }

    fn set_platform_fallback_result(&self, value: Option<Rc<GlyphTypeface>>) {
        *self.platform_fallback_result.borrow_mut() = value;
    }

    fn platform_call_count(&self) -> i32 {
        self.platform_call_count.get()
    }
}

impl FontCollectionBaseImpl for RecordingFontCollection {
    fn base(this: &Self) -> &FontCollectionBase {
        &this.base
    }

    fn key(this: &Self) -> url::Url {
        this.key.clone()
    }

    fn try_match_character_from_platform(
        this: &Self,
        _codepoint: i32,
        _key: FontCollectionKey,
        _family_name: Option<&str>,
        _culture: Option<&Locale>,
    ) -> Option<Rc<GlyphTypeface>> {
        this.platform_call_count
            .set(this.platform_call_count.get() + 1);

        this.platform_fallback_result.borrow().clone()
    }
}

// A platform-backed collection holding one fallback family at several keys (style/weight). Its
// single platform hook serves a face for an EXACT requested key only, modelling SystemFontCollection
// over a .ttc, so the key-honouring fallback path (including the exact-key upgrade, which reuses
// TryMatchCharacterFromPlatform) is exercised deterministically.
struct KeyedFallbackCollection {
    base: FontCollectionBase,
    key: url::Url,
    platform_faces: RefCell<HashMap<FontCollectionKey, Rc<GlyphTypeface>>>,
    covered_codepoint: i32,
}

impl KeyedFallbackCollection {
    fn new(key: url::Url, covered_codepoint: i32) -> Rc<Self> {
        Rc::new(Self {
            base: FontCollectionBase::new(),
            key,
            platform_faces: RefCell::new(HashMap::new()),
            covered_codepoint,
        })
    }

    fn add_platform_face(&self, face: Rc<GlyphTypeface>) {
        self.platform_faces
            .borrow_mut()
            .insert(FontCollectionKey::from(&*face), face);
    }
}

impl FontCollectionBaseImpl for KeyedFallbackCollection {
    fn base(this: &Self) -> &FontCollectionBase {
        &this.base
    }

    fn key(this: &Self) -> url::Url {
        this.key.clone()
    }

    fn try_match_character_from_platform(
        this: &Self,
        codepoint: i32,
        key: FontCollectionKey,
        _family_name: Option<&str>,
        _culture: Option<&Locale>,
    ) -> Option<Rc<GlyphTypeface>> {
        if codepoint != this.covered_codepoint {
            return None;
        }

        let face = this.platform_faces.borrow().get(&key).cloned()?;

        // Register the matched face, as SystemFontCollection does, so later tiers can find it.
        FontCollectionBase::try_add_glyph_typeface_by_name(
            this,
            face.family_name(),
            key,
            Some(face.clone()),
        );

        Some(face)
    }
}
