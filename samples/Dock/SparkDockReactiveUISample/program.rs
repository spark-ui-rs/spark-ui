// Copyright (c) Wiesław Šoltés. All rights reserved.
// Licensed under the MIT license. See LICENSE.TXT in the workspace root.
//! Original sample desktop entry point and source builder configuration.
use spark_ui_base::logging::LogEventLevel;
use spark_ui_controls::AppBuilder;
use spark_ui_desktop::AppBuilderDesktopExtensions;
use spark_ui_fonts_inter::AppBuilderExtension;
use spark_ui_reactiveui_controls::AppBuilderExtensions as ReactiveUiAppBuilderExtensions;
use sparkdock_reactiveui_sample::App;
use sparkdock_settings::AppBuilderExtensions as DockAppBuilderExtensions;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    build_spark_app().start_with_classic_desktop_lifetime(&args);
}
/// Configures the original sample's native platform, font, ReactiveUI and dock settings.
pub fn build_spark_app() -> AppBuilder {
    AppBuilder::configure::<App>()
        .use_platform_detect()
        .with_inter_font()
        .use_reactive_ui(|_| {})
        .show_dockable_preview_on_drag(true)
        .set_drag_preview_opacity(0.6)
        .log_to_trace(LogEventLevel::Warning, &[])
}
