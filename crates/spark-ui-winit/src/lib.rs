//! `spark-ui-winit` — run a spark-ui tree in a desktop window.
//!
//! ```no_run
//! use spark_ui_core::widgets::label;
//! spark_ui_winit::run(spark_ui_winit::Config::default(), |t| label(t, "hello")).unwrap();
//! ```

use spark_ui_core::geom::{Color, Point, Size};
use spark_ui_core::tree::{Event, NodeId, Tree};
use spark_ui_vello::vello::util::{RenderContext, RenderSurface};
use spark_ui_vello::vello::{wgpu, Renderer, Scene};
use spark_ui_vello::TextEngine;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

#[derive(Clone, Debug)]
pub struct Config {
    pub title: String,
    /// Logical size.
    pub size: Size,
    pub clear: Color,
    /// Show layout counters and frame CPU time in the title bar.
    pub show_stats: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title: "spark-ui".into(),
            size: Size::new(800.0, 600.0),
            clear: Color::hex(0x101010),
            show_stats: false,
        }
    }
}

pub type Error = Box<dyn std::error::Error>;

/// Build the tree with `build`, open a window and run until it closes.
pub fn run(config: Config, build: impl FnOnce(&mut Tree) -> NodeId) -> Result<(), Error> {
    let mut tree = Tree::new();
    let root = build(&mut tree);
    tree.set_root(root);
    let mut app = App {
        config,
        cx: RenderContext::new(),
        renderers: Vec::new(),
        active: None,
        tree,
        text: TextEngine::new(),
        scene: Scene::new(),
        cursor: Point::default(),
        error: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    match app.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

struct Active {
    window: Arc<Window>,
    surface: RenderSurface<'static>,
}

struct App {
    config: Config,
    cx: RenderContext,
    renderers: Vec<Option<Renderer>>,
    active: Option<Active>,
    tree: Tree,
    text: TextEngine,
    scene: Scene,
    cursor: Point,
    error: Option<Error>,
}

impl App {
    fn scale(&self) -> f64 {
        self.active
            .as_ref()
            .map_or(1.0, |a| a.window.scale_factor())
    }

    fn open(&mut self, el: &ActiveEventLoop) -> Result<(), Error> {
        let attrs = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_inner_size(winit::dpi::LogicalSize::new(
                self.config.size.w,
                self.config.size.h,
            ));
        let window = Arc::new(el.create_window(attrs)?);
        let size = window.inner_size();
        let surface = pollster::block_on(self.cx.create_surface(
            window.clone(),
            size.width.max(1),
            size.height.max(1),
            wgpu::PresentMode::AutoVsync,
        ))?;
        self.renderers.resize_with(self.cx.devices.len(), || None);
        let id = surface.dev_id;
        if self.renderers[id].is_none() {
            self.renderers[id] = Some(Renderer::new(
                &self.cx.devices[id].device,
                spark_ui_vello::renderer_options(),
            )?);
        }
        window.request_redraw();
        self.active = Some(Active { window, surface });
        Ok(())
    }

    fn redraw(&mut self) {
        let scale = self.scale();
        let Some(a) = &mut self.active else { return };
        let (w, h) = (a.surface.config.width, a.surface.config.height);
        let viewport = Size::new((w as f64 / scale) as f32, (h as f64 / scale) as f32);

        let t0 = std::time::Instant::now();
        self.tree.layout(viewport, &mut self.text);
        let stats = self.tree.stats;
        let dl = self.tree.paint();
        self.scene.reset();
        spark_ui_vello::encode(&dl, &mut self.scene, &mut self.text, scale);
        if self.config.show_stats {
            a.window.set_title(&format!(
                "{} — measures {} · arranges {} · cmds {} · cpu {:.2} ms",
                self.config.title,
                stats.measures,
                stats.arranges,
                dl.cmds.len(),
                t0.elapsed().as_secs_f64() * 1000.0
            ));
        }

        let dev = &self.cx.devices[a.surface.dev_id];
        let Some(renderer) = self.renderers[a.surface.dev_id].as_mut() else {
            return;
        };
        let params = spark_ui_vello::render_params(self.config.clear, w, h);
        if let Err(e) = renderer.render_to_texture(
            &dev.device,
            &dev.queue,
            &self.scene,
            &a.surface.target_view,
            &params,
        ) {
            log::error!("render failed: {e}");
            return;
        }
        let frame = match a.surface.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            other => {
                log::warn!("skipping frame: {other:?}");
                self.cx.configure_surface(&a.surface);
                return;
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = dev
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("blit"),
            });
        a.surface
            .blitter
            .copy(&dev.device, &mut enc, &a.surface.target_view, &view);
        dev.queue.submit([enc.finish()]);
        dev.queue.present(frame);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.active.is_none() {
            if let Err(e) = self.open(el) {
                self.error = Some(e);
                el.exit();
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, ev: WindowEvent) {
        let scale = self.scale();
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                if let Some(a) = &mut self.active {
                    if s.width > 0 && s.height > 0 {
                        self.cx.resize_surface(&mut a.surface, s.width, s.height);
                        a.window.request_redraw();
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f32>(scale);
                self.cursor = Point::new(p.x, p.y);
                self.tree.dispatch(Event::PointerMove(self.cursor));
            }
            WindowEvent::CursorLeft { .. } => self.tree.dispatch(Event::PointerLeave),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                let e = match state {
                    ElementState::Pressed => Event::PointerDown(self.cursor),
                    ElementState::Released => Event::PointerUp(self.cursor),
                };
                self.tree.dispatch(e);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => -y * 40.0,
                    MouseScrollDelta::PixelDelta(p) => -(p.y / scale) as f32,
                };
                self.tree.dispatch(Event::Wheel {
                    at: self.cursor,
                    dy,
                });
            }
            WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
        if let Some(a) = &self.active {
            if self.tree.needs_frame() {
                a.window.request_redraw();
            }
        }
    }
}
