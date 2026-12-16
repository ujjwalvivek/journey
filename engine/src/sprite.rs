/**--------------------------------------------------------------------------------
 *!  2D sprite rendering system with sprite sheet support.
 *?  Supports:
 *?  - Instanced rendering for performance
 *?  - Sprite sheets with UV coordinates
 *?  - Color tinting
 *?  - Multiple textures
 *--------------------------------------------------------------------------------**/
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use wgpu::util::DeviceExt;

use crate::camera::Camera;
use crate::texture::Texture;

const MAX_SPRITES: usize = 65_536;

//? GPU blend mode for sprite rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlendMode {
    #[default]
    Alpha,
    Additive,
}

impl BlendMode {
    const DRAW_ORDER: [Self; 2] = [Self::Alpha, Self::Additive];
}

//? Coarse sprite layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderLayer {
    Background,
    #[default]
    World,
    Effects,
    //? Over everything in the world and under the words: the painted backs of menus.
    Overlay,
    Debug,
}

impl RenderLayer {
    const DRAW_ORDER: [Self; 5] = [
        Self::Background,
        Self::World,
        Self::Effects,
        Self::Overlay,
        Self::Debug,
    ];
}

//? A rectangle defining a region (screen coordinates or sprite sheet).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    //? Create a rect from position and size vectors.
    pub fn from_pos_size(pos: Vec2, size: Vec2) -> Self {
        Self {
            x: pos.x,
            y: pos.y,
            w: size.x,
            h: size.y,
        }
    }
}

//? A sprite instance (position, size, color, UV).
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct SpriteInstance {
    position: [f32; 2],
    scale: [f32; 2],
    color: [f32; 4],
    uv_offset: [f32; 2], //* Top-left UV
    uv_size: [f32; 2],   //* UV width/height
    //* Turned sprites only, zero otherwise: cosine, sine, and the source's size in pixels.
    turn: [f32; 4],
    //* The point it turns about: in the box it is drawn in, and in the source.
    pivot: [f32; 4],
}

impl SpriteInstance {
    pub fn new(
        position: Vec2,
        scale: Vec2,
        color: [f32; 4],
        uv_offset: Vec2,
        uv_size: Vec2,
    ) -> Self {
        Self {
            position: position.to_array(),
            scale: scale.to_array(),
            color,
            uv_offset: uv_offset.to_array(),
            uv_size: uv_size.to_array(),
            turn: [0.0; 4],
            pivot: [0.0; 4],
        }
    }
}

//? How a sprite is turned. Its position and size are then the upright box round it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    //* Clockwise, in radians.
    pub angle: f32,
    pub in_box: Vec2,
    pub in_source: Vec2,
}

//? High-level sprite data (user-facing).
pub struct Sprite {
    pub position: Vec2,
    pub size: Vec2,
    pub color: [f32; 4],
    pub source_rect: Option<Rect>, //* Sprite sheet region (pixel coords)
    pub flip_x: bool,
    pub texture_id: usize, //* Which texture to use (0 = white pixel for rects)
    pub blend_mode: BlendMode,
    pub layer: RenderLayer,
    pub turn: Option<Turn>,
}

//? User-facing sprite definition with various builder methods.
impl Sprite {
    pub fn new(position: Vec2, size: Vec2, color: [f32; 4]) -> Self {
        Self {
            position,
            size,
            color,
            source_rect: None,
            flip_x: false,
            texture_id: 0, //* Default to white pixel
            blend_mode: BlendMode::Alpha,
            layer: RenderLayer::World,
            turn: None,
        }
    }

    //? A piece of a sheet turned about `pivot` (in pixels of `source`), which lands at `at`.
    //? It is sampled once for every whole pixel of the world, so however it is turned its
    //? pixels stay on the same grid as everyone else's.
    pub fn turned(at: Vec2, source: Rect, pivot: Vec2, angle: f32, color: [f32; 4]) -> Self {
        let (s, c) = angle.sin_cos();
        let corners = [
            Vec2::ZERO,
            Vec2::new(source.w, 0.0),
            Vec2::new(0.0, source.h),
            Vec2::new(source.w, source.h),
        ]
        .map(|q| {
            let d = q - pivot;
            at + Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c)
        });
        let low = corners.iter().fold(Vec2::MAX, |m, q| m.min(*q)).floor();
        let high = corners.iter().fold(Vec2::MIN, |m, q| m.max(*q)).ceil();
        let mut sprite = Self::new(low, high - low, color).with_source(source);
        sprite.turn = Some(Turn {
            angle,
            in_box: at - low,
            in_source: pivot,
        });
        sprite
    }

    pub fn with_source(mut self, rect: Rect) -> Self {
        self.source_rect = Some(rect);
        self
    }

    pub fn with_flip(mut self, flip_x: bool) -> Self {
        self.flip_x = flip_x;
        self
    }

    pub fn with_texture_id(mut self, texture_id: usize) -> Self {
        self.texture_id = texture_id;
        self
    }

    pub fn with_blend_mode(mut self, blend_mode: BlendMode) -> Self {
        self.blend_mode = blend_mode;
        self
    }

    pub fn with_layer(mut self, layer: RenderLayer) -> Self {
        self.layer = layer;
        self
    }

    //? Convert high-level Sprite to low-level SpriteInstance for rendering.
    //* Calculates UV coordinates based on source_rect and texture size,
    //* and applies horizontal flip by negating scale.
    fn to_instance(&self, texture_width: f32, texture_height: f32) -> SpriteInstance {
        let (uv_offset, uv_size) = if let Some(src) = self.source_rect {
            //? Convert pixel coordinates to UV (0.0-1.0)
            let u = src.x / texture_width;
            let v = src.y / texture_height;
            let uw = src.w / texture_width;
            let vh = src.h / texture_height;
            (Vec2::new(u, v), Vec2::new(uw, vh))
        } else {
            //* Use full texture
            (Vec2::ZERO, Vec2::ONE)
        };

        //? Flip horizontally by mirroring the UV: start sampling from the RIGHT edge
        //? of the frame and walk left (negative uv_size.x). This keeps scale always
        //? positive and position always top-left, so callers never need to pre-shift
        //? the anchor and thus eliminating the ghost/teleport double-offset problem.
        let (uv_offset, uv_size) = if self.flip_x {
            (
                Vec2::new(uv_offset.x + uv_size.x, uv_offset.y),
                Vec2::new(-uv_size.x, uv_size.y),
            )
        } else {
            (uv_offset, uv_size)
        };

        let mut instance =
            SpriteInstance::new(self.position, self.size, self.color, uv_offset, uv_size);
        if let (Some(t), Some(src)) = (self.turn, self.source_rect) {
            let (s, c) = t.angle.sin_cos();
            instance.turn = [c, s, src.w, src.h];
            instance.pivot = [t.in_box.x, t.in_box.y, t.in_source.x, t.in_source.y];
        }
        instance
    }
}

struct RectBatchRange {
    layer: RenderLayer,
    blend_mode: BlendMode,
    range: std::ops::Range<u32>,
}

struct TextureBatchRange {
    layer: RenderLayer,
    blend_mode: BlendMode,
    texture_id: usize,
    range: std::ops::Range<u32>,
}

//? Sprite rendering system.
pub struct SpriteRenderer {
    pipeline: wgpu::RenderPipeline,
    additive_pipeline: wgpu::RenderPipeline,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    texture_bind_group_layout: wgpu::BindGroupLayout,
    #[allow(dead_code)]
    default_texture: Texture,
    default_bind_group: wgpu::BindGroup,
    rect_instance_buffer: wgpu::Buffer,
    rect_instance_data: Vec<SpriteInstance>,
    sprite_instance_buffer: wgpu::Buffer,
    sprite_instance_data: Vec<SpriteInstance>,

    //? Pre-uploaded batch ranges: (texture_id, start_instance..end_instance)
    rect_batch_ranges: Vec<RectBatchRange>,
    texture_batch_ranges: Vec<TextureBatchRange>,

    //? Reusable per-frame texture batch map (avoids heap alloc each frame).
    texture_batches: Vec<Vec<SpriteInstance>>,
}

impl SpriteRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        camera: &Camera,
    ) -> Self {
        //? Create default 1x1 white pixel texture
        let default_texture = Texture::white_pixel(device, queue);

        //? Camera uniform buffer
        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Uniform Buffer"),
            contents: bytemuck::cast_slice(&[*camera.uniform()]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        //? Camera bind group layout
        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Camera Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        //? Camera bind group
        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera Bind Group"),
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        //? Texture bind group layout (for both default and custom textures)
        let texture_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Sprite Texture Bind Group Layout"),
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

        //? Default bind group for the white pixel texture (used for rects)
        let default_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Default Sprite Texture Bind Group"),
            layout: &texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&default_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&default_texture.sampler),
                },
            ],
        });

        //? Instance buffers
        let rect_instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Rect Instance Buffer"),
            size: (MAX_SPRITES * std::mem::size_of::<SpriteInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let sprite_instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Sprite Instance Buffer"),
            size: (MAX_SPRITES * std::mem::size_of::<SpriteInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        //? Pipeline setup
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Sprite Shader"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!("../assets/shaders/shader_sprite.wgsl").into(),
            ),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Sprite Pipeline Layout"),
            bind_group_layouts: &[&camera_bind_group_layout, &texture_bind_group_layout],
            push_constant_ranges: &[],
        });

        //? Create render pipeline with instancing and texture support
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Sprite Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<SpriteInstance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    //? The first 8 bytes of the SpriteInstance struct are interpreted as a vec2 for position,
                    //? the next 8 bytes as a vec2 for scale, the next 16 bytes as a vec4 for color, and so on.
                    //? The shader will read these attributes from the vertex buffer when rendering each instance.
                    attributes: &[
                        //* Position
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        //* Scale
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 8,
                            shader_location: 1,
                        },
                        //* Color
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 16,
                            shader_location: 2,
                        },
                        //* UV Offset
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 32,
                            shader_location: 3,
                        },
                        //* UV Size
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 40,
                            shader_location: 4,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 48,
                            shader_location: 5,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 64,
                            shader_location: 6,
                        },
                    ],
                }],
                compilation_options: Default::default(),
            },
            //? Fragment state with alpha blending for transparency
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            //? Primitive state for triangle list (two triangles per sprite)
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let vertex_buffer_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<SpriteInstance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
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
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: 40,
                    shader_location: 4,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 48,
                    shader_location: 5,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: 64,
                    shader_location: 6,
                },
            ],
        };

        //? Additive blend pipeline: src color adds to dest (glow effects)
        let additive_blend = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };

        let additive_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Sprite Additive Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[vertex_buffer_layout],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(additive_blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        //? Return the initialized SpriteRenderer
        Self {
            pipeline,
            additive_pipeline,
            camera_buffer,
            camera_bind_group,
            texture_bind_group_layout,
            default_texture,
            default_bind_group,
            rect_instance_buffer,
            rect_instance_data: Vec::with_capacity(MAX_SPRITES),
            sprite_instance_buffer,
            sprite_instance_data: Vec::with_capacity(MAX_SPRITES),
            rect_batch_ranges: Vec::new(),
            texture_batch_ranges: Vec::new(),
            texture_batches: Vec::new(),
        }
    }

    //? Create a bind group for a custom texture.
    pub fn create_texture_bind_group(
        &self,
        device: &wgpu::Device,
        texture: &Texture,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Custom Sprite Texture Bind Group"),
            layout: &self.texture_bind_group_layout,
            //? Bind the provided texture's view and sampler to the bind group for use in the shader.
            //? This allows the shader to sample from this texture when rendering sprites that use it.
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&texture.sampler),
                },
            ],
        })
    }

    //? Update camera uniform (call after camera.resize()).
    pub fn update_camera(&self, queue: &wgpu::Queue, camera: &Camera) {
        queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[*camera.uniform()]),
        );
    }

    //? Prepare sprites for rendering: batch by texture and blend mode, upload once.
    pub fn prepare(
        &mut self,
        queue: &wgpu::Queue,
        sprites: &[Sprite],
        texture_sizes: &[(f32, f32)],
    ) {
        self.rect_instance_data.clear();
        self.sprite_instance_data.clear();
        self.rect_batch_ranges.clear();
        self.texture_batch_ranges.clear();

        //? Clear and reuse per-texture batch vectors (avoids HashMap alloc each frame)
        for batch in &mut self.texture_batches {
            batch.clear();
        }

        if sprites.len() > MAX_SPRITES {
            log::warn!(
                "Sprite overflow: {} submitted, capped at {}",
                sprites.len(),
                MAX_SPRITES
            );
        }

        let sprites = &sprites[..sprites.len().min(MAX_SPRITES)];

        //? Coarse contract: layers draw in order; within each layer, alpha draws
        //? before additive. Texture sprites are still batched by texture ID.
        for layer in RenderLayer::DRAW_ORDER {
            for blend_mode in BlendMode::DRAW_ORDER {
                let rect_start = self.rect_instance_data.len() as u32;
                for sprite in sprites.iter().filter(|sprite| {
                    sprite.layer == layer
                        && sprite.blend_mode == blend_mode
                        && sprite.source_rect.is_none()
                }) {
                    self.rect_instance_data.push(sprite.to_instance(1.0, 1.0));
                }

                let rect_end = self.rect_instance_data.len() as u32;
                if rect_start < rect_end {
                    self.rect_batch_ranges.push(RectBatchRange {
                        layer,
                        blend_mode,
                        range: rect_start..rect_end,
                    });
                }

                for batch in &mut self.texture_batches {
                    batch.clear();
                }

                for sprite in sprites.iter().filter(|sprite| {
                    sprite.layer == layer
                        && sprite.blend_mode == blend_mode
                        && sprite.source_rect.is_some()
                }) {
                    let (tex_width, tex_height) = texture_sizes
                        .get(sprite.texture_id)
                        .copied()
                        .unwrap_or((1.0, 1.0));

                    if sprite.texture_id >= self.texture_batches.len() {
                        self.texture_batches
                            .resize_with(sprite.texture_id + 1, Vec::new);
                    }
                    self.texture_batches[sprite.texture_id]
                        .push(sprite.to_instance(tex_width, tex_height));
                }

                for (texture_id, instances) in self.texture_batches.iter().enumerate() {
                    if instances.is_empty() {
                        continue;
                    }

                    let start = self.sprite_instance_data.len() as u32;
                    self.sprite_instance_data.extend_from_slice(instances);
                    self.texture_batch_ranges.push(TextureBatchRange {
                        layer,
                        blend_mode,
                        texture_id,
                        range: start..self.sprite_instance_data.len() as u32,
                    });
                }
            }
        }

        //? Upload rect instances
        if !self.rect_instance_data.is_empty() {
            queue.write_buffer(
                &self.rect_instance_buffer,
                0,
                bytemuck::cast_slice(&self.rect_instance_data),
            );
        }

        if !self.sprite_instance_data.is_empty() {
            queue.write_buffer(
                &self.sprite_instance_buffer,
                0,
                bytemuck::cast_slice(&self.sprite_instance_data),
            );
        }
    }

    //? Render all prepared sprites with multiple texture bind groups.
    //? Alpha-blended sprites first, then additive-blended sprites.
    //? All buffer uploads happen in prepare(); this only binds and draws.
    pub fn render_multi<'rpass>(
        &'rpass self,
        render_pass: &mut wgpu::RenderPass<'rpass>,
        bind_groups: &'rpass [wgpu::BindGroup],
    ) {
        render_pass.set_bind_group(0, &self.camera_bind_group, &[]);

        if !self.sprite_instance_data.is_empty() {
            render_pass.set_vertex_buffer(0, self.sprite_instance_buffer.slice(..));
        }

        for layer in RenderLayer::DRAW_ORDER {
            for blend_mode in BlendMode::DRAW_ORDER {
                let pipeline = match blend_mode {
                    BlendMode::Alpha => &self.pipeline,
                    BlendMode::Additive => &self.additive_pipeline,
                };

                render_pass.set_pipeline(pipeline);

                if self
                    .rect_batch_ranges
                    .iter()
                    .any(|batch| batch.layer == layer && batch.blend_mode == blend_mode)
                {
                    render_pass.set_bind_group(1, &self.default_bind_group, &[]);
                    render_pass.set_vertex_buffer(0, self.rect_instance_buffer.slice(..));

                    for batch in self
                        .rect_batch_ranges
                        .iter()
                        .filter(|batch| batch.layer == layer && batch.blend_mode == blend_mode)
                    {
                        render_pass.draw(0..6, batch.range.clone());
                    }
                }

                if self
                    .texture_batch_ranges
                    .iter()
                    .any(|batch| batch.layer == layer && batch.blend_mode == blend_mode)
                {
                    render_pass.set_vertex_buffer(0, self.sprite_instance_buffer.slice(..));

                    for batch in self
                        .texture_batch_ranges
                        .iter()
                        .filter(|batch| batch.layer == layer && batch.blend_mode == blend_mode)
                    {
                        let bind_group = bind_groups
                            .get(batch.texture_id)
                            .unwrap_or(&self.default_bind_group);

                        render_pass.set_bind_group(1, bind_group, &[]);
                        render_pass.draw(0..6, batch.range.clone());
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_sprite_keeps_its_pivot_and_stays_on_whole_pixels() {
        let source = Rect::new(8.0, 4.0, 40.0, 20.0);
        let at = Vec2::new(100.25, 60.5);
        for angle in [0.0f32, 0.3, -1.2, 3.0] {
            let sprite = Sprite::turned(at, source, Vec2::new(20.0, 0.0), angle, [1.0; 4]);
            let turn = sprite.turn.unwrap();
            assert_eq!(sprite.position, sprite.position.floor());
            assert_eq!(sprite.size, sprite.size.ceil());
            assert!((sprite.position + turn.in_box - at).length() < 1e-4);
            //* The far corner is inside the box.
            let (s, c) = angle.sin_cos();
            let corner = at + Vec2::new(20.0 * c - 20.0 * s, 20.0 * s + 20.0 * c);
            let high = sprite.position + sprite.size;
            assert!(corner.cmpge(sprite.position).all() && corner.cmple(high).all());
        }
        assert_eq!(
            Sprite::new(at, at, [1.0; 4]).to_instance(1.0, 1.0).turn,
            [0.0; 4]
        );
    }
}
