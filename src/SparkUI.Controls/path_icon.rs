use crate::primitives::TemplatedControlImpl;
use crate::{ControlImpl, IconElement};
use spark_ui_base::input::InputElementImpl;
use spark_ui_base::interactivity::InteractiveImpl;
use spark_ui_base::layout::LayoutableImpl;
use spark_ui_base::media::Geometry;
use spark_ui_base::{
    instantiate, spark_class, spark_impl_classes, spark_property, Nullable, Ref, SparkObjectImpl,
    SparkProperty, StyledElementImpl, StyledProperty, Visual, VisualImpl,
};

/// Represents an icon that uses a vector path as its content.
#[repr(C)]
pub struct PathIcon {
    base: IconElement,
}

spark_class!(PathIcon: IconElement);
spark_ui_base::spark_class_info!(PathIcon { new: PathIcon::new });
spark_impl_classes!(
    PathIcon: StyledElementImpl,
    VisualImpl,
    LayoutableImpl,
    InteractiveImpl,
    InputElementImpl,
    ControlImpl,
    TemplatedControlImpl
);

spark_ui_base::spark_impl_classes!(PathIcon: SparkObjectImpl);

spark_ui_base::spark_properties! { impl PathIcon {
    spark_property!(
        /// Defines the `Data` property.
        pub fn data_property() -> StyledProperty<Option<Ref<Geometry>>> {
            SparkProperty::register::<PathIcon, _>("Data", None)
        }
    );
} }

impl PathIcon {
    fn static_constructor() {
        Visual::affects_render::<PathIcon>(&[Self::data_property().as_property()]);
    }

    /// Creates the class data; see [`spark_ui_base::SparkObject::construct`].
    pub fn construct() -> Self {
        Self {
            base: IconElement::construct(),
        }
    }

    pub fn new() -> Ref<Self> {
        instantiate(Self::construct())
    }

    /// Gets the geometry drawn by the icon.
    pub fn data(&self) -> Option<Ref<Geometry>> {
        self.get_value(Self::data_property())
    }

    /// Sets the geometry drawn by the icon.
    pub fn set_data(&self, value: impl Into<Nullable<Geometry>>) {
        self.set_value(Self::data_property(), value.into().0)
    }
}
