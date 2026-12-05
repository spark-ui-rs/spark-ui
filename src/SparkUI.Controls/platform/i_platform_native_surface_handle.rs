use super::IPlatformHandle;
use spark_ui_base::platform::surfaces::IPlatformRenderSurface;
use spark_ui_base::PixelSize;

/// A native handle that render backends can create a render target for.
pub trait INativePlatformHandleSurface: IPlatformHandle + IPlatformRenderSurface {
    /// The size of the surface in device pixels.
    fn size(&self) -> PixelSize;

    /// The scaling of the surface.
    fn scaling(&self) -> f64;
}
