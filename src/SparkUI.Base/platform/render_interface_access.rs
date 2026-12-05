//! Access to the platform render interface.

use crate::platform::IPlatformRenderInterface;
use crate::{LocatorExtensions, SparkLocator};
use std::rc::Rc;

/// The platform render interface registered by the rendering backend.
///
/// Panics if no rendering backend has been registered.
pub fn render_interface() -> Rc<dyn IPlatformRenderInterface> {
    SparkLocator::current().get_required_service::<dyn IPlatformRenderInterface>()
}
