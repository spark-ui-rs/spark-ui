use crate::media::{Geometry, GeometryImpl};
use crate::platform::IGeometryImpl;
use crate::{instantiate, spark_class, spark_impl_classes, Ref, SparkObjectImpl};
use std::sync::Arc;

/// A geometry that wraps a platform implementation.
#[repr(C)]
pub struct PlatformGeometry {
    base: Geometry,
    geometry_impl: Arc<dyn IGeometryImpl>,
}

spark_class!(PlatformGeometry: Geometry);
spark_impl_classes!(PlatformGeometry: SparkObjectImpl);

impl GeometryImpl for PlatformGeometry {
    fn clone_geometry(this: &Self) -> Ref<Geometry> {
        PlatformGeometry::new(this.geometry_impl.clone()).upcast()
    }

    fn create_defining_geometry(this: &Self) -> Option<Arc<dyn IGeometryImpl>> {
        Some(this.geometry_impl.clone())
    }
}

impl PlatformGeometry {
    pub fn new(geometry_impl: Arc<dyn IGeometryImpl>) -> Ref<Self> {
        instantiate(Self {
            base: Geometry::construct(),
            geometry_impl,
        })
    }
}
