//! Durable application types live in this library; patchable function bodies live in program.rs.
#![cfg(debug_assertions)]
use spark_ui_base::threading::{DispatcherPriority, DispatcherTimer};
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
};
use spark_ui_controls::{
    Application, ApplicationImpl, Button, ContentControl, NewApplication, Window,
};
use spark_ui_hot_reload::{ComponentReloadTarget, ReloadManifest, ReloadTarget};
mod refresh;
mod view_builder;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};
spark_ui_base::spark_thread_local! {
    static COUNT: Cell<i32> = const { Cell::new(0) };
    static ACTION: RefCell<Option<Rc<dyn Fn() -> i32>>> = RefCell::new(None);
    static VIEW_BUILDER: RefCell<Option<Rc<dyn Fn(String) -> String>>> = RefCell::new(None);
}
pub fn increment(amount: i32) -> i32 {
    COUNT.with(|count| {
        count.set(count.get() + amount);
        count.get()
    })
}
pub fn set_action(action: Rc<dyn Fn() -> i32>) {
    ACTION.with(|slot| *slot.borrow_mut() = Some(action));
}
/// Install the executable's patch-aware, pure candidate markup builder.
pub fn set_view_builder(builder: Rc<dyn Fn(String) -> String>) {
    VIEW_BUILDER.with(|slot| *slot.borrow_mut() = Some(builder));
}
#[repr(C)]
pub struct App {
    base: Application,
    timer: RefCell<Option<Rc<DispatcherTimer>>>,
}
spark_class!(App: Application);
spark_class_info!(App { new: App::new });
spark_impl_classes!(App: SparkObjectImpl);
impl App {
    pub fn new() -> Ref<Self> {
        instantiate(Self {
            base: Application::construct(),
            timer: RefCell::new(None),
        })
    }
}
impl NewApplication for App {
    fn new_application() -> Ref<Self> {
        Self::new()
    }
}
impl ApplicationImpl for App {
    fn initialize(this: &Self) {
        spark_ui_controls::register_types();
        spark_ui_markup_xaml::register_types();
        this.styles()
            .add(spark_ui_themes_simple::SimpleTheme::new().as_style());
    }
    fn on_framework_initialization_completed(this: &Self) {
        let lifetime = this.application_lifetime();
        let Some(lifetime) = lifetime
            .as_ref()
            .and_then(|lifetime| lifetime.as_classic_desktop_style_application_lifetime())
        else {
            return;
        };
        let window = Window::new();
        window.set_width(640.0);
        window.set_height(400.0);
        window.set_title(Some(format!(
            "Hot reload — counter {}",
            COUNT.with(Cell::get)
        )));
        let host = ContentControl::new();
        window.set_content(Some(Rc::new(host.clone())));
        let references = Rc::new(refresh::CounterReferences::default());
        let event_references = references.clone();
        let weak_window = window.downgrade();
        host.add_handler(Button::click_event(), move |_, _| {
            let count = ACTION.with(|action| action.borrow().as_ref().map(|action| action()));
            if let (Some(window), Some(count)) = (weak_window.upgrade(), count) {
                window.set_title(Some(format!("Hot reload — counter {count}")));
                event_references.update(count);
            }
        });
        let mut manifest =
            ReloadManifest::parse(include_str!(env!("SPARK_UI_HOT_RELOAD_MANIFEST")))
                .expect("embedded development manifest");
        let uri = manifest
            .files
            .keys()
            .find(|uri| uri.ends_with("/View.xaml"))
            .expect("View.xaml manifest entry")
            .clone();
        if let Some(override_path) = std::env::var_os("SPARK_UI_HOT_VIEW") {
            let override_path = std::path::PathBuf::from(override_path);
            let old_root = manifest.files[&uri].parent().unwrap().to_owned();
            let new_root = override_path.parent().expect("override source directory");
            for path in manifest.files.values_mut() {
                let relative = path
                    .strip_prefix(&old_root)
                    .expect("sample source belongs to its document root");
                *path = new_root.join(relative);
            }
            manifest.files.insert(uri.clone(), override_path);
        }
        let source = manifest.sources[&uri].clone();
        let watcher = manifest.watcher(Duration::from_millis(40));
        let mut session = manifest.session().expect("register manifest baseline");
        let target: Rc<dyn ReloadTarget> = Rc::new(view_builder::BuiltView {
            component: ComponentReloadTarget::content_control(
                &host,
                uri.clone(),
                source.clone(),
                // The documents bind as the build compiles bindings (#604).
                manifest.configuration(None),
            )
            .with_refresh(references),
            uri: uri.clone(),
            documents: manifest.files.keys().cloned().collect(),
        });
        session.register_target(&target);
        session.submit(uri, source);
        let initial = session.apply_pending().expect("initial markup revision");
        eprintln!("{initial:?}");
        let session = RefCell::new(session);
        let weak_host = host.downgrade();
        let smoke_exit = std::env::var("SPARK_UI_SMOKE_EXIT_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok());
        let started = std::time::Instant::now();
        let smoke_window = window.downgrade();
        let timer = DispatcherTimer::with_callback(
            Duration::from_millis(40),
            DispatcherPriority::BACKGROUND,
            move |timer| {
                if smoke_exit.is_some_and(|milliseconds| {
                    started.elapsed() >= Duration::from_millis(milliseconds)
                }) {
                    timer.stop();
                    if let Some(window) = smoke_window.upgrade() {
                        window.close();
                    }
                    return;
                }
                let _keep_target = &target;
                if weak_host.upgrade().is_none() {
                    timer.stop();
                    return;
                }
                let mut session = session.borrow_mut();
                if let Some(batch) = watcher.changes.try_iter().last() {
                    session.submit_files(batch);
                }
                if let Some(outcome) = session.apply_pending() {
                    if let Some(window) = smoke_window.upgrade() {
                        spark_ui_hot_reload::record_frame_timing(&window, &outcome);
                    }
                    eprintln!("{outcome:?}");
                }
            },
        );
        *this.timer.borrow_mut() = Some(timer);
        lifetime.set_main_window(Some(window));
    }
}
