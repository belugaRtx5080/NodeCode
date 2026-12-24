use crate::gpu_shaders::TILE_SHADER;
use crate::gpu_util::create_instance_pipeline;
use bytemuck::{Pod, Zeroable};
use eframe::{egui_wgpu, wgpu};

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct GpuTileInstance {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub color: [f32; 4],
    pub border: [f32; 4],
    pub tile_meta: [f32; 4],
    pub px_norm: [f32; 2],
}

pub fn create_tile_pipeline(
    device: &wgpu::Device,
    render_state: &egui_wgpu::RenderState,
) -> wgpu::RenderPipeline {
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
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 8, shader_location: 1 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 2 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 3 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 48, shader_location: 4 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 64, shader_location: 5 },
    ];
    create_instance_pipeline(
        device,
        render_state,
        &shader,
        &layout,
        "nodecode_gpu_tile_pipeline",
        std::mem::size_of::<GpuTileInstance>() as u64,
        &attributes,
    )
}
