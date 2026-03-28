use anyhow::{anyhow, Result};
use std::sync::Arc;
use wgpu::*;

pub struct WgpuRenderer {
    device: Arc<Device>,
    queue: Arc<Queue>,
    pipeline: RenderPipeline,
    bind_group_layout: BindGroupLayout,
    y_texture: Texture,
    u_texture: Texture,
    v_texture: Texture,
    sampler: Sampler,
    width: u32,
    height: u32,
}

impl WgpuRenderer {
    pub fn new(device: Arc<Device>, queue: Arc<Queue>, width: u32, height: u32) -> Result<Self> {
        let shader = device.create_shader_module(include_wgsl!("shader.wgsl"));
        
        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("YUV Bind Group Layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0, visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture { multisampled: false, view_dimension: TextureViewDimension::D2, sample_type: TextureSampleType::Float { filterable: true } },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1, visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
                // Repeat for U and V...
                BindGroupLayoutEntry {
                    binding: 2, visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture { multisampled: false, view_dimension: TextureViewDimension::D2, sample_type: TextureSampleType::Float { filterable: true } },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 3, visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 4, visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture { multisampled: false, view_dimension: TextureViewDimension::D2, sample_type: TextureSampleType::Float { filterable: true } },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 5, visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("YUV Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader, entry_point: "vs_main", buffers: &[],
            },
            fragment: Some(FragmentState {
                module: &shader, entry_point: "fs_main", targets: &[Some(ColorTargetState { format: TextureFormat::Bgra8Unorm, blend: Some(BlendState::REPLACE), write_mask: ColorWrites::ALL })],
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            multiview: None,
        });

        let y_texture = Self::create_texture(&device, width, height, "Y Texture");
        let u_texture = Self::create_texture(&device, width / 2, height / 2, "U Texture");
        let v_texture = Self::create_texture(&device, width / 2, height / 2, "V Texture");
        
        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });

        Ok(Self {
            device, queue, pipeline, bind_group_layout, 
            y_texture, u_texture, v_texture, sampler, width, height
        })
    }

    fn create_texture(device: &Device, width: u32, height: u32, label: &str) -> Texture {
        device.create_texture(&TextureDescriptor {
            label: Some(label),
            size: Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        })
    }

    pub fn update_frame(&mut self, y: &[u8], u: &[u8], v: &[u8]) {
        self.queue.write_texture(
            ImageCopyTexture { texture: &self.y_texture, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
            y, ImageDataLayout { offset: 0, bytes_per_row: Some(self.width), rows_per_image: Some(self.height) },
            Extent3d { width: self.width, height: self.height, depth_or_array_layers: 1 }
        );
        // Similarly for U and V (half width/height)
    }
}
