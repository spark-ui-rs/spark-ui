use crate::platform::IGeometryContext;
use crate::{
    spark_class, spark_property, SparkObject, SparkObjectImpl, SparkProperty, StyledProperty,
};

/// Represents a segment of a [`PathFigure`](crate::media::PathFigure).
#[repr(C)]
pub struct PathSegment {
    base: SparkObject,
}

spark_class! {
    PathSegment: SparkObject, virtuals PathSegmentImpl: SparkObjectImpl {
        /// Draws the segment into `ctx`.
        fn apply_to(this, ctx: &mut dyn IGeometryContext);

        /// The path markup of the segment.
        fn to_string(this) -> String;
    }
}

crate::spark_impl_classes!(PathSegment: SparkObjectImpl);

impl PathSegmentImpl for PathSegment {
    fn apply_to(_this: &Self, _ctx: &mut dyn IGeometryContext) {
        panic!("PathSegment is abstract: 'apply_to' must be implemented by the deriving class")
    }

    fn to_string(this: &Self) -> String {
        this.get_type().name().to_string()
    }
}

crate::spark_properties! { impl PathSegment {
    spark_property!(pub fn is_stroked_property() -> StyledProperty<bool> {
        SparkProperty::register::<PathSegment, _>("IsStroked", true)
    });
} }

impl PathSegment {
    /// Creates the class data.
    pub fn construct() -> Self {
        Self {
            base: SparkObject::construct(),
        }
    }

    /// Whether the segment is stroked.
    pub fn is_stroked(&self) -> bool {
        self.get_value(Self::is_stroked_property())
    }

    pub fn set_is_stroked(&self, value: bool) {
        self.set_value(Self::is_stroked_property(), value)
    }
}
