//! `spark-ui-vello` — turns a `spark-ui-core` display list into pixels.
//!
//! - [`TextEngine`] measures text with parley (it implements the core's `TextMeasure`).
//! - [`encode`] replays a [`DisplayList`] into a `vello::Scene`.
//! - [`Headless`] renders a scene to RGBA bytes with no window (snapshots, golden tests).

use spark_ui_core::geom::{Color, Rect, Size};
use spark_ui_core::paint::{Cmd, DisplayList};
use spark_ui_core::text::TextMeasure;
use vello::kurbo::{Affine, RoundedRect, Stroke};
use vello::peniko::{Color as VColor, Fill};
use vello::util::RenderContext;
use vello::{AaConfig, AaSupport, Renderer, RendererOptions, Scene};

pub use vello;

#[derive(Debug)]
pub enum Error {
    NoGpu,
    Vello(vello::Error),
    Map(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NoGpu => f.write_str("no compatible GPU device"),
            Error::Vello(e) => write!(f, "vello: {e}"),
            Error::Map(e) => write!(f, "readback: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<vello::Error> for Error {
    fn from(e: vello::Error) -> Self {
        Error::Vello(e)
    }
}

// ── text ─────────────────────────────────────────────────────────────────────────────────────

/// Font database + layout scratch space. Create once per app.
pub struct TextEngine {
    font_cx: parley::FontContext,
    layout_cx: parley::LayoutContext<()>,
}

impl Default for TextEngine {
    fn default() -> Self {
        Self {
            font_cx: parley::FontContext::new(),
            layout_cx: parley::LayoutContext::new(),
        }
    }
}

impl TextEngine {
    pub fn new() -> Self {
        Self::default()
    }

    // TODO(M1): cache layouts keyed by (text, size, width) — today text is shaped twice
    // (measure + encode) and every visible run is re-shaped on every frame.
    fn layout(&mut self, text: &str, size: f32, max_width: f32) -> parley::Layout<()> {
        let mut b = self
            .layout_cx
            .ranged_builder(&mut self.font_cx, text, 1.0, true);
        b.push_default(parley::StyleProperty::FontSize(size));
        let mut layout: parley::Layout<()> = b.build(text);
        layout.break_all_lines(max_width.is_finite().then_some(max_width));
        layout
    }
}

impl TextMeasure for TextEngine {
    fn measure(&mut self, text: &str, size: f32, max_width: f32) -> Size {
        let l = self.layout(text, size, max_width);
        Size::new(l.width().ceil(), l.height().ceil())
    }
}

// ── display list → vello ─────────────────────────────────────────────────────────────────────

pub fn color(c: Color) -> VColor {
    VColor::from_rgba8(c.r, c.g, c.b, c.a)
}

fn rounded(r: Rect, radius: f32) -> RoundedRect {
    RoundedRect::new(
        r.x as f64,
        r.y as f64,
        (r.x + r.w) as f64,
        (r.y + r.h) as f64,
        radius as f64,
    )
}

/// Append `dl` to `scene`. `scale` maps logical pixels to physical ones.
pub fn encode(dl: &DisplayList, scene: &mut Scene, text: &mut TextEngine, scale: f64) {
    let base = Affine::scale(scale);
    for cmd in &dl.cmds {
        match cmd {
            Cmd::FillRect {
                rect,
                color: c,
                radius,
            } => {
                scene.fill(
                    Fill::NonZero,
                    base,
                    color(*c),
                    None,
                    &rounded(*rect, *radius),
                );
            }
            Cmd::StrokeRect {
                rect,
                color: c,
                radius,
                width,
            } => {
                scene.stroke(
                    &Stroke::new(*width as f64),
                    base,
                    color(*c),
                    None,
                    &rounded(*rect, *radius),
                );
            }
            Cmd::PushClip(rect) => scene.push_clip_layer(Fill::NonZero, base, &rounded(*rect, 0.0)),
            Cmd::PopClip => scene.pop_layer(),
            Cmd::Text {
                rect,
                text: s,
                size,
                color: c,
            } => {
                let layout = text.layout(s, *size, rect.w);
                let at = base * Affine::translate((rect.x as f64, rect.y as f64));
                for line in layout.lines() {
                    for item in line.items() {
                        let parley::PositionedLayoutItem::GlyphRun(run) = item else {
                            continue;
                        };
                        let r = run.run();
                        scene
                            .draw_glyphs(r.font())
                            .font_size(r.font_size())
                            .transform(at)
                            .brush(color(*c))
                            .hint(false)
                            .draw(
                                Fill::NonZero,
                                run.positioned_glyphs().map(|g| vello::Glyph {
                                    id: g.id,
                                    x: g.x,
                                    y: g.y,
                                }),
                            );
                    }
                }
            }
        }
    }
}

/// Renderer options used by every spark-ui backend (area AA only: smallest shader set).
pub fn renderer_options() -> RendererOptions {
    RendererOptions {
        antialiasing_support: AaSupport::area_only(),
        ..RendererOptions::default()
    }
}

pub fn render_params(base: Color, width: u32, height: u32) -> vello::RenderParams {
    vello::RenderParams {
        base_color: color(base),
        width,
        height,
        antialiasing_method: AaConfig::Area,
    }
}

// ── headless ─────────────────────────────────────────────────────────────────────────────────

/// A GPU device + renderer with no window. Native only (blocks on the GPU).
pub struct Headless {
    cx: RenderContext,
    dev: usize,
    renderer: Renderer,
}

impl Headless {
    pub fn new() -> Result<Self, Error> {
        let mut cx = RenderContext::new();
        let dev = pollster::block_on(cx.device(None)).ok_or(Error::NoGpu)?;
        let renderer = Renderer::new(&cx.devices[dev].device, renderer_options())?;
        Ok(Self { cx, dev, renderer })
    }

    /// Render `scene` to tightly packed RGBA8 rows.
    pub fn render_rgba(
        &mut self,
        scene: &Scene,
        base: Color,
        width: u32,
        height: u32,
    ) -> Result<Vec<u8>, Error> {
        use vello::wgpu;
        let dev = &self.cx.devices[self.dev];
        let extent = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let tex = dev.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("spark-ui headless"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        self.renderer.render_to_texture(
            &dev.device,
            &dev.queue,
            scene,
            &view,
            &render_params(base, width, height),
        )?;

        let row = (width * 4).div_ceil(256) * 256;
        let buf = dev.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("spark-ui readback"),
            size: u64::from(row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = dev.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            extent,
        );
        dev.queue.submit([enc.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        buf.map_async(wgpu::MapMode::Read, .., move |r| {
            let _ = tx.send(r);
        });
        dev.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| Error::Map(e.to_string()))?;
        rx.recv()
            .map_err(|e| Error::Map(e.to_string()))?
            .map_err(|e| Error::Map(e.to_string()))?;
        let mapped = buf
            .get_mapped_range(..)
            .map_err(|e| Error::Map(e.to_string()))?;
        let mut out = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height as usize {
            let start = y * row as usize;
            out.extend_from_slice(&mapped[start..start + (width * 4) as usize]);
        }
        Ok(out)
    }
}
