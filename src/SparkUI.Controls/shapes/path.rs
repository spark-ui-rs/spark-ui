use super::{Shape, ShapeImpl};
use crate::ControlImpl;
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::media::Geometry;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, spark_property, Nullable, Ref, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty, VisualImpl,
};

/// Draws a [`Geometry`].
#[repr(C)]
pub struct Path {
    base: Shape,
}

spark_class!(Path: Shape);
spark_ui_base::spark_class_info!(Path { new: Path::new });
spark_impl_classes!(
    Path: StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl
);

spark_ui_base::spark_impl_classes!(Path: SparkObjectImpl);

impl ShapeImpl for Path {
    fn create_defining_geometry(this: &Self) -> Option<Ref<Geometry>> {
        this.data()
    }
}

spark_ui_base::spark_properties! { impl Path {
    spark_property!(
        /// Defines the `Data` property.
        pub fn data_property() -> StyledProperty<Option<Ref<Geometry>>> {
            SparkProperty::register::<Path, _>("Data", None)
        }
    );
} }

impl Path {
    fn static_constructor() {
        Shape::affects_geometry::<Path>(&[Self::data_property().as_property()]);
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

    /// The geometry drawn by the path.
    pub fn data(&self) -> Option<Ref<Geometry>> {
        self.get_value(Self::data_property())
    }

    pub fn set_data(&self, value: impl Into<Nullable<Geometry>>) {
        self.set_value(Self::data_property(), value.into().0)
    }
}
