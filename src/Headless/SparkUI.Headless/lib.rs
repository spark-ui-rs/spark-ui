//! The headless platform.
//!
//! An application runs without a screen: its windows are sized and
//! activated like the windows of a desktop platform, input is simulated
//! through the extensions of a top-level ([`HeadlessWindowExtensions`]) and
//! frames are rendered when the render timer ticks, which a test can force
//! ([`SparkHeadlessPlatform::force_render_timer_tick`]).
//!
//! With the headless drawing (the default of
//! [`SparkHeadlessPlatformOptions`]) nothing is drawn: geometries behave
//! like their bounds and bitmaps have a size and no content. With another
//! rendering backend the frames of a window are kept, and
//! [`HeadlessWindowExtensions::get_last_rendered_frame`] returns the last
//! one.
//!
//! An application uses the platform with
//! [`SparkHeadlessPlatformExtensions::use_headless`] on its builder.

mod headless_platform_render_interface;
mod headless_platform_stubs;
mod headless_render_timer;
mod headless_unit_test_isolation_attribute;
mod headless_unit_test_session;
mod headless_window_extensions;
mod headless_window_impl;
mod headless_window_surface;
mod i_headless_touch_pointer;
mod spark_headless_platform;
mod spark_test_application_attribute;

pub use headless_unit_test_isolation_attribute::{
    SparkTestIsolationAttribute, SparkTestIsolationLevel,
};
pub use headless_unit_test_session::{
    HeadlessUnitTestSession, HeadlessUnitTestTask, SparkTestAssembly,
};
pub use headless_window_extensions::HeadlessWindowExtensions;
pub use i_headless_touch_pointer::IHeadlessTouchPointer;
pub use spark_headless_platform::{
    SparkHeadlessPlatform, SparkHeadlessPlatformExtensions, SparkHeadlessPlatformOptions,
};
pub use spark_test_application_attribute::SparkTestApplicationAttribute;

#[cfg(feature = "testing")]
pub mod testing;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod unit_tests;
