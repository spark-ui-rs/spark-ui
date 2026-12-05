use super::{Shape, ShapeImpl};
use crate::ControlImpl;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::media::{Geometry, RectangleGeometry};
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, spark_property, Rect, Ref, Size, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty, Visual, VisualImpl,
};

/// Represents a rectangle with optional rounded corners.
#[repr(C)]
pub struct Rectangle {
    base: Shape,
}

spark_class!(Rectangle: Shape);
spark_ui_base::spark_class_info!(Rectangle {
    new: Rectangle::new
});
spark_impl_classes!(Rectangle: StyledElementImpl, VisualImpl, InteractiveImpl, InputElementImpl, ControlImpl);

spark_ui_base::spark_impl_classes!(Rectangle: SparkObjectImpl);

impl ShapeImpl for Rectangle {
    fn create_defining_geometry(this: &Self) -> Option<Ref<Geometry>> {
        let rect = Rect::from_size(this.bounds().size()).deflate(this.stroke_thickness() / 2.0);

        Some(
            RectangleGeometry::with_rect_and_radii(rect, this.radius_x(), this.radius_y()).upcast(),
        )
    }

    /// The rectangle geometry takes the rectangle and the radii the shape has now.
    fn update_defining_geometry(this: &Self, geometry: &Ref<Geometry>) -> bool {
        let Some(geometry) = geometry.cast::<RectangleGeometry>() else {
            return false;
        };
        geometry
            .set_rect(Rect::from_size(this.bounds().size()).deflate(this.stroke_thickness() / 2.0));
        geometry.set_radius_x(this.radius_x());
        geometry.set_radius_y(this.radius_y());
        true
    }
}

impl LayoutableImpl for Rectangle {
    fn measure_override(this: &Self, _available_size: Size) -> Size {
        Size::new(this.stroke_thickness(), this.stroke_thickness())
    }
}

spark_ui_base::spark_properties! { impl Rectangle {
    spark_property!(
        /// Defines the `RadiusX` property.
        pub fn radius_x_property() -> StyledProperty<f64> {
            SparkProperty::register::<Rectangle, _>("RadiusX", 0.0)
        }
    );

    spark_property!(
        /// Defines the `RadiusY` property.
        pub fn radius_y_property() -> StyledProperty<f64> {
            SparkProperty::register::<Rectangle, _>("RadiusY", 0.0)
        }
    );
} }

impl Rectangle {
    fn static_constructor() {
        Shape::affects_geometry::<Rectangle>(&[
            Visual::bounds_property().as_property(),
            Self::radius_x_property().as_property(),
            Self::radius_y_property().as_property(),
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

    /// Gets the radius in the X-axis of the ellipse that rounds the corners
    /// of the rectangle.
    pub fn radius_x(&self) -> f64 {
        self.get_value(Self::radius_x_property())
    }

    /// Sets the radius in the X-axis of the ellipse that rounds the corners
    /// of the rectangle.
    pub fn set_radius_x(&self, value: f64) {
        self.set_value(Self::radius_x_property(), value)
    }

    /// Gets the radius in the Y-axis of the ellipse that rounds the corners
    /// of the rectangle.
    pub fn radius_y(&self) -> f64 {
        self.get_value(Self::radius_y_property())
    }

    /// Sets the radius in the Y-axis of the ellipse that rounds the corners
    /// of the rectangle.
    pub fn set_radius_y(&self, value: f64) {
        self.set_value(Self::radius_y_property(), value)
    }
}
