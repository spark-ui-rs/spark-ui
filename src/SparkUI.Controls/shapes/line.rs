use super::{Shape, ShapeImpl};
use crate::ControlImpl;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::media::{Geometry, LineGeometry};
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, spark_property, Point, Ref, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty, VisualImpl,
};

/// Represents a straight line between two points.
#[repr(C)]
pub struct Line {
    base: Shape,
}

spark_class!(Line: Shape);
spark_ui_base::spark_class_info!(Line { new: Line::new });
spark_impl_classes!(
    Line: StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl
);

spark_ui_base::spark_impl_classes!(Line: SparkObjectImpl);

impl ShapeImpl for Line {
    fn create_defining_geometry(this: &Self) -> Option<Ref<Geometry>> {
        Some(LineGeometry::with_points(this.start_point(), this.end_point()).upcast())
    }

    /// The line geometry takes the two points the shape has now.
    fn update_defining_geometry(this: &Self, geometry: &Ref<Geometry>) -> bool {
        let Some(geometry) = geometry.cast::<LineGeometry>() else {
            return false;
        };
        geometry.set_start_point(this.start_point());
        geometry.set_end_point(this.end_point());
        true
    }
}

spark_ui_base::spark_properties! { impl Line {
    spark_property!(
        /// Defines the `StartPoint` property.
        pub fn start_point_property() -> StyledProperty<Point> {
            SparkProperty::register::<Line, _>("StartPoint", Point::default())
        }
    );

    spark_property!(
        /// Defines the `EndPoint` property.
        pub fn end_point_property() -> StyledProperty<Point> {
            SparkProperty::register::<Line, _>("EndPoint", Point::default())
        }
    );
} }

impl Line {
    fn static_constructor() {
        Shape::stroke_thickness_property().override_default_value::<Line>(1.0);
        Shape::affects_geometry::<Line>(&[
            Self::start_point_property().as_property(),
            Self::end_point_property().as_property(),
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

    /// The point at which the line starts.
    pub fn start_point(&self) -> Point {
        self.get_value(Self::start_point_property())
    }

    pub fn set_start_point(&self, value: Point) {
        self.set_value(Self::start_point_property(), value)
    }

    /// The point at which the line ends.
    pub fn end_point(&self) -> Point {
        self.get_value(Self::end_point_property())
    }

    pub fn set_end_point(&self, value: Point) {
        self.set_value(Self::end_point_property(), value)
    }
}
