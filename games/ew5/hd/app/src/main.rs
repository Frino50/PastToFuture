//! Epic War 5 HD sur PC : une bataille dans une fenêtre (wgpu + winit).
//!
//! `ew5 [--stage 1] [--hero heroknight] [--formation hobbit,dwarf] [--spells s_firstaid,b_wall]`
//! `ew5 --capture image.png [--steps 600] [--size 1600x824]` : rend la bataille sans fenêtre
//! après `steps` pas de simulation (armée envoyée à l'assaut) et écrit l'image (vérifications).

use std::sync::Arc;
use std::time::Instant;

use ew5::assets::Assets;
use ew5::gpu::Renderer;
use ew5::scene::{BattleScene, GameSetup, MARCH_X};
use ew5_sim::data::{parse_game_data, PlayerBonus};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

struct Args {
    setup: GameSetup,
    capture: Option<String>,
    steps: usize,
    size: (u32, u32),
    seed: u32,
}

fn parse_args() -> Result<Args, String> {
    let mut a = Args {
        setup: GameSetup {
            stage: 1,
            hero: "heroknight".into(),
            formation: vec!["hobbit".into(), "dwarf".into()],
            spells: vec!["s_firstaid".into(), "s_shield".into(), "b_wall".into()],
            bonus: vec![(
                "heroknight".into(),
                PlayerBonus {
                    abilities: vec![],
                    item: 0,
                },
            )],
        },
        capture: None,
        steps: 600,
        size: (1600, 824),
        seed: 1,
    };
    let list = |v: String| v.split(',').filter(|s| !s.is_empty()).map(String::from).collect::<Vec<_>>();
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().ok_or(format!("{k} : valeur manquante"));
        match k.as_str() {
            "--stage" => a.setup.stage = v()?.parse().map_err(|e| format!("--stage : {e}"))?,
            "--hero" => {
                a.setup.hero = v()?;
                a.setup.bonus = vec![(
                    a.setup.hero.clone(),
                    PlayerBonus {
                        abilities: vec![],
                        item: 0,
                    },
                )];
            }
            "--formation" => a.setup.formation = list(v()?),
            "--spells" => a.setup.spells = list(v()?),
            "--capture" => a.capture = Some(v()?),
            "--steps" => a.steps = v()?.parse().map_err(|e| format!("--steps : {e}"))?,
            "--seed" => a.seed = v()?.parse().map_err(|e| format!("--seed : {e}"))?,
            "--size" => {
                let s = v()?;
                let (w, h) = s.split_once('x').ok_or("--size LxH")?;
                a.size = (w.parse().map_err(|_| "--size LxH")?, h.parse().map_err(|_| "--size LxH")?);
            }
            _ => return Err(format!("Option inconnue : {k}")),
        }
    }
    Ok(a)
}

fn load_scene(args: &Args) -> Result<BattleScene, String> {
    let assets = Assets::new();
    let data = parse_game_data(&pollster::block_on(assets.read("data/game.json"))?)?;
    pollster::block_on(BattleScene::load(&assets, &data, &args.setup, args.seed))
}

async fn device_for(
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
    let features = Renderer::required_features();
    if !adapter.features().contains(features) {
        return Err(format!(
            "La carte graphique « {} » ne lit pas les textures BC7",
            adapter.get_info().name
        ));
    }
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("ew5"),
            required_features: features,
            required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        })
        .await
        .map_err(|e| format!("Carte graphique indisponible : {e}"))?;
    Ok((adapter, device, queue))
}

/// Rend la bataille sans fenêtre et écrit un PNG.
fn capture(args: &Args, path: &str) -> Result<(), String> {
    let mut scene = load_scene(args)?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let (adapter, device, queue) = pollster::block_on(device_for(&instance, None))?;
    log::info!("Carte graphique : {:?}", adapter.get_info());
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut r = Renderer::new(device.clone(), queue.clone(), format);
    scene.upload(&mut r);
    let (w, h) = args.size;
    scene.fit(f64::from(w), f64::from(h), true);
    for s in scene.all() {
        scene.battle.set_flag(s, MARCH_X);
    }
    for _ in 0..args.steps {
        scene.tick();
    }
    // la caméra suit le héros, comme le joueur le ferait
    if let Ok(i) = usize::try_from(scene.battle.hero()) {
        scene.cam.x = f64::from(scene.battle.units().x[i]);
        scene.clamp_camera();
    }
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("capture"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    scene.render(&mut r, &view, f64::from(w), f64::from(h), 1.0);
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
            texture: &texture,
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
    let file = std::fs::File::create(path).map_err(|e| format!("{path} : {e}"))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .and_then(|mut wr| wr.write_image_data(&pixels))
        .map_err(|e| e.to_string())?;
    println!(
        "{path} : {} pièces dessinées, {} unités, résultat {:?}",
        r.data.len(),
        scene.battle.units().x.len(),
        scene.outcome()
    );
    Ok(())
}

struct Gfx {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
}

struct App {
    scene: BattleScene,
    gfx: Option<Gfx>,
    last: Instant,
}

impl App {
    fn resize(&mut self, w: u32, h: u32) {
        let Some(g) = &mut self.gfx else { return };
        g.config.width = w.max(1);
        g.config.height = h.max(1);
        g.surface.configure(&g.renderer.device, &g.config);
        let dpr = g.window.scale_factor();
        self.scene
            .fit(f64::from(g.config.width) / dpr, f64::from(g.config.height) / dpr, false);
    }

    fn redraw(&mut self) {
        let now = Instant::now();
        let elapsed = (now - self.last).as_secs_f64();
        self.last = now;
        self.scene.update(elapsed);
        let Some(g) = &mut self.gfx else { return };
        let frame = match g.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                g.surface.configure(&g.renderer.device, &g.config);
                return;
            }
            _ => return,
        };
        let view = frame.texture.create_view(&Default::default());
        let dpr = g.window.scale_factor();
        self.scene
            .render(&mut g.renderer, &view, f64::from(g.config.width), f64::from(g.config.height), dpr);
        g.window.pre_present_notify();
        g.renderer.queue.present(frame);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Epic War 5 HD")
            .with_inner_size(winit::dpi::LogicalSize::new(1600.0, 824.0));
        let window = Arc::new(el.create_window(attrs).expect("fenêtre"));
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance.create_surface(window.clone()).expect("surface");
        let (adapter, device, queue) = match pollster::block_on(device_for(&instance, Some(&surface))) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("{e}");
                el.exit();
                return;
            }
        };
        // le dessin écrit des couleurs déjà « écran » (comme le canvas WebGL) : format non sRGB
        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&device, &config);
        let mut renderer = Renderer::new(device, queue, format);
        self.scene.upload(&mut renderer);
        let dpr = window.scale_factor();
        self.scene.fit(f64::from(config.width) / dpr, f64::from(config.height) / dpr, true);
        window.request_redraw();
        self.gfx = Some(Gfx {
            window,
            surface,
            config,
            renderer,
        });
        self.last = Instant::now();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => self.resize(s.width, s.height),
            WindowEvent::RedrawRequested => {
                self.redraw();
                if let Some(g) = &self.gfx {
                    g.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                // les noms winit (ArrowLeft, KeyX, Digit1…) sont ceux de KeyboardEvent.code
                if let PhysicalKey::Code(code) = event.physical_key {
                    let code = format!("{code:?}");
                    match event.state {
                        ElementState::Pressed => self.scene.key_down(&code, event.repeat),
                        ElementState::Released => self.scene.key_up(&code),
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let dpr = self.gfx.as_ref().map_or(1.0, |g| g.window.scale_factor());
                self.scene.pointer_move(position.x / dpr, position.y / dpr);
            }
            WindowEvent::CursorLeft { .. } => self.scene.mouse = None,
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                let x = self.scene.mouse.map_or(0.0, |m| m.0);
                match state {
                    ElementState::Pressed => self.scene.pointer_down(x),
                    ElementState::Released => self.scene.pointer_up(x),
                }
            }
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    if let Some(path) = &args.capture {
        if let Err(e) = capture(&args, path) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    let scene = match load_scene(&args) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let event_loop = EventLoop::new().expect("boucle d'événements");
    let mut app = App {
        scene,
        gfx: None,
        last: Instant::now(),
    };
    event_loop.run_app(&mut app).expect("boucle d'événements");
}
