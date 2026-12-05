use super::{Shape, ShapeImpl};
use crate::ControlImpl;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::media::{EllipseGeometry, Geometry};
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, Rect, Ref, Size, SparkObjectImpl,
    StyledElementImpl, Visual, VisualImpl,
};

/// Represents an ellipse which fills its bounds.
#[repr(C)]
pub struct Ellipse {
    base: Shape,
}

spark_class!(Ellipse: Shape);
spark_ui_base::spark_class_info!(Ellipse { new: Ellipse::new });
spark_impl_classes!(Ellipse: StyledElementImpl, VisualImpl, InteractiveImpl, InputElementImpl, ControlImpl);

spark_ui_base::spark_impl_classes!(Ellipse: SparkObjectImpl);

impl ShapeImpl for Ellipse {
    fn create_defining_geometry(this: &Self) -> Option<Ref<Geometry>> {
        let rect = Rect::from_size(this.bounds().size()).deflate(this.stroke_thickness() / 2.0);
        Some(EllipseGeometry::with_rect(rect).upcast())
    }

    /// The ellipse geometry takes the rectangle the shape has now.
    fn update_defining_geometry(this: &Self, geometry: &Ref<Geometry>) -> bool {
        let Some(geometry) = geometry.cast::<EllipseGeometry>() else {
            return false;
        };
        geometry
            .set_rect(Rect::from_size(this.bounds().size()).deflate(this.stroke_thickness() / 2.0));
        true
    }
}

impl LayoutableImpl for Ellipse {
    fn measure_override(this: &Self, _available_size: Size) -> Size {
        Size::new(this.stroke_thickness(), this.stroke_thickness())
    }
}

impl Ellipse {
    fn static_constructor() {
        Shape::affects_geometry::<Ellipse>(&[
            Visual::bounds_property().as_property(),
            Shape::stroke_thickness_property().as_property(),
        ]);
    }

    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: Shape::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }
}
