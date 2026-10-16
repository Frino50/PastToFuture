//! Rendu par instanciation, portage de `flash-toolkit/runtime/renderer.ts` sur wgpu : chaque
//! pièce (morceau d'unité, tuile de décor, lettre…) est un quad texturé décrit par 40 octets
//! (matrice 2×3, région de la page, couleurs, page). Les pages forment deux tableaux de
//! textures : les planches BC7 d'abord, puis les images RGBA ; tout l'écran = un appel de dessin.

use bytemuck::{Pod, Zeroable};

use crate::atlas::{PlacedSheet, Sheet};

/// Une pièce : matrice Flash (a b c d tx ty), puis uv0 et uv1 (u16 × 2), couleur multipliée
/// (RGBA8), couleur ajoutée (RGB8) et numéro de page (6 bits) avec sa forme (2 bits, voir
/// `SOLID` et `ELLIPSE` : formes de l'interface ; la couleur ajoutée sert alors au flou).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Instance {
    pub m: [f32; 6],
    pub uv0: u32,
    pub uv1: u32,
    pub mul: u32,
    pub add: u32,
}

/// Forme : pièce d'une couleur unie (sans texture).
pub const SOLID: u32 = 64;
/// Forme : ellipse inscrite dans la pièce (image découpée en rond, disque).
pub const ELLIPSE: u32 = 128;

/// Monde → écran : échelle et décalage en coordonnées normalisées (−1..1).
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub sx: f32,
    pub sy: f32,
    pub ox: f32,
    pub oy: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view: [f32; 4],
    split: f32,
    _pad: [f32; 3],
}

const SHADER: &str = r#"
struct Uniforms { view: vec4<f32>, split: f32, pad0: f32, pad1: f32, pad2: f32 };
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var t_bc7: texture_2d_array<f32>;
@group(0) @binding(2) var t_rgba: texture_2d_array<f32>;
@group(0) @binding(3) var samp: sampler;

struct In {
  @builtin(vertex_index) vi: u32,
  @location(0) m0: vec4<f32>,
  @location(1) m1: vec2<f32>,
  @location(2) uv: vec4<f32>,
  @location(3) mul: vec4<f32>,
  @location(4) add: vec4<f32>,
};
struct Out {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) @interpolate(flat) page: f32,
  @location(2) mul: vec4<f32>,
  @location(3) add: vec3<f32>,
  @location(4) @interpolate(flat) shape: u32,
  @location(5) q: vec2<f32>,
};

@vertex fn vs(i: In) -> Out {
  // quad unité en bande : (0,0) (1,0) (0,1) (1,1)
  let q = vec2<f32>(f32(i.vi & 1u), f32(i.vi >> 1u));
  let w = vec2<f32>(i.m0.x * q.x + i.m0.z * q.y + i.m1.x, i.m0.y * q.x + i.m0.w * q.y + i.m1.y);
  var o: Out;
  o.pos = vec4<f32>(w * u.view.xy + u.view.zw, 0.0, 1.0);
  o.uv = mix(i.uv.xy, i.uv.zw, q);
  let p = u32(round(i.add.a * 255.0));
  o.page = f32(p & 63u);
  o.shape = p >> 6u;
  o.mul = i.mul;
  o.add = i.add.rgb;
  o.q = q;
  return o;
}

@fragment fn fs(o: Out) -> @location(0) vec4<f32> {
  // les deux lectures se font toujours (mipmaps valables), on garde la bonne ; texture prémultipliée
  let layer = i32(o.page + 0.5);
  let c = textureSample(t_bc7, samp, o.uv, max(layer, 0));
  let r = textureSample(t_rgba, samp, o.uv, max(layer - i32(u.split + 0.5), 0));
  var t = select(r, c, o.page < u.split - 0.5);
  // formes de l'interface : disque ou rectangle, bord net (lissé sur un pixel) ou flou (add.rg :
  // largeur du flou, en fraction de la pièce) ; SOLID : sans texture
  let e = length(o.q * 2.0 - 1.0);
  let fe = fwidth(e);
  var add = o.add;
  if (o.shape != 0u) {
    let soft = o.add.rg;
    add = vec3<f32>(0.0);
    var cov = 1.0;
    if ((o.shape & 2u) != 0u) {
      cov = select(clamp((1.0 - e) / max(fe, 1e-5) + 0.5, 0.0, 1.0), 1.0 - smoothstep(1.0 - soft.x, 1.0, e), soft.x > 0.0);
    } else {
      let ex = select(1.0, smoothstep(0.0, soft.x, o.q.x) * smoothstep(0.0, soft.x, 1.0 - o.q.x), soft.x > 0.0);
      let ey = select(1.0, smoothstep(0.0, soft.y, o.q.y) * smoothstep(0.0, soft.y, 1.0 - o.q.y), soft.y > 0.0);
      cov = ex * ey;
    }
    if ((o.shape & 1u) != 0u) {
      t = vec4<f32>(1.0);
    }
    t = t * cov;
  }
  let rgb = t.rgb * o.mul.rgb + add * t.a;
  let a = t.a * o.mul.a;
  return vec4<f32>(rgb * o.mul.a, a);
}
"#;

pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    instances: wgpu::Buffer,
    capacity: usize,
    split: f32,
    /// pages RGBA (images décodées ou générées), où l'on peut écrire en cours de jeu
    rgba: wgpu::Texture,
    /// la carte lit le BC7 ; sinon les pages BC7 sont décodées à demi-résolution (`set_sheets`)
    bc7: bool,
    /// Pièces de l'image en cours, écrites par le dessin.
    pub data: Vec<Instance>,
}

impl Renderer {
    /// Fonctions demandées à la carte quand elle les a : le BC7 (planches et décors).
    pub fn wanted_features() -> wgpu::Features {
        wgpu::Features::TEXTURE_COMPRESSION_BC
    }

    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ew5"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let tex_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2Array,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ew5"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                tex_entry(1),
                tex_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ew5"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x2, 2 => Unorm16x4, 3 => Unorm8x4, 4 => Unorm8x4];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ew5"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ew5"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ew5 vue"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let capacity = 4096;
        let instances = Self::instance_buffer(&device, capacity);
        let empty_bc7 = Self::empty_texture(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        let empty_rgba = Self::empty_texture(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        let bind_group = Self::bind(&device, &layout, &uniforms, &empty_bc7, &empty_rgba, &sampler);
        let rgba = empty_rgba;
        let bc7 = device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
        Self {
            bc7,
            device,
            queue,
            format,
            pipeline,
            layout,
            sampler,
            uniforms,
            bind_group,
            instances,
            capacity,
            split: 0.0,
            rgba,
            data: Vec::new(),
        }
    }

    fn instance_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ew5 pièces"),
            size: (capacity * std::mem::size_of::<Instance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Pages d'un tableau de textures. WebGL2 devine la forme d'une texture à sa création : une
    /// seule page en ferait une texture simple, que le shader ne lirait pas comme un tableau.
    fn array_layers(device: &wgpu::Device, layers: u32) -> u32 {
        if device.adapter_info().backend == wgpu::Backend::Gl {
            layers.max(2)
        } else {
            layers
        }
    }

    fn empty_texture(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> wgpu::Texture {
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ew5 vide"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: Self::array_layers(device, 1),
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            t.as_image_copy(),
            &[0, 0, 0, 0],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        t
    }

    fn bind(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        uniforms: &wgpu::Buffer,
        bc7: &wgpu::Texture,
        rgba: &wgpu::Texture,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        let array = |t: &wgpu::Texture| {
            t.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            })
        };
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ew5"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&array(bc7)),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&array(rgba)),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// Crée les tableaux de textures et y copie chaque planche à sa place (setSheets) :
    /// pages 0 .. compressed - 1 en BC7 (5 niveaux de mipmap fournis par les fichiers), puis
    /// les pages RGBA (mipmaps calculés ici).
    pub fn set_sheets(&mut self, page: u32, layers: u32, compressed: u32, rgba_page: u32, sheets: &[PlacedSheet]) {
        let (device, queue) = (&self.device, &self.queue);
        let levels = 5u32;
        let bc7 = if compressed > 0 && !self.bc7 {
            Self::decoded_bc7_pages(device, queue, page, compressed, levels, sheets)
        } else if compressed > 0 {
            let t = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("ew5 pages BC7"),
                size: wgpu::Extent3d {
                    width: page,
                    height: page,
                    depth_or_array_layers: Self::array_layers(device, compressed),
                },
                mip_level_count: levels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Bc7RgbaUnorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            for sh in sheets {
                let Sheet::Bc7(tex) = &sh.sheet else { continue };
                for (m, data) in tex.levels.iter().enumerate().take(levels as usize) {
                    let (w, h) = (tex.pw >> m, tex.ph >> m);
                    if w < 4 || h < 4 {
                        break;
                    }
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &t,
                            mip_level: m as u32,
                            origin: wgpu::Origin3d {
                                x: sh.x >> m,
                                y: sh.y >> m,
                                z: sh.layer,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        data,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(w / 4 * 16),
                            rows_per_image: Some(h / 4),
                        },
                        wgpu::Extent3d {
                            width: w,
                            height: h,
                            depth_or_array_layers: 1,
                        },
                    );
                }
            }
            t
        } else {
            Self::empty_texture(device, queue, wgpu::TextureFormat::Rgba8Unorm)
        };
        let rgba_layers = layers.saturating_sub(compressed).max(1);
        let rgba_levels = 32 - rgba_page.leading_zeros();
        let rgba = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ew5 pages RGBA"),
            size: wgpu::Extent3d {
                width: rgba_page,
                height: rgba_page,
                depth_or_array_layers: Self::array_layers(device, rgba_layers),
            },
            mip_level_count: rgba_levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for sh in sheets {
            let Sheet::Rgba(im) = &sh.sheet else { continue };
            // chaque niveau de mipmap : moyenne de 2 × 2 pixels du précédent
            let (mut w, mut h, mut px) = (im.width, im.height, im.pixels.clone());
            for m in 0..rgba_levels {
                if w == 0 || h == 0 {
                    break;
                }
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &rgba,
                        mip_level: m,
                        origin: wgpu::Origin3d {
                            x: sh.x >> m,
                            y: sh.y >> m,
                            z: sh.layer - compressed,
                        },
                        aspect: wgpu::TextureAspect::All,
                    },
                    &px,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(w * 4),
                        rows_per_image: Some(h),
                    },
                    wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                );
                (w, h, px) = (w / 2, h / 2, half(&px, w, h));
            }
        }
        self.split = compressed as f32;
        self.bind_group = Self::bind(&self.device, &self.layout, &self.uniforms, &bc7, &rgba, &self.sampler);
        self.rgba = rgba;
    }

    /// Pages BC7 pour une carte qui ne lit pas le BC7 : chaque planche est décodée en RGBA à
    /// partir de son 2e niveau de mipmap, dans des pages deux fois plus petites (coordonnées de
    /// texture relatives : rien d'autre ne change). Même mémoire que le BC7 en pleine taille,
    /// images à demi-résolution.
    fn decoded_bc7_pages(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        page: u32,
        compressed: u32,
        levels: u32,
        sheets: &[PlacedSheet],
    ) -> wgpu::Texture {
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ew5 pages BC7 décodées"),
            size: wgpu::Extent3d {
                width: page / 2,
                height: page / 2,
                depth_or_array_layers: Self::array_layers(device, compressed),
            },
            mip_level_count: levels - 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for sh in sheets {
            let Sheet::Bc7(tex) = &sh.sheet else { continue };
            for (m, data) in tex.levels.iter().enumerate().take(levels as usize).skip(1) {
                let (w, h) = (tex.pw >> m, tex.ph >> m);
                if w < 4 || h < 4 {
                    break;
                }
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &t,
                        mip_level: m as u32 - 1,
                        origin: wgpu::Origin3d {
                            x: sh.x >> m,
                            y: sh.y >> m,
                            z: sh.layer,
                        },
                        aspect: wgpu::TextureAspect::All,
                    },
                    &decode_bc7_level(data, w, h),
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(w * 4),
                        rows_per_image: Some(h),
                    },
                    wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
        t
    }

    /// Écrit w × h pixels RGBA (prémultipliés) en (x, y) de la page `layer` (numéro global, après
    /// les pages BC7), avec leurs niveaux de mipmap (moyennes de 2 × 2) tant que le rectangle
    /// reste aligné : x, y, w, h multiples de 16 donnent 5 niveaux.
    pub fn write_rgba(&self, layer: u32, x: u32, y: u32, w: u32, h: u32, pixels: &[u8]) {
        let (mut x, mut y, mut w, mut h) = (x, y, w, h);
        let mut px = pixels.to_vec();
        for m in 0..self.rgba.mip_level_count() {
            if w == 0 || h == 0 {
                break;
            }
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.rgba,
                    mip_level: m,
                    origin: wgpu::Origin3d {
                        x,
                        y,
                        z: layer - self.split as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &px,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
            if x % 2 != 0 || y % 2 != 0 || w % 2 != 0 || h % 2 != 0 {
                break;
            }
            px = half(&px, w, h);
            (x, y, w, h) = (x / 2, y / 2, w / 2, h / 2);
        }
    }

    /// Efface la cible, puis dessine toutes les pièces de `data` en un seul appel.
    pub fn draw(&mut self, target: &wgpu::TextureView, view: View, clear: [f64; 3]) {
        self.draw_with(target, view, Some(clear));
    }

    /// Dessine les pièces de `data` par-dessus ce que la cible contient déjà (l'interface sur
    /// la bataille), avec leur propre vue.
    pub fn draw_over(&mut self, target: &wgpu::TextureView, view: View) {
        self.draw_with(target, view, None);
    }

    fn draw_with(&mut self, target: &wgpu::TextureView, view: View, clear: Option<[f64; 3]>) {
        if self.data.len() > self.capacity {
            while self.capacity < self.data.len() {
                self.capacity *= 2;
            }
            self.instances = Self::instance_buffer(&self.device, self.capacity);
        }
        let u = Uniforms {
            view: [view.sx, view.sy, view.ox, view.oy],
            split: self.split,
            _pad: [0.0; 3],
        };
        self.queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&u));
        if !self.data.is_empty() {
            self.queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&self.data));
        }
        let mut enc = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ew5") });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ew5"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: match clear {
                            Some(c) => wgpu::LoadOp::Clear(wgpu::Color {
                                r: c[0],
                                g: c[1],
                                b: c[2],
                                a: 1.0,
                            }),
                            None => wgpu::LoadOp::Load,
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if !self.data.is_empty() {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bind_group, &[]);
                pass.set_vertex_buffer(0, self.instances.slice(..));
                pass.draw(0..4, 0..self.data.len() as u32);
            }
        }
        self.queue.submit([enc.finish()]);
    }
}

/// Un niveau BC7 de w × h pixels (multiples de 4) décodé en RGBA, ligne par ligne.
fn decode_bc7_level(blocks: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let mut px = vec![0u8; w * h * 4];
    for (k, block) in blocks.as_chunks::<16>().0.iter().take((w / 4) * (h / 4)).enumerate() {
        let (bx, by) = (k % (w / 4), k / (w / 4));
        bcdec_rs::bc7(block, &mut px[(by * 4 * w + bx * 4) * 4..], w * 4);
    }
    px
}

/// Niveau de mipmap suivant : moyenne de chaque carré de 2 × 2 pixels.
fn half(px: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (nw, nh) = (w / 2, h / 2);
    let mut next = vec![0u8; (nw * nh * 4) as usize];
    for y in 0..nh {
        for x in 0..nw {
            for c in 0..4 {
                let at = |xx: u32, yy: u32| u32::from(px[((yy * w + xx) * 4 + c) as usize]);
                let s = at(2 * x, 2 * y) + at(2 * x + 1, 2 * y) + at(2 * x, 2 * y + 1) + at(2 * x + 1, 2 * y + 1);
                next[((y * nw + x) * 4 + c) as usize] = (s / 4) as u8;
            }
        }
    }
    next
}
