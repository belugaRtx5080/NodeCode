use bytemuck::{Pod, Zeroable};
use eframe::egui::{self, epaint::PaintCallbackInfo, Painter, Rect, Shape};
use eframe::{egui_wgpu, wgpu};

const TILE_SHADER: &str = r#"
struct InstanceIn {
    @location(0) pos: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) tile_meta: vec2<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) tile_meta: vec2<f32>,
    @location(3) aspect: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, inst: InstanceIn) -> VertexOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0)
    );
    let c = corners[vi];
    let p = inst.pos + c * inst.size;
    var out: VertexOut;
    out.clip = vec4<f32>(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    out.uv = c;
    out.color = inst.color;
    out.tile_meta = inst.tile_meta;
    out.aspect = max(inst.size.x, 0.0001) / max(inst.size.y, 0.0001);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let seed = in.tile_meta.x;
    let selected = in.tile_meta.y;
    let rows = 10.0 + floor(fract(seed * 0.6180339) * 14.0);
    let scan = fract(in.uv.y * rows + seed * 3.17);
    let line = smoothstep(0.30, 0.46, scan) * (1.0 - smoothstep(0.62, 0.82, scan));
    let hatch = step(0.68, fract((in.uv.x * in.aspect + in.uv.y) * (6.0 + fract(seed) * 10.0)));
    let density = 0.45 + 0.55 * fract(seed * 7.31);
    let pattern = (line * 0.65 + hatch * 0.35) * density;
    var col = in.color.rgb * (0.72 + pattern * 0.60);
    let edge_x = min(in.uv.x, 1.0 - in.uv.x);
    let edge_y = min(in.uv.y, 1.0 - in.uv.y);
    let edge = min(edge_x * in.aspect, edge_y);
    let border = step(edge, 0.04);
    let hi = in.color.rgb * 1.35 + vec3<f32>(0.04, 0.045, 0.05);
    col = mix(col, hi, border * (0.50 + 0.50 * selected));
    let alpha = clamp(in.color.a * (0.88 + 0.12 * selected), 0.0, 1.0);
    return vec4<f32>(min(col, vec3<f32>(1.0)), alpha);
}
"#;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct GpuTileInstance {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub color: [f32; 4],
    pub density_seed: f32,
    pub selected: f32,
}

pub struct GpuTileResources {
    pipeline: wgpu::RenderPipeline,
    buffer: Option<wgpu::Buffer>,
    capacity: usize,
    count: u32,
}

pub struct GpuTileCallback {
    instances: Vec<GpuTileInstance>,
}

pub fn install(render_state: &egui_wgpu::RenderState) -> bool {
    let device = &render_state.device;
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("nodecode_gpu_tile_shader"),
        source: wgpu::ShaderSource::Wgsl(TILE_SHADER.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("nodecode_gpu_tile_layout"),
        bind_group_layouts: &[],
        push_constant_ranges: &[],
    });
    let attributes = [
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: 0,
            shader_location: 0,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: 8,
            shader_location: 1,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x4,
            offset: 16,
            shader_location: 2,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: 32,
            shader_location: 3,
        },
    ];
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("nodecode_gpu_tile_pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuTileInstance>() as wgpu::BufferAddress,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &attributes,
            }],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: render_state.target_format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    });
    let resources = GpuTileResources {
        pipeline,
        buffer: None,
        capacity: 0,
        count: 0,
    };
    let mut renderer = render_state.renderer.write();
    renderer.callback_resources.insert(resources);
    true
}

impl egui_wgpu::CallbackTrait for GpuTileCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &egui_wgpu::ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(resources) = callback_resources.get_mut::<GpuTileResources>() else {
            return Vec::new();
        };
        let bytes: &[u8] = bytemuck::cast_slice(&self.instances);
        if bytes.is_empty() {
            resources.count = 0;
            return Vec::new();
        }
        if resources.capacity < bytes.len() {
            let cap = bytes.len().max(4096).next_power_of_two();
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("nodecode_gpu_tile_instances"),
                size: cap as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            resources.buffer = Some(buffer);
            resources.capacity = cap;
        }
        if let Some(buffer) = resources.buffer.as_ref() {
            queue.write_buffer(buffer, 0, bytes);
        }
        resources.count = self.instances.len() as u32;
        Vec::new()
    }

    fn paint(
        &self,
        _info: PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(resources) = callback_resources.get::<GpuTileResources>() else {
            return;
        };
        if resources.count == 0 {
            return;
        }
        let Some(buffer) = resources.buffer.as_ref() else {
            return;
        };
        render_pass.set_pipeline(&resources.pipeline);
        render_pass.set_vertex_buffer(0, buffer.slice(..));
        render_pass.draw(0..6, 0..resources.count);
    }
}

pub fn paint_instances(painter: &Painter, rect: Rect, instances: Vec<GpuTileInstance>) {
    if instances.is_empty() || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let callback = GpuTileCallback { instances };
    let paint_callback = egui_wgpu::Callback::new_paint_callback(rect, callback);
    painter.add(Shape::Callback(paint_callback));
}

pub fn normalized_color(color: egui::Color32, alpha: f32) -> [f32; 4] {
    [
        color.r() as f32 / 255.0,
        color.g() as f32 / 255.0,
        color.b() as f32 / 255.0,
        alpha,
    ]
}

pub fn density_seed(idx: usize, bytes: u64, lines: u64) -> f32 {
    let mixed = bytes.wrapping_mul(2654435761)
        ^ lines.wrapping_mul(40503)
        ^ (idx as u64).wrapping_mul(97);
    ((mixed & 0xFFFF) as f32) / 65535.0
}
