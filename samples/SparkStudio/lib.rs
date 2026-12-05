//! The sample host of the reusable native designer. UI, session, AST and tooling live in crates.
use spark_ui_base::{
    instantiate, spark_class, spark_class_info, spark_impl_classes, Ref, SparkObjectImpl,
};
use spark_ui_controls::{Application, ApplicationImpl, ApplicationImplExt, NewApplication, Window};
use spark_ui_designer::DesignerWorkspace;
use std::cell::RefCell;
use std::rc::Rc;

spark_ui_base::spark_thread_local! {
    static START_SOURCE:RefCell<Option<(String,Option<String>)>>=const{RefCell::new(None)};
    static START_PROJECT:RefCell<Option<std::path::PathBuf>>=const{RefCell::new(None)};
    static PREVIEW_OPTIONS:RefCell<Option<spark_ui_designer::PreviewHostOptions>>=const{RefCell::new(None)};
}
pub fn set_initial_project(path: std::path::PathBuf) {
    START_PROJECT.with(|value| *value.borrow_mut() = Some(path));
}
/// Register application metadata and real code-behind factories before starting the host.
pub fn set_preview_options(options: spark_ui_designer::PreviewHostOptions) {
    PREVIEW_OPTIONS.with(|value| *value.borrow_mut() = Some(options));
}
#[cfg(feature = "mcp")]
spark_ui_base::spark_thread_local! {
    static MCP_OPTIONS: RefCell<Option<spark_ui_designer::mcp::Options>> = const { RefCell::new(None) };
}
#[cfg(feature = "mcp")]
pub fn set_mcp_options(options: spark_ui_designer::mcp::Options) {
    MCP_OPTIONS.with(|value| *value.borrow_mut() = Some(options));
}

/// Supply source before creating the application. Each host can load a project using its own IO.
pub fn set_initial_source(source: String) {
    START_SOURCE.with(|value| *value.borrow_mut() = Some((source, None)));
}

/// Open a source document with its original URI so relative includes remain meaningful.
pub fn set_initial_document(source: String, uri: String) {
    START_SOURCE.with(|value| *value.borrow_mut() = Some((source, Some(uri))));
}
#[repr(C)]
pub struct App {
    base: Application,
    workspace: RefCell<Option<Rc<DesignerWorkspace>>>,
    #[cfg(feature = "mcp")]
    mcp: RefCell<Option<spark_ui_designer::mcp::ServerHandle>>,
}
spark_class!(App:Application);
spark_class_info!(App { new: App::new });
spark_impl_classes!(App:SparkObjectImpl);
impl App {
    pub fn new() -> Ref<Self> {
        instantiate(Self {
            base: Application::construct(),
            workspace: RefCell::new(None),
            #[cfg(feature = "mcp")]
            mcp: RefCell::new(None),
        })
    }
    pub fn workspace(&self) -> Option<Rc<DesignerWorkspace>> {
        self.workspace.borrow().clone()
    }
}
impl NewApplication for App {
    fn new_application() -> Ref<Self> {
        Self::new()
    }
}
impl ApplicationImpl for App {
    fn initialize(this: &Self) {
        spark_ui_markup_xaml::register_types();
        spark_ui_themes_winui::register_types();
        this.styles()
            .add(spark_ui_themes_winui::WinUITheme::new().as_style());
        this.set_requested_theme_variant(Some(spark_ui_base::styling::ThemeVariant::dark()));
    }
    fn on_framework_initialization_completed(this: &Self) {
        let (source, uri) = START_SOURCE
            .with(|value| value.borrow_mut().take())
            .unwrap_or_else(|| (spark_ui_designer::STARTER_XAML.to_owned(), None));
        let workspace = match uri {
            Some(uri) => DesignerWorkspace::with_uri(source, uri),
            None => DesignerWorkspace::new(source),
        }
        .unwrap_or_else(|error| panic!("Designer initialization: {error}"));
        if let Err(error) = workspace.register_component_documents(
            spark_ui_themes_winui::designer_documents().iter().copied(),
        ) {
            eprintln!("Designer component sources: {error}");
        }
        if let Some(options) = PREVIEW_OPTIONS.with(|value| value.borrow_mut().take()) {
            if let Err(error) = workspace.session().borrow_mut().configure_preview(options) {
                eprintln!("Designer preview: {error}");
            }
        }
        if let Some(path) = START_PROJECT.with(|value| value.borrow_mut().take()) {
            if let Err(error) = workspace.open_solution(path) {
                eprintln!("Designer solution: {error}");
            }
        }
        if let Some(lifetime) = this.application_lifetime() {
            if let Some(desktop) = lifetime.as_classic_desktop_style_application_lifetime() {
                let window = Window::new();
                window.set_title(Some("Spark Studio".into()));
                window.set_width(1600.0);
                window.set_height(1040.0);
                window.set_min_width(1120.0);
                window.set_min_height(720.0);
                window.set_content(Some(Rc::new(workspace.control())));
                let close_approved = Rc::new(std::cell::Cell::new(false));
                let weak_workspace = Rc::downgrade(&workspace);
                let weak_window = window.downgrade();
                window
                    .closing(move |event| {
                        if close_approved.get() {
                            return;
                        }
                        let (Some(workspace), Some(window)) =
                            (weak_workspace.upgrade(), weak_window.upgrade())
                        else {
                            return;
                        };
                        let approved = close_approved.clone();
                        let weak_window = window.downgrade();
                        if workspace.request_close(move || {
                            approved.set(true);
                            if let Some(window) = weak_window.upgrade() {
                                window.close();
                            }
                        }) {
                            event.set_cancel(true);
                        }
                    })
                    .detach();
                desktop.set_main_window(Some(window));
            } else if let Some(single) = lifetime.as_single_view_application_lifetime() {
                single.set_main_view(Some(workspace.control()));
            }
        }
        #[cfg(feature = "mcp")]
        if let Some(options) = MCP_OPTIONS.with(|value| value.borrow_mut().take()) {
            match workspace.serve_workspace_mcp(options) {
                Ok(server) => *this.mcp.borrow_mut() = Some(server),
                Err(error) => eprintln!("Designer MCP: {error}"),
            }
        }
        *this.workspace.borrow_mut() = Some(workspace);
        Self::parent_on_framework_initialization_completed(this);
    }
}
