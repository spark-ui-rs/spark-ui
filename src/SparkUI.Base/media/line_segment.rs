use crate::media::{PathSegment, PathSegmentImpl};
use crate::platform::IGeometryContext;
use crate::{
    instantiate, spark_class, spark_impl_classes, spark_property, Point, Ref, SparkObjectImpl,
    SparkProperty, StyledProperty,
};

/// A line segment of a path figure.
#[repr(C)]
pub struct LineSegment {
    base: PathSegment,
}

spark_class!(LineSegment: PathSegment);
crate::spark_class_info!(LineSegment {
    new: LineSegment::new
});
spark_impl_classes!(LineSegment: SparkObjectImpl);

impl PathSegmentImpl for LineSegment {
    fn apply_to(this: &Self, ctx: &mut dyn IGeometryContext) {
        ctx.line_to(this.point(), this.is_stroked());
    }

    fn to_string(this: &Self) -> String {
        format!("L {}", this.point())
    }
}

crate::spark_properties! { impl LineSegment {
    spark_property!(pub fn point_property() -> StyledProperty<Point> {
        SparkProperty::register::<LineSegment, _>("Point", Point::default())
    });
} }

impl LineSegment {
    /// Creates the class data.
    pub fn construct() -> Self {
        Self {
            base: PathSegment::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// The end point of the line.
    pub fn point(&self) -> Point {
        self.get_value(Self::point_property())
    }

    pub fn set_point(&self, value: Point) {
        self.set_value(Self::point_property(), value)
    }
}
