//! Port of upstream's `Controls/ImageTests.cs`.
//!
//! Upstream's class loads its bitmap in its constructor from the
//! directory of the expected images; `ImageTests::new` does the same.

use crate::test_base::TestBase;
use spark_ui_base::media::imaging::Bitmap;
use spark_ui_base::media::{EdgeMode, IImage, RenderOptions, RotateTransform, Stretch};
use spark_ui_base::Thickness;
use spark_ui_controls::{Decorator, Image};
use std::rc::Rc;

struct ImageTests {
    base: TestBase,
    bitmap2: Rc<Bitmap>,
}

impl ImageTests {
    fn new() -> ImageTests {
        let base = TestBase::new(r"Controls\Image");
        let bitmap2 = Rc::new(
            Bitmap::from_file(
                base.expected_path()
                    .join("test2.png")
                    .to_str()
                    .expect("the path is text"),
            )
            .expect("the bitmap is loaded"),
        );
        ImageTests { base, bitmap2 }
    }

    fn bitmap2(&self) -> Rc<dyn IImage> {
        self.bitmap2.clone()
    }
}

#[test]
fn image_rotated_edge_mode_unspecified() {
    let t = ImageTests::new();
    let target = Decorator::new();
    target.set_padding(Thickness::symmetric(32.0, 32.0));
    target.set_width(200.0);
    target.set_height(200.0);
    let image = Image::new();
    image.set_source(Some(t.bitmap2()));
    image.set_stretch(Stretch::Uniform);
    image.set_render_transform(Some(RotateTransform::with_angle(30.0).into()));
    target.set_child(image);
    RenderOptions::set_edge_mode(&target, EdgeMode::Unspecified);

    t.base
        .render_to_file(&target, "Image_Rotated_EdgeMode_Unspecified");
    t.base.compare_images("Image_Rotated_EdgeMode_Unspecified");
}

#[test]
fn image_rotated_edge_mode_antialias() {
    let t = ImageTests::new();
    let target = Decorator::new();
    target.set_padding(Thickness::symmetric(32.0, 32.0));
    target.set_width(200.0);
    target.set_height(200.0);
    let image = Image::new();
    image.set_source(Some(t.bitmap2()));
    image.set_stretch(Stretch::Uniform);
    image.set_render_transform(Some(RotateTransform::with_angle(30.0).into()));
    target.set_child(image);
    RenderOptions::set_edge_mode(&target, EdgeMode::Antialias);

    t.base
        .render_to_file(&target, "Image_Rotated_EdgeMode_Antialias");
    t.base.compare_images("Image_Rotated_EdgeMode_Antialias");
}

#[test]
fn image_rotated_edge_mode_aliased() {
    let t = ImageTests::new();
    let target = Decorator::new();
    target.set_padding(Thickness::symmetric(32.0, 32.0));
    target.set_width(200.0);
    target.set_height(200.0);
    let image = Image::new();
    image.set_source(Some(t.bitmap2()));
    image.set_stretch(Stretch::Uniform);
    image.set_render_transform(Some(RotateTransform::with_angle(30.0).into()));
    target.set_child(image);
    RenderOptions::set_edge_mode(&target, EdgeMode::Aliased);

    t.base
        .render_to_file(&target, "Image_Rotated_EdgeMode_Aliased");
    t.base.compare_images("Image_Rotated_EdgeMode_Aliased");
}
