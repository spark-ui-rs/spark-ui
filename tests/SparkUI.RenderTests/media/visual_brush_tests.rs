//! Port of upstream's `Media/VisualBrushTests.cs`.
//!
//! Only the tests whose visuals are built here are ported. The tests that
//! load a bitmap are not: its image is not distributed with this repository.
//!
//! `VisualBrush_Grip_144_Dpi` passes `gpuAllowedError: 0.05` upstream,
//! which concerns upstream's Mesa GL outputs; the port does not render
//! them and the argument is dropped.

use crate::test_base::TestBase;
use spark_ui_base::layout::HorizontalAlignment;
use spark_ui_base::media::{Brushes, Stretch, TileMode, VisualBrush};
use spark_ui_base::{RelativeRect, RelativeUnit, Thickness};
use spark_ui_controls::shapes::Rectangle;
use spark_ui_controls::{
    Border, Canvas, ColumnDefinitions, Decorator, Grid, Panel, RowDefinitions,
};

fn base() -> TestBase {
    TestBase::new(r"Media\VisualBrush")
}

#[test]
fn visual_brush_in_tree_visual() {
    let t = base();
    let target = Decorator::new();
    target.set_padding(Thickness::uniform(8.0));
    target.set_width(200.0);
    target.set_height(200.0);
    let grid = Grid::new();
    grid.set_row_definitions(RowDefinitions::parse("Auto,*").unwrap());
    let source = Border::new();
    source.set_background(Some(Brushes::yellow()));
    source.set_horizontal_alignment(HorizontalAlignment::Left);
    let panel = Panel::new();
    panel.set_height(10.0);
    panel.set_width(50.0);
    source.set_child(panel);
    grid.children().add(&source);
    let border = Border::new();
    let background = VisualBrush::new();
    background.set_stretch(Stretch::Uniform);
    background.set_visual(&source);
    border.set_background(Some(background.into()));
    Grid::set_row(&border, 1);
    grid.children().add(border);
    target.set_child(grid);

    t.render_to_file(&target, "VisualBrush_InTree_Visual");
    t.compare_images("VisualBrush_InTree_Visual");
}

#[test]
fn visual_brush_grip_96_dpi() {
    let t = base();
    let target = Border::new();
    target.set_width(100.0);
    target.set_height(10.0);
    let background = VisualBrush::new();
    background.set_source_rect(RelativeRect::new(
        0.0,
        0.0,
        4.0,
        5.0,
        RelativeUnit::Absolute,
    ));
    background.set_destination_rect(RelativeRect::new(
        0.0,
        0.0,
        4.0,
        5.0,
        RelativeUnit::Absolute,
    ));
    background.set_tile_mode(TileMode::Tile);
    background.set_stretch(Stretch::UniformToFill);
    let canvas = Canvas::new();
    canvas.set_width(4.0);
    canvas.set_height(5.0);
    canvas.set_background(Some(Brushes::white_smoke()));
    let rectangle = Rectangle::new();
    rectangle.set_width(1.0);
    rectangle.set_height(1.0);
    rectangle.set_fill(Some(Brushes::red()));
    Canvas::set_left(&rectangle, 2.0);
    canvas.children().add(rectangle);
    let rectangle = Rectangle::new();
    rectangle.set_width(1.0);
    rectangle.set_height(1.0);
    rectangle.set_fill(Some(Brushes::red()));
    Canvas::set_top(&rectangle, 2.0);
    canvas.children().add(rectangle);
    let rectangle = Rectangle::new();
    rectangle.set_width(1.0);
    rectangle.set_height(1.0);
    rectangle.set_fill(Some(Brushes::red()));
    Canvas::set_left(&rectangle, 2.0);
    Canvas::set_top(&rectangle, 4.0);
    canvas.children().add(rectangle);
    background.set_visual(canvas);
    target.set_background(Some(background.into()));

    t.render_to_file(&target, "VisualBrush_Grip_96_Dpi");
    t.compare_images("VisualBrush_Grip_96_Dpi");
}

#[test]
fn visual_brush_grip_144_dpi() {
    let t = base();
    let target = Border::new();
    target.set_width(100.0);
    target.set_height(7.5);
    let background = VisualBrush::new();
    background.set_source_rect(RelativeRect::new(
        0.0,
        0.0,
        4.0,
        5.0,
        RelativeUnit::Absolute,
    ));
    background.set_destination_rect(RelativeRect::new(
        0.0,
        0.0,
        4.0,
        5.0,
        RelativeUnit::Absolute,
    ));
    background.set_tile_mode(TileMode::Tile);
    background.set_stretch(Stretch::UniformToFill);
    let canvas = Canvas::new();
    canvas.set_width(4.0);
    canvas.set_height(5.0);
    canvas.set_background(Some(Brushes::white_smoke()));
    let rectangle = Rectangle::new();
    rectangle.set_width(1.0);
    rectangle.set_height(1.0);
    rectangle.set_fill(Some(Brushes::red()));
    Canvas::set_left(&rectangle, 2.0);
    canvas.children().add(rectangle);
    let rectangle = Rectangle::new();
    rectangle.set_width(1.0);
    rectangle.set_height(1.0);
    rectangle.set_fill(Some(Brushes::red()));
    Canvas::set_top(&rectangle, 2.0);
    canvas.children().add(rectangle);
    let rectangle = Rectangle::new();
    rectangle.set_width(1.0);
    rectangle.set_height(1.0);
    rectangle.set_fill(Some(Brushes::red()));
    Canvas::set_left(&rectangle, 2.0);
    Canvas::set_top(&rectangle, 4.0);
    canvas.children().add(rectangle);
    background.set_visual(canvas);
    target.set_background(Some(background.into()));

    t.render_to_file_with_dpi(&target, "VisualBrush_Grip_144_Dpi", 144.0);
    t.compare_images("VisualBrush_Grip_144_Dpi");
}

#[test]
fn visual_brush_grip_192_dpi() {
    let t = base();
    let target = Border::new();
    target.set_width(100.0);
    target.set_height(10.0);
    let background = VisualBrush::new();
    background.set_source_rect(RelativeRect::new(
        0.0,
        0.0,
        4.0,
        5.0,
        RelativeUnit::Absolute,
    ));
    background.set_destination_rect(RelativeRect::new(
        0.0,
        0.0,
        4.0,
        5.0,
        RelativeUnit::Absolute,
    ));
    background.set_tile_mode(TileMode::Tile);
    background.set_stretch(Stretch::UniformToFill);
    let canvas = Canvas::new();
    canvas.set_width(4.0);
    canvas.set_height(5.0);
    canvas.set_background(Some(Brushes::white_smoke()));
    let rectangle = Rectangle::new();
    rectangle.set_width(1.0);
    rectangle.set_height(1.0);
    rectangle.set_fill(Some(Brushes::red()));
    Canvas::set_left(&rectangle, 2.0);
    canvas.children().add(rectangle);
    let rectangle = Rectangle::new();
    rectangle.set_width(1.0);
    rectangle.set_height(1.0);
    rectangle.set_fill(Some(Brushes::red()));
    Canvas::set_top(&rectangle, 2.0);
    canvas.children().add(rectangle);
    let rectangle = Rectangle::new();
    rectangle.set_width(1.0);
    rectangle.set_height(1.0);
    rectangle.set_fill(Some(Brushes::red()));
    Canvas::set_left(&rectangle, 2.0);
    Canvas::set_top(&rectangle, 4.0);
    canvas.children().add(rectangle);
    background.set_visual(canvas);
    target.set_background(Some(background.into()));

    t.render_to_file_with_dpi(&target, "VisualBrush_Grip_192_Dpi", 192.0);
    t.compare_images("VisualBrush_Grip_192_Dpi");
}

#[test]
fn visual_brush_checkerboard_96_dpi() {
    let t = base();
    let target = Border::new();
    target.set_width(200.0);
    target.set_height(200.0);
    let background = VisualBrush::new();
    background.set_destination_rect(RelativeRect::new(
        0.0,
        0.0,
        16.0,
        16.0,
        RelativeUnit::Absolute,
    ));
    background.set_tile_mode(TileMode::Tile);
    let canvas = Canvas::new();
    canvas.set_width(16.0);
    canvas.set_height(16.0);
    canvas.set_background(Some(Brushes::red()));
    let rectangle = Rectangle::new();
    rectangle.set_width(8.0);
    rectangle.set_height(8.0);
    rectangle.set_fill(Some(Brushes::green()));
    canvas.children().add(rectangle);
    let rectangle = Rectangle::new();
    rectangle.set_width(8.0);
    rectangle.set_height(8.0);
    rectangle.set_fill(Some(Brushes::green()));
    Canvas::set_left(&rectangle, 8.0);
    Canvas::set_top(&rectangle, 8.0);
    canvas.children().add(rectangle);
    background.set_visual(canvas);
    target.set_background(Some(background.into()));

    t.render_to_file(&target, "VisualBrush_Checkerboard_96_Dpi");
    t.compare_images("VisualBrush_Checkerboard_96_Dpi");
}

#[test]
fn visual_brush_checkerboard_144_dpi() {
    let t = base();
    let target = Border::new();
    target.set_width(200.0);
    target.set_height(200.0);
    let background = VisualBrush::new();
    background.set_destination_rect(RelativeRect::new(
        0.0,
        0.0,
        16.0,
        16.0,
        RelativeUnit::Absolute,
    ));
    background.set_tile_mode(TileMode::Tile);
    let canvas = Canvas::new();
    canvas.set_width(16.0);
    canvas.set_height(16.0);
    canvas.set_background(Some(Brushes::red()));
    let rectangle = Rectangle::new();
    rectangle.set_width(8.0);
    rectangle.set_height(8.0);
    rectangle.set_fill(Some(Brushes::green()));
    canvas.children().add(rectangle);
    let rectangle = Rectangle::new();
    rectangle.set_width(8.0);
    rectangle.set_height(8.0);
    rectangle.set_fill(Some(Brushes::green()));
    Canvas::set_left(&rectangle, 8.0);
    Canvas::set_top(&rectangle, 8.0);
    canvas.children().add(rectangle);
    background.set_visual(canvas);
    target.set_background(Some(background.into()));

    t.render_to_file_with_dpi(&target, "VisualBrush_Checkerboard_144_Dpi", 144.0);
    t.compare_images("VisualBrush_Checkerboard_144_Dpi");
}

#[test]
fn visual_brush_checkerboard_192_dpi() {
    let t = base();
    let target = Border::new();
    target.set_width(200.0);
    target.set_height(200.0);
    let background = VisualBrush::new();
    background.set_destination_rect(RelativeRect::new(
        0.0,
        0.0,
        16.0,
        16.0,
        RelativeUnit::Absolute,
    ));
    background.set_tile_mode(TileMode::Tile);
    let canvas = Canvas::new();
    canvas.set_width(16.0);
    canvas.set_height(16.0);
    canvas.set_background(Some(Brushes::red()));
    let rectangle = Rectangle::new();
    rectangle.set_width(8.0);
    rectangle.set_height(8.0);
    rectangle.set_fill(Some(Brushes::green()));
    canvas.children().add(rectangle);
    let rectangle = Rectangle::new();
    rectangle.set_width(8.0);
    rectangle.set_height(8.0);
    rectangle.set_fill(Some(Brushes::green()));
    Canvas::set_left(&rectangle, 8.0);
    Canvas::set_top(&rectangle, 8.0);
    canvas.children().add(rectangle);
    background.set_visual(canvas);
    target.set_background(Some(background.into()));

    t.render_to_file_with_dpi(&target, "VisualBrush_Checkerboard_192_Dpi", 192.0);
    t.compare_images("VisualBrush_Checkerboard_192_Dpi");
}

#[test]
fn visual_brush_should_be_usable_as_opacity_mask() {
    let t = base();
    let target = Border::new();
    target.set_padding(Thickness::uniform(8.0));
    target.set_width(920.0);
    target.set_height(920.0);
    target.set_background(Some(Brushes::magenta()));
    let opacity_mask = VisualBrush::new();
    opacity_mask.set_stretch(Stretch::Fill);
    opacity_mask.set_tile_mode(TileMode::None);

    let visual = Border::new();
    visual.set_width(200.0);
    visual.set_height(200.0);
    visual.set_padding(Thickness::uniform(20.0));
    let grid = Grid::new();

    grid.set_column_definitions(ColumnDefinitions::parse("*,*,*").unwrap());
    grid.set_row_definitions(RowDefinitions::parse("*,*,*").unwrap());
    let border = Border::new();
    border.set_background(Some(Brushes::aqua()));
    grid.children().add(border);
    let border = Border::new();
    Grid::set_column(&border, 1);
    Grid::set_row(&border, 2);
    border.set_background(Some(Brushes::aqua()));
    grid.children().add(border);
    let border = Border::new();
    Grid::set_column(&border, 3);
    border.set_background(Some(Brushes::aqua()));
    grid.children().add(border);
    visual.set_child(grid);
    opacity_mask.set_visual(visual);
    target.set_opacity_mask(Some(opacity_mask.into()));

    t.render_to_file(&target, "VisualBrush_Should_Be_Usable_As_Opacity_Mask");
    t.compare_images("VisualBrush_Should_Be_Usable_As_Opacity_Mask");
}
