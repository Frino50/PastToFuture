//! Epic War 5 HD sur PC : le jeu dans une fenêtre (wgpu + winit).
//!
//! `epicwar5` : le jeu, depuis l'écran titre (`--stage N` : directement ce niveau, avec la
//! sauvegarde du héros 1).
//! Vérifications sans fenêtre, image écrite dans un PNG (`--size 1600x824`) :
//! `epicwar5 --capture image.png --screen cover|hero|map|area1..4|prologue-N|ending-N|
//! formation|achievements|options|credits[:état]` : un
//! écran, dans un état donné (`level:N` : fenêtre du niveau N, voir `Screen::dev`) ;
//! `epicwar5 --capture image.png [--stage 1] [--hero viegraf] [--formation hobbit,dwarf]
//! [--spells s_firstaid,b_wall] [--steps 600] [--show menu|victory|defeat|banner]
//! [--mouse 900] [--cast s_firstaid]` : une bataille après `steps` pas de simulation (armée
//! envoyée à l'assaut), avec son interface ; le héros choisi, souris en x = `mouse` (px) pour
//! voir le curseur d'ordre, sort `cast` choisi.
//!
//! Le `.exe` à distribuer (option `windowed`, `pnpm ew5-rust:exe`) n'ouvre pas de console : ses
//! erreurs s'affichent dans une fenêtre de message.

#![cfg_attr(feature = "windowed", windows_subsystem = "windows")]

use std::sync::Arc;
use std::time::Instant;

use ew5::assets::Assets;
use ew5::cursor::Pointer;
use ew5::game::Game;
use ew5::gpu::Renderer;
use ew5::headless::{device_for, surface_config, write_png, Offscreen};
use ew5::scene::{BattleScene, GameSetup, MARCH_X};
use ew5::screens::Nav;
use ew5_sim::data::{parse_game_data, PlayerBonus};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

struct Args {
    setup: GameSetup,
    capture: Option<String>,
    steps: usize,
    /// écran de l'interface montré par la capture
    show: Option<String>,
    /// écran du jeu montré par la capture
    screen: Option<String>,
    /// niveau demandé en ligne de commande
    stage_given: bool,
    size: (u32, u32),
    seed: u32,
    /// souris de la capture (x en px), et sort choisi
    mouse: Option<f64>,
    cast: Option<String>,
}

fn parse_args() -> Result<Args, String> {
    let mut a = Args {
        setup: GameSetup {
            heroes: Vec::new(),
            stage: 1,
            hero: "viegraf".into(),
            formation: vec!["hobbit".into(), "dwarf".into()],
            spells: vec![("viegraf".into(), vec!["s_firstaid".into(), "s_shield".into(), "b_wall".into()])],
            bonus: vec![(
                "viegraf".into(),
                PlayerBonus {
                    abilities: vec![],
                    item: 0,
                },
            )],
        },
        capture: None,
        steps: 600,
        show: None,
        screen: None,
        stage_given: false,
        size: (1600, 824),
        seed: 1,
        mouse: None,
        cast: None,
    };
    let list = |v: String| v.split(',').filter(|s| !s.is_empty()).map(String::from).collect::<Vec<_>>();
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().ok_or(format!("{k} : valeur manquante"));
        match k.as_str() {
            "--stage" => {
                a.setup.stage = v()?.parse().map_err(|e| format!("--stage : {e}"))?;
                a.stage_given = true;
            }
            "--screen" => a.screen = Some(v()?),
            "--hero" => {
                a.setup.hero = v()?;
                let spells = std::mem::take(&mut a.setup.spells).into_iter().flat_map(|(_, s)| s).collect();
                a.setup.spells = vec![(a.setup.hero.clone(), spells)];
                a.setup.bonus = vec![(
                    a.setup.hero.clone(),
                    PlayerBonus {
                        abilities: vec![],
                        item: 0,
                    },
                )];
            }
            "--heroes" => {
                let h = list(v()?);
                if let Some(first) = h.first() {
                    a.setup.hero = first.clone();
                    let spells = std::mem::take(&mut a.setup.spells).into_iter().flat_map(|(_, s)| s).collect();
                    a.setup.spells = vec![(first.clone(), spells)];
                    a.setup.bonus = vec![(first.clone(), PlayerBonus::default())];
                }
                a.setup.heroes = h;
            }
            "--formation" => a.setup.formation = list(v()?),
            "--spells" => a.setup.spells = vec![(a.setup.hero.clone(), list(v()?))],
            "--show" => a.show = Some(v()?),
            "--capture" => a.capture = Some(v()?),
            "--steps" => a.steps = v()?.parse().map_err(|e| format!("--steps : {e}"))?,
            "--seed" => a.seed = v()?.parse().map_err(|e| format!("--seed : {e}"))?,
            "--mouse" => a.mouse = Some(v()?.parse().map_err(|e| format!("--mouse : {e}"))?),
            "--cast" => a.cast = Some(v()?),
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

/// Écran demandé par `--screen`.
fn screen_nav(name: &str) -> Result<Nav, String> {
    match name {
        "map" => Ok(Nav::Map(0)),
        "cover" => Ok(Nav::Cover),
        "hero" => Ok(Nav::HeroSelect),
        "formation" => Ok(Nav::Formation),
        "camp" => Ok(Nav::Camp(0)),
        "achievements" => Ok(Nav::Achievements),
        "options" => Ok(Nav::Options),
        "credits" => Ok(Nav::Credits),
        _ if name.starts_with("prologue-") || name.starts_with("ending-") => Ok(Nav::Cutscene(name.to_string(), Box::new(Nav::Map(0)))),
        _ => match name.strip_prefix("area").and_then(|n| n.parse::<u8>().ok()) {
            Some(n @ 1..=4) => Ok(Nav::Map(n)),
            _ => Err(format!("Écran inconnu : {name}")),
        },
    }
}

/// Rend un écran du jeu sans fenêtre et écrit un PNG.
fn capture_screen(args: &Args, name: &str, path: &str) -> Result<(), String> {
    let (w, h) = args.size;
    let mut off = Offscreen::new(w, h)?;
    // « area1:level:1 » : l'écran, puis son état (voir Screen::dev)
    let (name, dev) = name.split_once(':').map_or((name, None), |(n, d)| (n, Some(d)));
    let mut game = pollster::block_on(Game::new(Assets::new(), screen_nav(name)?))?;
    let view = off.view();
    // première image : chargement de l'écran ; seconde : animations un peu avancées
    game.frame(&mut off.renderer, &view, f64::from(w), f64::from(h), 1.0, 0.0);
    if let Some(d) = dev {
        game.dev(d);
    }
    game.frame(&mut off.renderer, &view, f64::from(w), f64::from(h), 1.0, 0.5);
    write_png(path, w, h, &off.read()?)?;
    println!("{path} : {} pièces dessinées", off.renderer.data.len());
    Ok(())
}

/// Rend la bataille sans fenêtre et écrit un PNG.
fn capture(args: &Args, path: &str) -> Result<(), String> {
    let mut scene = load_scene(args)?;
    let (w, h) = args.size;
    let mut off = Offscreen::new(w, h)?;
    scene.upload(&mut off.renderer);
    scene.fit(f64::from(w), f64::from(h), true);
    for s in scene.all() {
        scene.battle.set_flag(s, MARCH_X);
    }
    for _ in 0..args.steps {
        scene.tick();
    }
    // la caméra suit le héros, comme le joueur le ferait
    if let Some(i) = scene.battle.hero() {
        scene.cam.x = f64::from(scene.battle.units().x[i]);
        scene.clamp_camera();
    }
    match args.show.as_deref() {
        Some("menu") => scene.paused = true,
        Some("victory") => scene.show_result(true),
        Some("defeat") => scene.show_result(false),
        Some("banner") => {
            // bannière de victoire, 2,5 s après la fin
            scene.battle.result = Some(ew5_sim::Outcome::Win);
            scene.update(0.0);
            for _ in 0..25 {
                scene.update(0.1);
            }
        }
        _ => {}
    }
    // héros choisi : ses sorts s'affichent dans la barre
    scene.selected = vec![ew5_sim::setup::Squad::Hero(0)];
    if let Some(x) = args.mouse {
        scene.mouse = Some((x, f64::from(h) / 2.0));
    }
    if let Some(name) = &args.cast {
        scene.spell = Some((name.clone(), 0.0));
    }
    let view = off.view();
    scene.render(&mut off.renderer, &view, f64::from(w), f64::from(h), 1.0);
    write_png(path, w, h, &off.read()?)?;
    println!(
        "{path} : {} pièces dessinées, {} unités, résultat {:?}",
        off.renderer.data.len(),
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
    game: Game,
    gfx: Option<Gfx>,
    /// curseur de la souris aux couleurs du jeu
    pointer: Option<Pointer>,
    last: Instant,
}

impl App {
    fn resize(&mut self, w: u32, h: u32) {
        let Some(g) = &mut self.gfx else { return };
        g.config.width = w.max(1);
        g.config.height = h.max(1);
        g.surface.configure(&g.renderer.device, &g.config);
    }

    fn redraw(&mut self) {
        let now = Instant::now();
        let elapsed = (now - self.last).as_secs_f64();
        self.last = now;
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
        self.game.frame(
            &mut g.renderer,
            &view,
            f64::from(g.config.width),
            f64::from(g.config.height),
            dpr,
            elapsed.min(0.25),
        );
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
            .with_window_icon(window_icon())
            .with_inner_size(winit::dpi::LogicalSize::new(1600.0, 824.0));
        let window = Arc::new(el.create_window(attrs).expect("fenêtre"));
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance.create_surface(window.clone()).expect("surface");
        let (adapter, device, queue) = match pollster::block_on(device_for(&instance, Some(&surface))) {
            Ok(d) => d,
            Err(e) => {
                report(&e);
                el.exit();
                return;
            }
        };
        let size = window.inner_size();
        let config = surface_config(&surface, &adapter, size.width, size.height);
        surface.configure(&device, &config);
        let renderer = Renderer::new(device, queue, config.format);
        self.pointer = Pointer::new(el, window.scale_factor());
        if let Some(p) = &self.pointer {
            p.apply(&window);
        }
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
                if let (Some(p), Some(g)) = (&mut self.pointer, &self.gfx) {
                    p.set_hot(&g.window, self.game.hot());
                }
                if self.game.quit {
                    el.exit();
                }
                if let Some(g) = &self.gfx {
                    g.window.request_redraw();
                }
            }
            _ => {
                let dpr = self.gfx.as_ref().map_or(1.0, |g| g.window.scale_factor());
                if let (Some(p), Some(g)) = (&mut self.pointer, &self.gfx) {
                    p.window_event(el, &g.window, &event);
                }
                self.game.window_event(&event, dpr);
            }
        }
    }
}

/// Icône de la fenêtre et de la barre des tâches (celle du fichier est dans ses ressources,
/// `build.rs`).
fn window_icon() -> Option<winit::window::Icon> {
    let (rgba, w, h) = ew5::ui::decode_png(include_bytes!("../../../public/icon-192.png"))?;
    winit::window::Icon::from_rgba(rgba, w, h).ok()
}

/// Ce qui empêche le jeu de tourner : dans la console et, pour le `.exe` sans console, dans une
/// fenêtre de message.
fn report(msg: &str) {
    eprintln!("{msg}");
    #[cfg(all(windows, feature = "windowed"))]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
        let (text, title) = (wide(msg), wide("Epic War 5 HD"));
        // SAFETY : deux chaînes UTF-16 terminées par 0, vivantes pendant l'appel
        unsafe {
            MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR);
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
        let done = match &args.screen {
            Some(name) => capture_screen(&args, name, path),
            None => capture(&args, path),
        };
        if let Err(e) = done {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    let first = if args.stage_given {
        Nav::Battle(args.setup.stage)
    } else {
        Nav::Cover
    };
    let game = match pollster::block_on(Game::new(Assets::new(), first)) {
        Ok(g) => g,
        Err(e) => {
            report(&e);
            std::process::exit(1);
        }
    };
    let event_loop = EventLoop::new().expect("boucle d'événements");
    let mut app = App {
        game,
        gfx: None,
        pointer: None,
        last: Instant::now(),
    };
    event_loop.run_app(&mut app).expect("boucle d'événements");
}
