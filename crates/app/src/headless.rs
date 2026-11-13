//! Rendu sans fenêtre (captures d'écran de vérification, tests) et choix de la carte graphique.

use crate::gpu::Renderer;

/// Carte graphique et file de commandes, compatibles avec `surface` s'il y en a une.
pub async fn device_for(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), String> {
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: surface,
            apply_limit_buckets: false,
        })
        .await
        .map_err(|e| format!("Aucune carte graphique : {e}"))?;
    // BC7 s'il est lu, sinon les textures sont décodées au chargement (`Renderer::set_sheets`)
    let features = if bc7_disabled() {
        wgpu::Features::empty()
    } else {
        adapter.features() & Renderer::wanted_features()
    };
    if !features.contains(Renderer::wanted_features()) {
        log::info!(
            "« {} » ne lit pas le BC7 : textures décodées, à demi-résolution",
            adapter.get_info().name
        );
    }
    // WebGL2 (navigateur sans WebGPU) : limites plus basses, ce que le rendu demande y tient
    let limits = if adapter.get_info().backend == wgpu::Backend::Gl {
        wgpu::Limits::downlevel_webgl2_defaults()
    } else {
        wgpu::Limits::default()
    };
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("ew5"),
            required_features: features,
            required_limits: limits.using_resolution(adapter.limits()),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        })
        .await
        .map_err(|e| format!("Carte graphique indisponible : {e}"))?;
    Ok((adapter, device, queue))
}

/// Essai du rendu sans BC7 sur une carte qui le lit : `EW5_NO_BC7=1` sur PC, `?nobc7` dans
/// l'adresse sur le web.
fn bc7_disabled() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.location().search().ok())
            .is_some_and(|s| s.contains("nobc7"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os("EW5_NO_BC7").is_some()
    }
}

/// Réglages de la surface d'une fenêtre (PC) ou d'un canvas (web). Le dessin écrit des couleurs
/// déjà « écran » (comme le canvas WebGL) : format non sRGB.
pub fn surface_config(surface: &wgpu::Surface<'_>, adapter: &wgpu::Adapter, width: u32, height: u32) -> wgpu::SurfaceConfiguration {
    let caps = surface.get_capabilities(adapter);
    let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        color_space: wgpu::SurfaceColorSpace::Auto,
        width: width.max(1),
        height: height.max(1),
        present_mode: wgpu::PresentMode::AutoVsync,
        desired_maximum_frame_latency: 2,
        alpha_mode: caps.alpha_modes[0],
        view_formats: vec![],
    }
}

/// Une cible de rendu hors écran (RGBA 8 bits) et son moteur de rendu.
pub struct Offscreen {
    pub renderer: Renderer,
    texture: wgpu::Texture,
    width: u32,
    height: u32,
}

impl Offscreen {
    /// Première carte graphique (sous Linux sans écran : lavapipe, avec
    /// `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`).
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let (adapter, device, queue) = pollster::block_on(device_for(&instance, None))?;
        log::info!("Carte graphique : {:?}", adapter.get_info());
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("capture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        Ok(Self {
            renderer: Renderer::new(device, queue, format),
            texture,
            width,
            height,
        })
    }

    pub fn view(&self) -> wgpu::TextureView {
        self.texture.create_view(&Default::default())
    }

    /// Pixels de la cible (RGBA, ligne par ligne).
    pub fn read(&self) -> Result<Vec<u8>, String> {
        let (w, h) = (self.width, self.height);
        let (device, queue) = (&self.renderer.device, &self.renderer.queue);
        let row = (w * 4).div_ceil(256) * 256;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("capture"),
            size: u64::from(row * h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([enc.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let mapped = buffer.slice(..).get_mapped_range().map_err(|e| e.to_string())?;
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let start = (y * row) as usize;
            pixels.extend_from_slice(&mapped[start..start + (w * 4) as usize]);
        }
        Ok(pixels)
    }
}

/// Écrit des pixels RGBA dans un PNG.
pub fn write_png(path: &str, w: u32, h: u32, pixels: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{path} : {e}"))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .and_then(|mut wr| wr.write_image_data(pixels))
        .map_err(|e| e.to_string())
}
