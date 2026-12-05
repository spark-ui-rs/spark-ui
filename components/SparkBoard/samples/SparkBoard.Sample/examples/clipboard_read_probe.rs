//! Opt-in native OS read capability probe. Never writes or prints clipboard contents.
use sparkboard_controls::services::SystemClipboardService;
use spark_ui_base::threading::{Dispatcher, DispatcherPriority, DispatcherTimer};
use spark_ui_controls::{AppBuilder, Application};
use spark_ui_desktop::AppBuilderDesktopExtensions;
use spark_ui_system::threading::CancellationToken;
use std::{cell::RefCell, rc::Rc, time::Duration};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    AppBuilder::configure::<Application>()
        .use_platform_detect()
        .setup_without_starting();
    let outcome = Rc::new(RefCell::new(None));
    let output = outcome.clone();
    let service = SystemClipboardService::new();
    drop(Dispatcher::ui_thread().spawn_local(async move {
        // Discard the text immediately. Neither contents, length nor hashes are retained.
        let status = service
            .read_text()
            .await
            .map(|_| ())
            .map_err(|error| error.kind());
        *output.borrow_mut() = Some(status);
        Dispatcher::ui_thread().begin_invoke_shutdown(DispatcherPriority::NORMAL);
    }));
    let watchdog = DispatcherTimer::with_callback(
        Duration::from_secs(5),
        DispatcherPriority::NORMAL,
        |timer| {
            timer.stop();
            Dispatcher::ui_thread().begin_invoke_shutdown(DispatcherPriority::NORMAL);
        },
    );
    Dispatcher::ui_thread().main_loop(&CancellationToken::none());
    watchdog.stop();
    match outcome.take() {
        Some(Ok(())) => println!(
            "Native clipboard read completed. Clipboard contents were neither modified nor recorded."
        ),
        Some(Err(kind)) => return Err(format!("Native clipboard read failed: {kind:?}").into()),
        None => return Err("Native clipboard read timed out".into()),
    }
    Ok(())
}
