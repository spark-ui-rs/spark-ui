#[cfg(not(any(
    feature = "vello",
    feature = "skia",
    all(feature = "quartz", target_os = "macos")
)))]
compile_error!("Select a desktop rendering backend: vello (the default), skia, or quartz on macOS");

use spark_ui_base::logging::{LogArea, LogEventLevel, Logger};
use spark_ui_controls::AppBuilder;

/// The environment variable that chooses the renderer at start-up: `vello` or `skia`.
const RENDERER_VARIABLE: &str = "SPARK_UI_RENDERER";

/// Selects the platform subsystems of a desktop application.
pub trait AppBuilderDesktopExtensions {
    /// Configures the application for the operating system it runs on: the native windowing
    /// backend (SparkNative on macOS, Win32 on Windows, X11 on Linux), the HarfBuzz text shaper and
    /// a renderer.
    ///
    /// The renderer is Vello, in its CPU mode, unless the crate is built without it. The `skia`
    /// feature adds Skia, which `SPARK_UI_RENDERER=skia` chooses at start-up (and which is the
    /// renderer when Vello is not compiled in). Building Skia downloads native code at build time:
    /// build it through `scripts/ci/skia_pin.py fetch`, which verifies the archive first. A value
    /// of `SPARK_UI_RENDERER` that names no renderer compiled into the build is set aside with one
    /// warning (the platform log area), and the default renderer is used.
    ///
    /// On macOS the experimental `quartz` feature wins over both, and brings Core Text: it selects
    /// Core Graphics with Software surfaces, and `quartz-metal` direct Metal rendering, which
    /// requires Metal window surfaces.
    ///
    /// # Panics
    /// Panics on an operating system whose windowing backend is not
    /// supported yet (everything but macOS, Windows and Linux).
    fn use_platform_detect(&self) -> AppBuilder;
}

impl AppBuilderDesktopExtensions for AppBuilder {
    fn use_platform_detect(&self) -> AppBuilder {
        let requested =
            std::env::var_os(RENDERER_VARIABLE).map(|value| value.to_string_lossy().into_owned());
        detect(self, requested.as_deref())
    }
}

/// Registers the text shaper, the windowing backend of the operating system and the renderer that
/// `choose_renderer` picks for the compiled-in features and the request.
fn detect(builder: &AppBuilder, requested: Option<&str>) -> AppBuilder {
    const QUARTZ: bool = cfg!(all(feature = "quartz", target_os = "macos"));
    let choice = choose_renderer(requested, cfg!(feature = "vello"), cfg!(feature = "skia"));
    if choice.ignored && !QUARTZ {
        warn_request_ignored(requested.unwrap_or_default(), choice.renderer);
    }

    // Quartz supplies Core Text, so it takes no HarfBuzz.
    #[cfg(any(feature = "vello", feature = "skia"))]
    if !QUARTZ {
        load_harf_buzz(builder);
    }

    #[cfg(target_os = "macos")]
    load_spark_native(builder);
    #[cfg(windows)]
    load_win32(builder);
    #[cfg(target_os = "linux")]
    load_x11(builder);

    if QUARTZ {
        load_quartz(builder);
    } else {
        match choice.renderer {
            Renderer::Vello => load_vello(builder),
            Renderer::Skia => load_skia(builder),
        }
    }

    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    panic!(
        "use_platform_detect: the windowing backend for this operating system ({}) is not supported yet; \
         only macOS, Windows and Linux are.",
        std::env::consts::OS
    );

    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    builder.clone()
}

fn warn_request_ignored(requested: &str, used: Renderer) {
    if let Some(logger) = Logger::try_get(LogEventLevel::Warning, LogArea::PLATFORM) {
        logger.log_with_values(
            None,
            "{Variable}={Requested} names no renderer compiled into this build; using {Renderer}",
            &[&RENDERER_VARIABLE, &requested, &used.name()],
        );
    }
}

#[cfg(target_os = "macos")]
fn load_spark_native(builder: &AppBuilder) {
    use spark_ui_native::SparkNativePlatformExtensions;
    builder.use_spark_native();
}

#[cfg(windows)]
fn load_win32(builder: &AppBuilder) {
    use spark_ui_win32::Win32ApplicationExtensions;
    builder.use_win32();
}

#[cfg(target_os = "linux")]
fn load_x11(builder: &AppBuilder) {
    use spark_ui_x11::SparkX11PlatformExtensions;
    builder.use_x11();
}

#[cfg(all(feature = "quartz", target_os = "macos"))]
fn load_quartz(builder: &AppBuilder) {
    use spark_ui_quartz::QuartzApplicationExtensions;
    builder.use_quartz();
}

#[cfg(not(all(feature = "quartz", target_os = "macos")))]
fn load_quartz(_builder: &AppBuilder) {
    unreachable!("detect registers Quartz only when it is compiled in, on macOS");
}

#[cfg(feature = "vello")]
fn load_vello(builder: &AppBuilder) {
    use spark_ui_vello::VelloApplicationExtensions;
    builder.use_vello();
}

#[cfg(not(feature = "vello"))]
fn load_vello(_builder: &AppBuilder) {
    unreachable!("choose_renderer picks Vello only when it is compiled in");
}

#[cfg(feature = "skia")]
fn load_skia(builder: &AppBuilder) {
    use spark_ui_skia::SkiaApplicationExtensions;
    builder.use_skia();
}

#[cfg(not(feature = "skia"))]
fn load_skia(_builder: &AppBuilder) {
    unreachable!("choose_renderer picks Skia only when it is compiled in");
}

#[cfg(any(feature = "vello", feature = "skia"))]
fn load_harf_buzz(builder: &AppBuilder) {
    use spark_ui_harfbuzz::HarfBuzzApplicationExtensions;
    builder.use_harfbuzz();
}

/// The renderers the platform detection can register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Renderer {
    Vello,
    Skia,
}

impl Renderer {
    fn name(self) -> &'static str {
        match self {
            Self::Vello => "vello",
            Self::Skia => "skia",
        }
    }
}

/// What `choose_renderer` decided: the renderer, and whether a request was set aside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RendererChoice {
    renderer: Renderer,
    ignored: bool,
}

/// The renderer to register: the one requested by name when it is compiled in, else the default
/// (Vello when it is compiled in, else Skia). A request that names no compiled-in renderer is
/// set aside and flagged.
fn choose_renderer(requested: Option<&str>, vello: bool, skia: bool) -> RendererChoice {
    let default = if vello {
        Renderer::Vello
    } else {
        Renderer::Skia
    };
    let Some(name) = requested else {
        return RendererChoice {
            renderer: default,
            ignored: false,
        };
    };
    match name {
        "vello" if vello => RendererChoice {
            renderer: Renderer::Vello,
            ignored: false,
        },
        "skia" if skia => RendererChoice {
            renderer: Renderer::Skia,
            ignored: false,
        },
        _ => RendererChoice {
            renderer: default,
            ignored: true,
        },
    }
}

#[cfg(test)]
mod renderer_tests {
    use super::*;

    const VELLO: Renderer = Renderer::Vello;
    const SKIA: Renderer = Renderer::Skia;

    fn choice(renderer: Renderer, ignored: bool) -> RendererChoice {
        RendererChoice { renderer, ignored }
    }

    #[test]
    fn gwt_7_no_request_picks_vello_when_it_is_compiled_in() {
        assert_eq!(choose_renderer(None, true, true), choice(VELLO, false));
        assert_eq!(choose_renderer(None, true, false), choice(VELLO, false));
    }

    #[test]
    fn gwt_7_no_request_picks_skia_when_vello_is_not_compiled_in() {
        assert_eq!(choose_renderer(None, false, true), choice(SKIA, false));
    }

    #[test]
    fn gwt_7_a_request_for_a_compiled_in_renderer_is_honoured() {
        assert_eq!(
            choose_renderer(Some("skia"), true, true),
            choice(SKIA, false)
        );
        assert_eq!(
            choose_renderer(Some("vello"), true, true),
            choice(VELLO, false)
        );
        assert_eq!(
            choose_renderer(Some("vello"), false, true),
            choice(SKIA, true)
        );
    }

    #[test]
    fn gwt_7_a_request_for_a_renderer_that_is_not_compiled_in_falls_back_and_is_flagged() {
        assert_eq!(
            choose_renderer(Some("skia"), true, false),
            choice(VELLO, true)
        );
    }

    #[test]
    fn gwt_7_an_unknown_request_falls_back_and_is_flagged() {
        assert_eq!(
            choose_renderer(Some("direct2d"), true, true),
            choice(VELLO, true)
        );
        assert_eq!(choose_renderer(Some(""), true, true), choice(VELLO, true));
        assert_eq!(
            choose_renderer(Some("Skia"), true, true),
            choice(VELLO, true)
        );
    }
}

#[cfg(test)]
mod detect_tests {
    use super::*;
    use spark_ui_base::logging::{LogArea, LogEventLevel, Logger, StringLogSink};
    use spark_ui_controls::Application;
    use std::rc::Rc;
    use std::sync::{Arc, Mutex, PoisonError};

    fn warnings_for(requested: Option<&str>) -> Vec<String> {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let captured = Arc::clone(&lines);
        let sink = StringLogSink::new(
            move |line| {
                captured
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(line.to_owned())
            },
            LogEventLevel::Warning,
            &[LogArea::PLATFORM],
        );
        let previous = Logger::set_thread_sink(Some(Rc::new(sink)));
        detect(&AppBuilder::configure::<Application>(), requested);
        Logger::set_thread_sink(previous);
        let collected = lines.lock().unwrap_or_else(PoisonError::into_inner).clone();
        collected
    }

    #[cfg(not(all(feature = "quartz", target_os = "macos")))]
    #[test]
    fn gwt_7_an_unknown_renderer_logs_one_warning_and_a_known_one_logs_none() {
        let unknown = warnings_for(Some("direct2d"));
        assert_eq!(unknown.len(), 1, "{unknown:?}");
        assert!(unknown[0].contains("direct2d"), "{unknown:?}");
        assert!(warnings_for(None).is_empty());
        assert!(warnings_for(Some("vello")).is_empty());
    }

    #[cfg(all(target_os = "macos", feature = "vello", not(feature = "quartz")))]
    #[test]
    fn gwt_7_detect_selects_vello_harfbuzz_and_the_native_window_on_macos() {
        let builder = detect(&AppBuilder::configure::<Application>(), None);

        assert_eq!(builder.rendering_subsystem_name().as_deref(), Some("Vello"));
        assert_eq!(
            builder.text_shaping_subsystem_name().as_deref(),
            Some("HarfBuzz")
        );
        assert_eq!(
            builder.windowing_subsystem_name().as_deref(),
            Some("SparkNative")
        );
        assert!(builder.instance().is_none());
    }

    #[cfg(all(target_os = "macos", feature = "quartz"))]
    #[test]
    fn gwt_8_detect_selects_quartz_with_its_own_text_on_macos_whatever_is_requested() {
        let builder = detect(&AppBuilder::configure::<Application>(), Some("skia"));

        assert_eq!(
            builder.rendering_subsystem_name().as_deref(),
            Some("Quartz")
        );
        assert_eq!(
            builder.text_shaping_subsystem_name().as_deref(),
            Some("CoreText")
        );
        assert_eq!(
            builder.windowing_subsystem_name().as_deref(),
            Some("SparkNative")
        );
        assert!(warnings_for(Some("skia")).is_empty());
    }

    #[cfg(all(target_os = "linux", feature = "vello"))]
    #[test]
    fn gwt_7_detect_selects_vello_harfbuzz_and_x11_on_linux() {
        let builder = detect(&AppBuilder::configure::<Application>(), None);

        assert_eq!(builder.rendering_subsystem_name().as_deref(), Some("Vello"));
        assert_eq!(
            builder.text_shaping_subsystem_name().as_deref(),
            Some("HarfBuzz")
        );
        assert_eq!(builder.windowing_subsystem_name().as_deref(), Some("X11"));
        assert!(builder.instance().is_none());
    }

    #[cfg(all(windows, feature = "vello"))]
    #[test]
    fn gwt_7_detect_selects_vello_harfbuzz_and_win32_on_windows() {
        let builder = detect(&AppBuilder::configure::<Application>(), None);

        assert_eq!(builder.rendering_subsystem_name().as_deref(), Some("Vello"));
        assert_eq!(
            builder.text_shaping_subsystem_name().as_deref(),
            Some("HarfBuzz")
        );
        assert_eq!(builder.windowing_subsystem_name().as_deref(), Some("Win32"));
        assert!(builder.instance().is_none());
    }

    #[cfg(all(
        feature = "skia",
        any(target_os = "macos", windows, target_os = "linux")
    ))]
    #[test]
    fn gwt_7_detect_selects_skia_when_requested_or_when_it_is_the_only_renderer() {
        let requested = if cfg!(feature = "vello") {
            Some("skia")
        } else {
            None
        };
        let builder = detect(&AppBuilder::configure::<Application>(), requested);

        assert_eq!(builder.rendering_subsystem_name().as_deref(), Some("Skia"));
        assert_eq!(
            builder.text_shaping_subsystem_name().as_deref(),
            Some("HarfBuzz")
        );
    }
}
