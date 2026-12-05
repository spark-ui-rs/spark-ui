//! spark-ui in one dependency.
//!
//! The facade crate of spark-ui: it has no code of its own. It re-exports the
//! crates of the framework, each under the name of its crate without the
//! `spark-ui-` prefix (`spark-ui-base` is [`base`], `spark-ui-themes-fluent` is
//! `themes_fluent`), and gathers the types of a minimal application in a
//! [`prelude`]. Features choose the parts, so that an application names one
//! dependency:
//!
//! ```toml
//! [dependencies]
//! spark-ui = "=0.6.0-preview.1"
//! ```
//!
//! The crates of one release depend on one another at exactly that version,
//! so the facade selects one consistent set of them.
//!
//! # Modules and features
//!
//! | Module | Crate | Feature | Default |
//! |---|---|---|---|
//! | [`base`] | `spark-ui-base` | always | |
//! | [`controls`] | `spark-ui-controls` | always | |
//! | [`markup`] | `spark-ui-markup` | always | |
//! | `desktop`, `skia`, `harfbuzz`; `native` on macOS, `win32` on Windows, `x11` on Linux | `spark-ui-desktop` and the crates it selects among | `desktop` | yes |
//! | `themes_fluent` | `spark-ui-themes-fluent` | `fluent` | yes |
//! | `themes_simple` | `spark-ui-themes-simple` | `simple` | no |
//! | `themes_winui` | `spark-ui-themes-winui` | `winui-theme` | no |
//! | `markup_xaml`, `markup_xaml_loader` | `spark-ui-markup-xaml`, `spark-ui-markup-xaml-loader` (run-time loading) | `xaml` | no |
//! | `controls_color_picker` | `spark-ui-controls-color-picker` | `color-picker` | no |
//! | `controls_repeater` | `spark-ui-controls-repeater` | `repeater` | no |
//! | `controls_treedatagrid`, `treedatagrid_core` | `spark-ui-controls-treedatagrid`, `spark-ui-treedatagrid-core` | `treedatagrid` | no |
//! | `dialogs` | `spark-ui-dialogs` | `dialogs` | no |
//! | `diagnostics` | `spark-ui-diagnostics` (the developer tools) | `diagnostics` | no |
//! | `designer` | `spark-ui-designer` (the visual designer of Spark Studio) | `designer` | no |
//! | `vello` | `spark-ui-vello`; its GPU modes with `vello-hybrid` and `vello-gpu` | `vello` | no |
//! | `headless` | `spark-ui-headless` | `headless` | no |
//! | `opengl`, `metal`, `vulkan` | the platform graphics contracts | `opengl`, `metal`, `vulkan` | no |
//!
//! The build-time crates (`spark-ui-build`,
//! `spark-ui-build-scan`, `xamlx`) are not part of the facade: a crate that
//! compiles its markup in its build script names `spark-ui-build` as a build
//! dependency, and the code the compiler writes names the crates it calls by
//! their own names, so such a crate depends on those crates directly.
//!
//! # A minimal application
//!
//! An application is a class derived from [`Application`](controls::Application)
//! that adds a theme to its styles and creates its main window when the
//! framework has finished initialising; `main` configures it with the
//! application builder and starts it with the classic desktop lifetime:
//!
//! ```no_run
//! use spark_ui::prelude::*;
//!
//! #[repr(C)]
//! pub struct App {
//!     base: Application,
//! }
//!
//! spark_class!(App: Application);
//! spark_impl_classes!(App: SparkObjectImpl);
//!
//! impl NewApplication for App {
//!     fn new_application() -> Ref<Self> {
//!         instantiate(Self { base: Application::construct() })
//!     }
//! }
//!
//! impl ApplicationImpl for App {
//!     fn initialize(this: &Self) {
//!         Self::parent_initialize(this);
//!         this.styles().add(FluentTheme::new().as_style());
//!     }
//!
//!     fn on_framework_initialization_completed(this: &Self) {
//!         let lifetime = this.application_lifetime();
//!         if let Some(desktop) = lifetime.as_ref().and_then(|l| l.as_classic_desktop_style_application_lifetime()) {
//!             let button = Button::new();
//!             button.set_content(Some(std::rc::Rc::new("Click me".to_string())));
//!             button.click(|_, _| println!("Button clicked"));
//!
//!             let window = Window::new();
//!             window.set_title(Some("Hello".to_string()));
//!             window.set_content(Some(Control::boxed(button)));
//!             desktop.set_main_window(Some(window));
//!         }
//!         Self::parent_on_framework_initialization_completed(this);
//!     }
//! }
//!
//! fn main() -> std::process::ExitCode {
//!     let args: Vec<String> = std::env::args().skip(1).collect();
//!     let exit_code = AppBuilder::configure::<App>()
//!         .use_platform_detect()
//!         .start_with_classic_desktop_lifetime(&args);
//!     std::process::ExitCode::from(exit_code as u8)
//! }
//! ```
//!
//! The same program with a few more controls is the example `hello` of this
//! crate (`cargo run -p spark-ui --example hello`).
//!
//! The application builder of the facade is the one of the crates it
//! re-exports: on the desktop, platform detection selects the platform of
//! the operating system, Vello and HarfBuzz, and nothing is initialised until
//! the application is set up.
//!
//! ```
//! # #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
//! # {
//! use spark_ui::prelude::*;
//!
//! let builder = AppBuilder::configure::<Application>().use_platform_detect();
//! assert_eq!(builder.rendering_subsystem_name().as_deref(), Some("Vello"));
//! assert_eq!(builder.text_shaping_subsystem_name().as_deref(), Some("HarfBuzz"));
//! assert!(builder.instance().is_none());
//! # }
//! ```

#![forbid(unsafe_code)]

pub use spark_ui_base as base;
pub use spark_ui_controls as controls;
pub use spark_ui_markup as markup;

#[cfg(feature = "desktop")]
pub use spark_ui_desktop as desktop;
#[cfg(feature = "desktop")]
pub use spark_ui_harfbuzz as harfbuzz;
#[cfg(all(feature = "desktop", target_os = "macos"))]
pub use spark_ui_native as native;
#[cfg(feature = "skia")]
pub use spark_ui_skia as skia;
#[cfg(all(feature = "desktop", windows))]
pub use spark_ui_win32 as win32;
#[cfg(all(feature = "desktop", target_os = "linux"))]
pub use spark_ui_x11 as x11;

#[cfg(feature = "color-picker")]
pub use spark_ui_controls_color_picker as controls_color_picker;
#[cfg(feature = "repeater")]
pub use spark_ui_controls_repeater as controls_repeater;
#[cfg(feature = "treedatagrid")]
pub use spark_ui_controls_treedatagrid as controls_treedatagrid;
#[cfg(feature = "designer")]
pub use spark_ui_designer as designer;
#[cfg(feature = "diagnostics")]
pub use spark_ui_diagnostics as diagnostics;
#[cfg(feature = "dialogs")]
pub use spark_ui_dialogs as dialogs;
#[cfg(feature = "xaml")]
pub use spark_ui_markup_xaml as markup_xaml;
#[cfg(feature = "xaml")]
pub use spark_ui_markup_xaml_loader as markup_xaml_loader;
#[cfg(feature = "fluent")]
pub use spark_ui_themes_fluent as themes_fluent;
#[cfg(feature = "simple")]
pub use spark_ui_themes_simple as themes_simple;
#[cfg(feature = "winui-theme")]
pub use spark_ui_themes_winui as themes_winui;
#[cfg(feature = "treedatagrid")]
pub use spark_ui_treedatagrid_core as treedatagrid_core;

#[cfg(feature = "headless")]
pub use spark_ui_headless as headless;
#[cfg(any(feature = "desktop", feature = "vello"))]
pub use spark_ui_vello as vello;

#[cfg(feature = "metal")]
pub use spark_ui_metal as metal;
#[cfg(feature = "opengl")]
pub use spark_ui_opengl as opengl;
#[cfg(feature = "vulkan")]
pub use spark_ui_vulkan as vulkan;

pub mod prelude {
    //! The types of a minimal application, for a glob import
    //! (`use spark_ui::prelude::*`).
    //!
    //! - The declaration of an application class: the macros [`spark_class!`]
    //!   and [`spark_impl_classes!`], [`instantiate`], [`Ref`], the traits
    //!   [`SparkObjectImpl`], [`ApplicationImpl`], [`ApplicationImplExt`] and
    //!   [`NewApplication`], and [`Application`] itself.
    //! - Starting it: [`AppBuilder`], and with the feature `desktop` the trait
    //!   that gives it `use_platform_detect` (`AppBuilderDesktopExtensions`).
    //! - The window and the common controls and panels: [`Window`],
    //!   [`Control`], [`Border`], [`Button`], [`CheckBox`], [`TextBlock`],
    //!   [`TextBox`], [`StackPanel`], [`Grid`].
    //! - The values a layout is written with: [`Thickness`], [`CornerRadius`],
    //!   [`HorizontalAlignment`], [`VerticalAlignment`], [`Orientation`] and
    //!   [`Color`].
    //! - The theme of the features that are on: `FluentTheme` (`fluent`),
    //!   `SimpleTheme` (`simple`) and `WinUITheme` (`winui-theme`).
    //!
    //! Everything else is reached through the modules of the crate
    //! ([`crate::base`], [`crate::controls`], ...).

    pub use spark_ui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
    pub use spark_ui_base::media::Color;
    pub use spark_ui_base::{
        instantiate, spark_class, spark_impl_classes, CornerRadius, Ref, SparkObjectImpl, Thickness,
    };
    pub use spark_ui_controls::{
        AppBuilder, Application, ApplicationImpl, ApplicationImplExt, Border, Button, CheckBox,
        Control, Grid, NewApplication, StackPanel, TextBlock, TextBox, Window,
    };

    #[cfg(feature = "desktop")]
    pub use spark_ui_desktop::AppBuilderDesktopExtensions;
    #[cfg(feature = "fluent")]
    pub use spark_ui_themes_fluent::FluentTheme;
    #[cfg(feature = "simple")]
    pub use spark_ui_themes_simple::SimpleTheme;
    #[cfg(feature = "winui-theme")]
    pub use spark_ui_themes_winui::WinUITheme;
}

/// Chrome DevTools Protocol inspection and automation.
#[cfg(feature = "devtools")]
pub use spark_ui_devtools as devtools;
