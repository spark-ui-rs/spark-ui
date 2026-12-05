//! Port of upstream's `Media/ImageBrushTests.cs`.
//!
//! Only the tests whose sources are drawn here are ported. The tests that
//! load a bitmap are not: its image is not distributed with this repository.

use crate::test_base::TestBase;
use spark_ui_base::media::{
    Brushes, DrawingBrush, DrawingImage, GeometryDrawing, ImageBrush, RectangleGeometry,
    RotateTransform, TranslateTransform,
};
use spark_ui_base::{Rect, RelativePoint, RelativeUnit, Thickness};
use spark_ui_controls::shapes::Rectangle;
use spark_ui_controls::{Decorator, Image};

fn base() -> TestBase {
    TestBase::new(r"Media\ImageBrush")
}

#[test]
fn image_brush_null_source() {
    let t = base();
    let target = Decorator::new();
    target.set_width(200.0);
    target.set_height(200.0);
    let child = Rectangle::new();
    child.set_margin(Thickness::uniform(8.0));
    child.set_fill(Some(ImageBrush::new().into()));
    target.set_child(child);

    t.render_to_file(&target, "ImageBrush_NullSource");
    t.compare_images("ImageBrush_NullSource");
}

#[test]
fn image_brush_should_render_with_transform() {
    let t = base();
    let image = Image::new();
    image.set_width(200.0);
    image.set_height(200.0);
    let source = DrawingImage::new();
    let drawing = GeometryDrawing::new();
    let brush = DrawingBrush::new();
    let transform = TranslateTransform::new();
    transform.set_x(10.0);
    transform.set_y(10.0);
    brush.set_transform(Some(transform.into()));
    let brush_drawing = GeometryDrawing::new();
    brush_drawing.set_brush(Some(Brushes::medium_blue()));
    let geometry = RectangleGeometry::new();
    geometry.set_rect(Rect::new(0.0, 0.0, 48.0, 48.0));
    brush_drawing.set_geometry(geometry);
    brush.set_drawing(brush_drawing);
    drawing.set_brush(Some(brush.into()));
    let geometry = RectangleGeometry::new();
    geometry.set_rect(Rect::new(0.0, 0.0, 48.0, 48.0));
    drawing.set_geometry(geometry);
    source.set_drawing(drawing);
    image.set_source(Some(source.into()));

    t.render_to_file(&image, "ImageBrush_Should_Render_With_Transform");

    t.compare_images("ImageBrush_Should_Render_With_Transform");
}

#[test]
fn image_brush_should_render_with_transform_origin() {
    let t = base();
    let image = Image::new();
    image.set_width(200.0);
    image.set_height(200.0);
    let source = DrawingImage::new();
    let drawing = GeometryDrawing::new();
    let brush = DrawingBrush::new();
    brush.set_transform(Some(RotateTransform::with_angle(45.0).into()));
    brush.set_transform_origin(RelativePoint::new(0.5, 0.5, RelativeUnit::Relative));
    let brush_drawing = GeometryDrawing::new();
    brush_drawing.set_brush(Some(Brushes::medium_blue()));
    let geometry = RectangleGeometry::new();
    geometry.set_rect(Rect::new(0.0, 0.0, 48.0, 48.0));
    brush_drawing.set_geometry(geometry);
    brush.set_drawing(brush_drawing);
    drawing.set_brush(Some(brush.into()));
    let geometry = RectangleGeometry::new();
    geometry.set_rect(Rect::new(0.0, 0.0, 48.0, 48.0));
    drawing.set_geometry(geometry);
    source.set_drawing(drawing);
    image.set_source(Some(source.into()));

    t.render_to_file(&image, "ImageBrush_Should_Render_With_TransformOrigin");

    t.compare_images("ImageBrush_Should_Render_With_TransformOrigin");
}
