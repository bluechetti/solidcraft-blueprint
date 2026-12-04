//! The GPU viewport in the window: an `egui_wgpu` paint callback drawing through
//! [`fieldcraft_gpu::view`]'s pipelines. Geometry is uploaded when the scene changes; each frame
//! only the camera uniform changes. The setup's symbols are a second scene, uploaded on their
//! own, so zooming (which resizes them) never uploads the mesh again; the selection highlight is
//! a third, small scene (the overlay), so a hover change uploads only the overlay. Device errors
//! (out of memory, validation) go to [`GpuErrors`] and the status bar instead of wgpu's default
//! handler, which panics.
//!
//! Adapted from SolidCraft's `crates/ui-egui/src/gpu.rs` (MIT OR Apache-2.0), see
//! ATTRIBUTION.md.

use std::sync::{Arc, Mutex};

use egui_wgpu::wgpu;
pub use fieldcraft_gpu::view::{Frame, GpuErrors, GpuScene, GpuTarget};
use fieldcraft_gpu::view::{Layer, Pipelines};

/// Longest device error message kept for the status bar.
const MAX_ERROR_LEN: usize = 500;

/// Where the UI hands a new scene to the renderer (taken on the next frame's `prepare`).
pub type SceneSlot = Arc<Mutex<Option<GpuScene>>>;

/// Per-frame parameters.
pub struct ViewportCallback {
    /// Changes whenever the scene does; the slot holds the scene for a new key.
    pub key: u64,
    pub slot: SceneSlot,
    /// The same for the setup's symbols.
    pub symbols_key: u64,
    pub symbols_slot: SceneSlot,
    /// The same for the overlay (the selection highlight).
    pub overlay_key: u64,
    pub overlay_slot: SceneSlot,
    pub frame: Frame,
}

/// An uploaded layer and the key it was uploaded for.
#[derive(Default)]
struct Keyed {
    key: Option<u64>,
    layer: Layer,
}

impl Keyed {
    fn take(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, key: u64, slot: &SceneSlot) {
        if self.key == Some(key) {
            return;
        }
        if let Some(sc) = slot.lock().ok().and_then(|mut s| s.take()) {
            self.layer.upload(device, queue, &sc);
            self.key = Some(key);
        }
    }
}

struct Resources {
    pipelines: Pipelines,
    scene: Keyed,
    symbols: Keyed,
    overlay: Keyed,
    /// Where the model is drawn first, for a window pass without a depth buffer.
    offscreen: Option<Offscreen>,
}

/// Create the pipelines. Call once with the app's render state and its depth and MSAA settings.
/// Device errors are logged and kept in `errors` for the status bar (`ctx` is repainted so it
/// shows), replacing wgpu's default handler, which panics.
pub fn install(rs: &egui_wgpu::RenderState, depth_bits: u8, samples: u32, errors: GpuErrors, ctx: egui::Context) -> GpuTarget {
    report_errors(rs, errors, ctx);
    let t = GpuTarget { format: rs.target_format, depth: egui_wgpu::depth_format_from_bits(depth_bits, 0), samples };
    rs.renderer.write().callback_resources.insert(Resources::new(&rs.device, t));
    t
}

/// [`install`] for a window whose pass has no depth buffer (FieldCraft inside another app's
/// window): the model is drawn offscreen, with a depth buffer and MSAA of its own, then copied
/// into the window's pass over what egui drew there.
pub fn install_offscreen(rs: &egui_wgpu::RenderState, errors: GpuErrors, ctx: egui::Context) -> GpuTarget {
    report_errors(rs, errors, ctx);
    let t = GpuTarget { format: rs.target_format, depth: Some(OFFSCREEN_DEPTH), samples: OFFSCREEN_SAMPLES };
    let mut resources = Resources::new(&rs.device, t);
    resources.offscreen = Some(Offscreen::new(&rs.device, rs.target_format));
    rs.renderer.write().callback_resources.insert(resources);
    t
}

/// Device errors go to `errors` and the status bar, instead of wgpu's default handler, which panics.
fn report_errors(rs: &egui_wgpu::RenderState, errors: GpuErrors, ctx: egui::Context) {
    rs.device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
        let text: String = e.to_string().chars().take(MAX_ERROR_LEN).collect();
        log::error!("graphics device error: {text}");
        if let Ok(mut slot) = errors.lock() {
            *slot = Some(text);
        }
        ctx.request_repaint();
    }));
}

impl Resources {
    fn new(device: &wgpu::Device, t: GpuTarget) -> Self {
        Resources {
            pipelines: Pipelines::new(device, t),
            scene: Keyed::default(),
            symbols: Keyed::default(),
            overlay: Keyed::default(),
            offscreen: None,
        }
    }
}

/// The offscreen picture's depth format and MSAA samples ([`install_offscreen`]).
const OFFSCREEN_DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const OFFSCREEN_SAMPLES: u32 = 4;

/// Copies the offscreen picture, premultiplied (drawn over transparent black), into the
/// viewport's rectangle of the window's pass: a triangle over the viewport, one texel a pixel.
const BLIT_SHADER: &str = r#"
struct VOut { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex
fn vs(@builtin(vertex_index) i: u32) -> VOut {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var o: VOut;
    o.pos = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    o.uv = uv;
    return o;
}
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picked: sampler;
@fragment
fn fs(i: VOut) -> @location(0) vec4<f32> {
    return textureSample(picture, picked, i.uv);
}
"#;

/// The model's own colour, depth and MSAA targets, sized to the viewport, and the pipeline that
/// copies the picture into the window's pass.
struct Offscreen {
    format: wgpu::TextureFormat,
    blit: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    target: Option<Target>,
}

/// The targets for one viewport size, in physical pixels.
struct Target {
    size: [u32; 2],
    msaa: wgpu::TextureView,
    picture: wgpu::TextureView,
    depth: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

impl Offscreen {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("fc_blit"), source: wgpu::ShaderSource::Wgsl(BLIT_SHADER.into()) });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fc_blit"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("fc_blit"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let blit = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("fc_blit"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, ..Default::default() },
            // The window's pass: one sample, no depth.
            depth_stencil: None,
            multisample: wgpu::MultisampleState { count: 1, mask: !0, alpha_to_coverage_enabled: false },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("fc_blit"), ..Default::default() });
        Offscreen { format, blit, layout, sampler, target: None }
    }

    /// The targets for a `size` viewport, made again when it changes.
    fn target(&mut self, device: &wgpu::Device, size: [u32; 2]) -> &Target {
        if self.target.as_ref().is_none_or(|t| t.size != size) {
            let texture = |label: &str, format: wgpu::TextureFormat, samples: u32, usage: wgpu::TextureUsages| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some(label),
                        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                        mip_level_count: 1,
                        sample_count: samples,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage,
                        view_formats: &[],
                    })
                    .create_view(&Default::default())
            };
            let attachment = wgpu::TextureUsages::RENDER_ATTACHMENT;
            let picture = texture("fc_offscreen", self.format, 1, attachment | wgpu::TextureUsages::TEXTURE_BINDING);
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("fc_blit"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&picture) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            });
            self.target = Some(Target {
                size,
                msaa: texture("fc_offscreen_msaa", self.format, OFFSCREEN_SAMPLES, attachment),
                picture,
                depth: texture("fc_offscreen_depth", OFFSCREEN_DEPTH, OFFSCREEN_SAMPLES, attachment),
                bind,
            });
        }
        self.target.as_ref().expect("made above")
    }
}

impl egui_wgpu::CallbackTrait for ViewportCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(res) = resources.get_mut::<Resources>() else { return Vec::new() };
        res.scene.take(device, queue, self.key, &self.slot);
        res.symbols.take(device, queue, self.symbols_key, &self.symbols_slot);
        res.overlay.take(device, queue, self.overlay_key, &self.overlay_slot);
        res.pipelines.write_frame(queue, &self.frame);
        if let Some(offscreen) = res.offscreen.as_mut() {
            // The model into its own targets, depth tested, before the window's pass.
            let max = device.limits().max_texture_dimension_2d;
            let side = |px: f32| (px.round() as u32).clamp(1, max);
            let target = offscreen.target(device, [side(self.frame.size_px[0]), side(self.frame.size_px[1])]);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("fc_offscreen"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.msaa,
                    depth_slice: None,
                    resolve_target: Some(&target.picture),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Discard },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            res.pipelines.paint(&mut pass, &res.scene.layer, &res.symbols.layer, &res.overlay.layer);
        }
        Vec::new()
    }

    fn paint(&self, info: egui::PaintCallbackInfo, pass: &mut wgpu::RenderPass<'static>, resources: &egui_wgpu::CallbackResources) {
        let Some(res) = resources.get::<Resources>() else { return };
        let vp = info.viewport_in_pixels();
        if vp.width_px <= 0 || vp.height_px <= 0 {
            return;
        }
        pass.set_viewport(vp.left_px as f32, vp.top_px as f32, vp.width_px as f32, vp.height_px as f32, 0.0, 1.0);
        match res.offscreen.as_ref() {
            Some(offscreen) => {
                // The picture `prepare` drew, over the viewport.
                let Some(target) = offscreen.target.as_ref() else { return };
                pass.set_pipeline(&offscreen.blit);
                pass.set_bind_group(0, &target.bind, &[]);
                pass.draw(0..3, 0..1);
            }
            None => res.pipelines.paint(pass, &res.scene.layer, &res.symbols.layer, &res.overlay.layer),
        }
    }
}

#[cfg(test)]
mod tests {
    use egui_wgpu::CallbackTrait;
    use fieldcraft_engine::view::{self, Palette};
    use fieldcraft_gpu::capture::{self, Capturer};
    use fieldcraft_gpu::select::{self, Policy};
    use fieldcraft_render::{Orientation, StandardView};

    use super::*;

    /// The window draws what a headless capture draws, byte for byte: the sample model, its
    /// symbols and an overlay go through the window's paint callback (slots, `prepare`,
    /// `paint` with the viewport set) into the capture's offscreen pass, and the pixels equal
    /// [`Capturer::rgba`]'s. This pins the pipelines the window and the captures share since
    /// they moved into `fieldcraft-gpu`.
    #[test]
    fn the_window_draws_what_a_capture_draws() {
        let _turn = crate::gpu_turn();
        let cap = match Capturer::open(Policy::from_env().unwrap()) {
            Ok(Some(c)) => c,
            Ok(None) if select::gpu_required() => panic!("FIELDCRAFT_REQUIRE_GPU=1 but no GPU adapter"),
            Err(e) if select::gpu_required() => panic!("FIELDCRAFT_REQUIRE_GPU=1 but no GPU device: {e}"),
            Ok(None) => return eprintln!("no GPU adapter: skipped"),
            Err(e) => return eprintln!("no GPU device ({e}): skipped"),
        };
        let mut session = fieldcraft_engine::Session::default();
        session.execute("file.sample", &serde_json::json!({"name": "cantilever"})).unwrap();
        let (w, h) = (240u32, 160u32);
        let f = view::frame(&session, &Orientation::of(StandardView::Iso), w as usize, h as usize, &Palette::LIGHT, None);
        // The overlay: the first few faces again, as a selection highlight repeats them.
        let overlay = fieldcraft_render::Scene { tris: f.scene.tris.iter().take(40).cloned().collect(), ..Default::default() };
        assert!(!f.scene.tris.is_empty() && !overlay.tris.is_empty());

        let (device, queue, target) = cap.device();
        let mut resources = egui_wgpu::CallbackResources::default();
        resources.insert(Resources::new(device, target));
        let slot = |s: &fieldcraft_render::Scene| -> SceneSlot { Arc::new(Mutex::new(Some(GpuScene::from_scene(s, 1.0)))) };
        let cb = ViewportCallback {
            key: 1,
            slot: slot(&f.scene),
            symbols_key: 1,
            symbols_slot: slot(&f.symbols),
            overlay_key: 1,
            overlay_slot: slot(&overlay),
            frame: Frame::of(&f.cam, w as f32, h as f32, f.scene.radius),
        };
        let mut encoder = device.create_command_encoder(&Default::default());
        let screen = egui_wgpu::ScreenDescriptor { size_in_pixels: [w, h], pixels_per_point: 1.0 };
        assert!(cb.prepare(device, queue, &screen, &mut encoder, &mut resources).is_empty());
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w as f32, h as f32));
        let info = egui::PaintCallbackInfo { viewport: rect, clip_rect: rect, pixels_per_point: 1.0, screen_size_px: [w, h] };
        let drawn = cap.offscreen(w, h, |pass| cb.paint(info, pass, &resources)).unwrap();
        let window = capture::finish(&drawn, &f.scene, &[&f.symbols, &overlay], &f.cam, w, h).unwrap();

        let headless = cap.rgba(&f.scene, &[&f.symbols, &overlay], &f.cam, w, h).unwrap();
        assert_eq!(window.len(), (w * h * 4) as usize);
        assert!(window == headless, "the window's pixels differ from the capture's");
        // And the picture has the model in it, not only the background.
        let distinct: std::collections::HashSet<&[u8]> = window.chunks(4).collect();
        assert!(distinct.len() > 50, "{} colours", distinct.len());
    }
}
