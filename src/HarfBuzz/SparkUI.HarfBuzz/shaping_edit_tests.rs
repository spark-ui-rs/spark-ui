//! An edited text shaped from the shaping of the text before (`TextShaper::shape_edited_text`,
//! step 7 of docs/porting/text-layout-performance.md) has the glyphs a shaping of the whole text
//! gives: random edits of random paragraphs, in a static and a variable font, each compared with
//! a shaping from nothing, and each shaped from the edit before so that the flags an edit records
//! are checked by the next one.

use crate::HarfBuzzTextShaper;
use spark_ui_base::media::fonts::testing::TestPlatformTypeface;
use spark_ui_base::media::text_formatting::{
    GlyphInfo, ShapedBuffer, TextShaper, TextShaperOptions,
};
use spark_ui_base::media::{FontSimulations, GlyphTypeface};
use spark_ui_base::utilities::ReadOnlyMemory;
use spark_ui_controls::testing::{TestServices, UnitTestApplication, UnitTestApplicationScope};
use std::rc::Rc;

const INTER: &[u8] = include_bytes!("../../SparkUI.Base/test_assets/fonts/Inter-Regular.ttf");
const INTER_VARIABLE: &[u8] =
    include_bytes!("../../SparkUI.Base/test_assets/fonts/InterVariable.ttf");

/// Words with kerning pairs, contextual forms, digits, punctuation and a combining mark.
const WORDS: &[&str] = &[
    "office",
    "efficient",
    "AVATAR",
    "Today",
    "Wave",
    "flow",
    "first",
    "1234",
    "00042",
    "->",
    "<=",
    "e\u{301}t\u{e9}",
    "Ta",
    "Yo",
    "LT",
    "fjord",
    "(quoted)",
    "x",
    "tt",
    "\u{2014}",
    "1/2",
    "A.V.",
    "WAVE",
    "Kerning",
    "office->",
];

fn start() -> UnitTestApplicationScope {
    let shaper = Rc::new(HarfBuzzTextShaper::new());
    UnitTestApplication::start(
        TestServices::mock_threading_interface().with_text_shaper_impl(shaper),
    )
}

fn options(font: &[u8], size: f64) -> TextShaperOptions {
    let platform_typeface = TestPlatformTypeface::from_bytes(font.to_vec(), FontSimulations::None)
        .expect("the font loads");
    let typeface = GlyphTypeface::new(platform_typeface, FontSimulations::None)
        .expect("the font has its tables");
    TextShaperOptions::with_all(typeface, size, 0, None, 0.0, 0.0, None)
}

fn utf16(text: &str) -> ReadOnlyMemory<u16> {
    ReadOnlyMemory::from_vec(text.encode_utf16().collect())
}

/// A small deterministic generator (the tests need no randomness from the system).
struct Xorshift(u64);

impl Xorshift {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below.max(1) as u64) as usize
    }
}

fn paragraph(random: &mut Xorshift, words: usize) -> Vec<String> {
    (0..words)
        .map(|_| WORDS[random.next(WORDS.len())].to_string())
        .collect()
}

/// One random edit of the words: a word replaced, inserted or removed, a word changed inside, or
/// a word added at the end (a message that grows).
fn edit(random: &mut Xorshift, words: &mut Vec<String>) {
    let at = random.next(words.len());
    match random.next(5) {
        0 => words[at] = WORDS[random.next(WORDS.len())].to_string(),
        1 => words.insert(at, WORDS[random.next(WORDS.len())].to_string()),
        2 if words.len() > 60 => {
            words.remove(at);
        }
        3 => {
            let word = &mut words[at];
            let cut = word
                .char_indices()
                .map(|(index, _)| index)
                .nth(random.next(word.chars().count()))
                .unwrap_or(0);
            word.insert_str(cut, WORDS[random.next(WORDS.len())]);
        }
        _ => words.push(WORDS[random.next(WORDS.len())].to_string()),
    }
}

fn glyphs(buffer: &ShapedBuffer) -> Vec<GlyphInfo> {
    buffer.glyph_infos().to_vec()
}

#[test]
fn an_edited_text_is_shaped_as_the_whole_text_is() {
    let _app = start();
    let shaper = TextShaper::current();
    let mut random = Xorshift(0x9E37_79B9_7F4A_7C15);
    for (font, size) in [(INTER, 16.0), (INTER_VARIABLE, 13.5)] {
        let options = options(font, size);
        for case in 0..40 {
            let count = 60 + random.next(80);
            let mut words = paragraph(&mut random, count);
            let mut previous = shaper.shape_text(
                &utf16(&words.join(" ")),
                &options.clone().with_concat_flags(true),
            );
            for step in 0..8 {
                edit(&mut random, &mut words);
                let text = utf16(&words.join(" "));
                let whole = shaper.shape_text(&text, &options);
                previous = match shaper.shape_edited_text(&previous, &text, &options) {
                    Some(edited) => {
                        assert_eq!(
                            glyphs(&edited),
                            glyphs(&whole),
                            "case {case}, step {step}: {}",
                            words.join(" ")
                        );
                        edited
                    }
                    None => shaper.shape_text(&text, &options.clone().with_concat_flags(true)),
                };
            }
        }
    }
}

#[test]
fn nothing_is_kept_for_an_edit_at_the_start_or_without_flags() {
    let _app = start();
    let shaper = TextShaper::current();
    let options = options(INTER, 16.0);
    let old = "Today the office was efficient. ".repeat(12);
    let without_flags = shaper.shape_text(&utf16(&old), &options);
    assert!(shaper
        .shape_edited_text(&without_flags, &utf16(&format!("{old}!")), &options)
        .is_none());
    let with_flags = shaper.shape_text(&utf16(&old), &options.clone().with_concat_flags(true));
    assert!(shaper
        .shape_edited_text(&with_flags, &utf16(&format!("A{old}")), &options)
        .is_none());
}
