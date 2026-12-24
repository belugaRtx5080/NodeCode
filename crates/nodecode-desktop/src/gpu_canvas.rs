use crate::glyph_atlas::{GlyphAtlas, ATLAS_SIZE};
use crate::gpu_shaders::GLYPH_SHADER;
use crate::gpu_tiles::{create_tile_pipeline, GpuTileInstance};
use crate::gpu_util::{create_instance_pipeline, upload_instances};
use bytemuck::{Pod, Zeroable};
use eframe::egui::{self, epaint::PaintCallbackInfo, Painter, Rect, Shape};
use eframe::{egui_wgpu, wgpu};


#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct GpuGlyphInstance {
    pub world_pos: [f32; 2],
    pub world_size: [f32; 2],
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
    pub color: [f32; 4],
}

struct GpuSceneResources {
    tile_pipeline: wgpu::RenderPipeline,
    tile_buffer: Option<wgpu::Buffer>,
    tile_capacity: usize,
    tile_count: u32,
    glyph_pipeline: wgpu::RenderPipeline,
    glyph_bind_group: wgpu::BindGroup,
    glyph_buffer: Option<wgpu::Buffer>,
    glyph_capacity: usize,
    glyph_count: u32,
    _glyph_texture: wgpu::Texture,
}

struct GpuSceneCallback {
    tiles: Vec<GpuTileInstance>,
    glyphs: Vec<GpuGlyphInstance>,
}

pub fn install(render_state: &egui_wgpu::RenderState) -> bool {
    let device = &render_state.device;
    let queue = &render_state.queue;
    let tile_pipeline = create_tile_pipeline(device, render_state);
    let atlas = GlyphAtlas::build();
    let glyph_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("nodecode_glyph_atlas"),
        size: wgpu::Extent3d {
            width: ATLAS_SIZE as u32,
            height: ATLAS_SIZE as u32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &glyph_texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &atlas.pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(ATLAS_SIZE as u32),
            rows_per_image: Some(ATLAS_SIZE as u32),
        },
        wgpu::Extent3d {
            width: ATLAS_SIZE as u32,
            height: ATLAS_SIZE as u32,
            depth_or_array_layers: 1,
        },
    );
    let glyph_view = glyph_texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("nodecode_glyph_sampler"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::FilterMode::Nearest,
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        ..Default::default()
    });
    let glyph_bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("nodecode_glyph_bind_layout"),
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
    let glyph_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("nodecode_glyph_bind_group"),
        layout: &glyph_bind_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&glyph_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    });
    let glyph_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("nodecode_gpu_glyph_shader"),
        source: wgpu::ShaderSource::Wgsl(GLYPH_SHADER.into()),
    });
    let glyph_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("nodecode_gpu_glyph_layout"),
        bind_group_layouts: &[&glyph_bind_layout],
        push_constant_ranges: &[],
    });
    let glyph_attributes = [
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 8, shader_location: 1 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 16, shader_location: 2 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 24, shader_location: 3 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 4 },
    ];
    let glyph_pipeline = create_instance_pipeline(
        device,
        render_state,
        &glyph_shader,
        &glyph_layout,
        "nodecode_gpu_glyph_pipeline",
        std::mem::size_of::<GpuGlyphInstance>() as u64,
        &glyph_attributes,
    );
    let resources = GpuSceneResources {
        tile_pipeline,
        tile_buffer: None,
        tile_capacity: 0,
        tile_count: 0,
        glyph_pipeline,
        glyph_bind_group,
        glyph_buffer: None,
        glyph_capacity: 0,
        glyph_count: 0,
        _glyph_texture: glyph_texture,
    };
    let mut renderer = render_state.renderer.write();
    renderer.callback_resources.insert(resources);
    true
}

impl egui_wgpu::CallbackTrait for GpuSceneCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &egui_wgpu::ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(resources) = callback_resources.get_mut::<GpuSceneResources>() else {
            return Vec::new();
        };
        upload_instances(
            device,
            queue,
            &self.tiles,
            &mut resources.tile_buffer,
            &mut resources.tile_capacity,
            "nodecode_gpu_tile_instances",
        );
        resources.tile_count = self.tiles.len() as u32;
        upload_instances(
            device,
            queue,
            &self.glyphs,
            &mut resources.glyph_buffer,
            &mut resources.glyph_capacity,
            "nodecode_gpu_glyph_instances",
        );
        resources.glyph_count = self.glyphs.len() as u32;
        Vec::new()
    }

    fn paint(
        &self,
        _info: PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(resources) = callback_resources.get::<GpuSceneResources>() else {
            return;
        };
        if resources.tile_count > 0 {
            if let Some(buffer) = resources.tile_buffer.as_ref() {
                render_pass.set_pipeline(&resources.tile_pipeline);
                render_pass.set_vertex_buffer(0, buffer.slice(..));
                render_pass.draw(0..6, 0..resources.tile_count);
            }
        }
        if resources.glyph_count > 0 {
            if let Some(buffer) = resources.glyph_buffer.as_ref() {
                render_pass.set_pipeline(&resources.glyph_pipeline);
                render_pass.set_bind_group(0, &resources.glyph_bind_group, &[]);
                render_pass.set_vertex_buffer(0, buffer.slice(..));
                render_pass.draw(0..6, 0..resources.glyph_count);
            }
        }
    }
}

pub fn paint_scene(
    painter: &Painter,
    rect: Rect,
    tiles: Vec<GpuTileInstance>,
    glyphs: Vec<GpuGlyphInstance>,
) {
    if (tiles.is_empty() && glyphs.is_empty()) || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let callback = GpuSceneCallback { tiles, glyphs };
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
