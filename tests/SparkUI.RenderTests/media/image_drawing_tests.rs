//! Port of upstream's `Media/ImageDrawingTests.cs`.
//!
//! Only the test whose drawing is built here is ported. The tests that load
//! a bitmap are not: its image is not distributed with this repository.

use crate::test_base::TestBase;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::media::{
    BoxShadows, Brushes, Colors, DrawingBrush, DrawingCollection, DrawingContext, DrawingGroup,
    GeometryDrawing, IBrush, RectangleGeometry, SolidColorBrush, TileMode, TranslateTransform,
};
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Matrix, Rect, Ref, RelativeRect, RelativeUnit,
    SparkObjectImpl, StyledElementImpl, VisualImpl,
};
use spark_ui_controls::{Border, Control, ControlImpl};
use std::rc::Rc;

fn base() -> TestBase {
    TestBase::new(r"Media\ImageDrawing")
}

#[test]
fn should_render_drawing_brush_transform() {
    let t = base();
    let target = Border::new();
    target.set_width(400.0);
    target.set_height(400.0);
    target.set_child(DrawingBrushTransformTest::new());

    t.render_to_file(&target, "Should_Render_DrawingBrushTransform");
    t.compare_images("Should_Render_DrawingBrushTransform");
}

#[repr(C)]
pub struct DrawingBrushTransformTest {
    base: Control,
    brush: Rc<dyn IBrush>,
}

spark_class!(DrawingBrushTransformTest: Control);
spark_impl_classes!(
    DrawingBrushTransformTest: SparkObjectImpl,
    StyledElementImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl
);

impl DrawingBrushTransformTest {
    pub fn new() -> Ref<Self> {
        let brush = DrawingBrush::new();
        brush.set_tile_mode(TileMode::None);
        brush.set_source_rect(RelativeRect::new(
            0.0,
            0.0,
            1.0,
            1.0,
            RelativeUnit::Relative,
        ));
        brush.set_destination_rect(RelativeRect::new(
            0.0,
            0.0,
            50.0,
            50.0,
            RelativeUnit::Absolute,
        ));
        brush.set_transform(Some(TranslateTransform::with_offset(150.0, 150.0).into()));
        let group = DrawingGroup::new();
        let children = DrawingCollection::new();
        let drawing = GeometryDrawing::new();
        drawing.set_brush(Some(Brushes::crimson()));
        drawing.set_geometry(RectangleGeometry::with_rect(Rect::new(
            0.0, 0.0, 100.0, 100.0,
        )));
        children.add(drawing.upcast());
        let drawing = GeometryDrawing::new();
        drawing.set_brush(Some(Brushes::blue()));
        drawing.set_geometry(RectangleGeometry::with_rect(Rect::new(
            20.0, 20.0, 60.0, 60.0,
        )));
        children.add(drawing.upcast());
        group.set_children(children);
        brush.set_drawing(group);

        instantiate(Self {
            base: Control::construct(),
            brush: brush.into(),
        })
    }
}

impl VisualImpl for DrawingBrushTransformTest {
    fn render(this: &Self, drawing_context: &mut DrawingContext) {
        let pop = drawing_context.push_transform(Matrix::create_translation(100.0, 100.0));
        let rc = Rect::new(0.0, 0.0, 200.0, 200.0);
        let dim_gray: Rc<dyn IBrush> = SolidColorBrush::with_color(Colors::DIM_GRAY).into();
        drawing_context.draw_rectangle(Some(&dim_gray), None, rc, 0.0, 0.0, &BoxShadows::default());
        drawing_context.draw_rectangle(
            Some(&this.brush),
            None,
            rc,
            0.0,
            0.0,
            &BoxShadows::default(),
        );

        drawing_context.pop(pop);
    }
}
