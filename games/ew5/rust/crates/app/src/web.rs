//! Version web : le même jeu que le `.exe`, dans le canvas `#ew5` de la page (`index.html`),
//! dessiné avec WebGPU, sinon WebGL2 (le même rendu `wgpu`). Les assets sont lus par `fetch`
//! (`assets.rs`), les sauvegardes rangées dans le stockage du navigateur (`storage.rs`), avec les
//! mêmes clés que la version Vue.
//!
//! Le navigateur ne sait pas attendre : un écran demandé se charge entre deux images
//! (`Game::load`), tout de suite (même page cachée, où il n'y a plus d'images), la dernière image
//! restant affichée avec « Chargement… » par-dessus ; les clics et les touches arrivés pendant ce
//! temps sont ignorés.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys, WindowExtWebSys};
use winit::window::{Window, WindowId};

use crate::assets::Assets;
use crate::game::Game;
use crate::gpu::Renderer;
use crate::headless::{device_for, surface_config};
use crate::screens::Nav;

fn window() -> web_sys::Window {
    web_sys::window().expect("window")
}

/// Instant présent (ms).
fn now() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

fn js_error(e: &JsValue) -> String {
    e.as_string()
        .or_else(|| e.dyn_ref::<js_sys::Error>().map(|e| String::from(e.message())))
        .unwrap_or_else(|| format!("{e:?}"))
}

/// Octets d'un fichier du site ; le navigateur redemande au serveur si sa copie est à jour.
pub async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let resp = fetch(url).await?;
    response_bytes(url, &resp).await
}

/// Octets d'un fichier dont l'adresse porte l'empreinte du contenu (voir `assets.rs`) : pris
/// dans le cache du jeu (Cache API du navigateur, sans limite de taille par fichier
/// contrairement au cache HTTP), sinon téléchargé et rangé dans ce cache.
pub async fn fetch_versioned(url: &str) -> Result<Vec<u8>, String> {
    let Some(cache) = asset_cache().await else {
        return fetch_bytes(url).await;
    };
    if let Ok(hit) = JsFuture::from(cache.match_with_str(url)).await {
        if let Ok(resp) = hit.dyn_into::<web_sys::Response>() {
            if let Ok(bytes) = response_bytes(url, &resp).await {
                return Ok(bytes);
            }
        }
    }
    let resp = fetch(url).await?;
    // copie pour le cache (une réponse ne se lit qu'une fois) ; cache plein : tant pis
    if let Ok(copy) = resp.clone() {
        if let Err(e) = JsFuture::from(cache.put_with_str(url, &copy)).await {
            log::warn!("{url} : pas gardé en cache ({})", js_error(&e));
        }
    }
    response_bytes(url, &resp).await
}

/// Retire du cache du jeu les fichiers qui ne sont plus à ces adresses (assets remplacés).
pub async fn prune_cache(keep: std::collections::HashSet<String>) {
    let Some(cache) = asset_cache().await else { return };
    let Ok(keys) = JsFuture::from(cache.keys()).await else { return };
    let mut removed = 0;
    for req in js_sys::Array::from(&keys).iter() {
        let Ok(req) = req.dyn_into::<web_sys::Request>() else { continue };
        let url = req.url();
        let path = web_sys::Url::new(&url)
            .map(|u| format!("{}{}", u.pathname(), u.search()))
            .unwrap_or(url);
        if !keep.contains(&path) {
            let _ = JsFuture::from(cache.delete_with_request(&req)).await;
            removed += 1;
        }
    }
    if removed > 0 {
        log::info!("{removed} anciens fichiers retirés du cache");
    }
}

/// Le cache du jeu (`ew5-assets`) ; aucun hors d'une page sécurisée (https ou localhost).
async fn asset_cache() -> Option<web_sys::Cache> {
    let storage = window().caches().ok()?;
    JsFuture::from(storage.open("ew5-assets")).await.ok()?.dyn_into().ok()
}

async fn fetch(url: &str) -> Result<web_sys::Response, String> {
    let err = |e: JsValue| format!("{url} : {}", js_error(&e));
    let init = web_sys::RequestInit::new();
    init.set_cache(web_sys::RequestCache::NoCache);
    let resp: web_sys::Response = JsFuture::from(window().fetch_with_str_and_init(url, &init))
        .await
        .map_err(err)?
        .unchecked_into();
    if !resp.ok() {
        return Err(format!("{url} : {} {}", resp.status(), resp.status_text()));
    }
    Ok(resp)
}

async fn response_bytes(url: &str, resp: &web_sys::Response) -> Result<Vec<u8>, String> {
    let err = |e: JsValue| format!("{url} : {}", js_error(&e));
    let buf = JsFuture::from(resp.array_buffer().map_err(err)?).await.map_err(err)?;
    Ok(js_sys::Uint8Array::new(&buf).to_vec())
}

fn local_storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

pub fn storage_get(key: &str) -> Option<String> {
    local_storage()?.get_item(key).ok().flatten()
}

pub fn storage_set(key: &str, value: &str) {
    if let Some(s) = local_storage() {
        if let Err(e) = s.set_item(key, value) {
            log::warn!("Sauvegarde impossible ({key}) : {}", js_error(&e));
        }
    }
}

pub fn storage_remove(key: &str) {
    if let Some(s) = local_storage() {
        let _ = s.remove_item(key);
    }
}

/// État montré par la page (`body.loading` : « Chargement… », `body.error` : le message `#status`).
fn page_state(class: &str) {
    if let Some(body) = window().document().and_then(|d| d.body()) {
        body.set_class_name(class);
    }
}

/// Ce qui empêche le jeu de tourner, à la place du message de chargement.
fn show_error(text: &str) {
    if let Some(el) = window().document().and_then(|d| d.get_element_by_id("status")) {
        el.set_text_content(Some(text));
    }
    page_state("error");
}

/// Journal dans la console du navigateur : les avertissements de tous, les informations du jeu.
struct ConsoleLog;

impl log::Log for ConsoleLog {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Warn || (m.level() <= log::Level::Info && m.target().starts_with("ew5"))
    }

    fn log(&self, r: &log::Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        let msg = JsValue::from(format!("{}", r.args()));
        match r.level() {
            log::Level::Error => web_sys::console::error_1(&msg),
            log::Level::Warn => web_sys::console::warn_1(&msg),
            _ => web_sys::console::log_1(&msg),
        }
    }

    fn flush(&self) {}
}

/// Lancé par la page, une fois le module chargé.
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| {
        let msg = info.to_string();
        web_sys::console::error_1(&JsValue::from(&msg));
        show_error(&format!("Le jeu s'est arrêté : {msg}"));
    }));
    if log::set_logger(&ConsoleLog).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
    let event_loop = EventLoop::new().expect("boucle d'événements");
    event_loop.spawn_app(WebApp::default());
}

/// Le jeu et sa surface de dessin.
struct Running {
    game: Game,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    /// instant de la dernière image (ms)
    last: f64,
}

#[derive(Default)]
struct WebApp {
    window: Option<Arc<Window>>,
    /// le jeu, une fois la carte graphique et les données prêtes ; emprunté pendant un chargement
    run: Rc<RefCell<Option<Running>>>,
}

fn descriptor(backends: wgpu::Backends) -> wgpu::InstanceDescriptor {
    let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
    d.backends = backends;
    d
}

/// Carte graphique (WebGPU, sinon WebGL2 ; `?webgl` dans l'adresse force WebGL2), surface du
/// canvas et données du jeu. Sans BC7 (téléphones, tablettes…), les textures sont décodées au
/// chargement (`Renderer::set_sheets`).
async fn init(win: &Window, canvas: web_sys::HtmlCanvasElement) -> Result<Running, String> {
    let force_gl = window().location().search().is_ok_and(|s| s.contains("webgl"));
    // un canvas ne sert qu'à WebGPU ou qu'à WebGL2 : WebGPU est essayé d'abord sans canvas
    let webgpu = !force_gl && wgpu::util::is_browser_webgpu_supported().await && {
        let instance = wgpu::Instance::new(descriptor(wgpu::Backends::BROWSER_WEBGPU));
        instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: None,
                apply_limit_buckets: false,
            })
            .await
            .is_ok()
    };
    let backends = if webgpu {
        wgpu::Backends::BROWSER_WEBGPU
    } else {
        wgpu::Backends::GL
    };
    let instance = wgpu::Instance::new(descriptor(backends));
    let surface = instance
        .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
        .map_err(|e| format!("Ce navigateur ne dessine ni en WebGPU ni en WebGL2 : {e}"))?;
    let (adapter, device, queue) = device_for(&instance, Some(&surface)).await?;
    let size = win.inner_size();
    let config = surface_config(&surface, &adapter, size.width, size.height);
    surface.configure(&device, &config);
    let renderer = Renderer::new(device, queue, config.format);
    let game = Game::new(Assets::web().await, Nav::Cover).await?;
    Ok(Running {
        game,
        surface,
        config,
        renderer,
        last: now(),
    })
}

/// Charge l'écran demandé tout de suite, sans attendre la prochaine image (qui ne vient pas tant
/// que la page est cachée), puis demande une image.
fn spawn_load(run: Rc<RefCell<Option<Running>>>, window: Arc<Window>) {
    spawn_local(async move {
        // déjà en cours (demandé deux fois) : le premier chargement suffit
        let Ok(mut slot) = run.try_borrow_mut() else { return };
        if let Some(r) = slot.as_mut() {
            // le jeu dessine le curseur (`cursor::draw_soft`) : pendant le chargement, sans
            // nouvelle image, celui du système le remplace
            page_state("loading");
            window.set_cursor_visible(true);
            r.game.load().await;
            window.set_cursor_visible(false);
            page_state("");
            r.last = now();
        }
        drop(slot);
        window.request_redraw();
    });
}

impl WebApp {
    fn redraw(&mut self, window: &Arc<Window>) {
        let Ok(mut slot) = self.run.try_borrow_mut() else { return };
        let Some(r) = slot.as_mut() else { return };
        if r.game.loading() {
            // l'écran demandé se charge ; l'image suivante est demandée une fois qu'il est prêt
            drop(slot);
            return spawn_load(self.run.clone(), window.clone());
        }
        // canvas redimensionné (aussi pendant un chargement, où l'événement a été ignoré)
        let size = window.inner_size();
        if size.width > 0 && size.height > 0 && (size.width, size.height) != (r.config.width, r.config.height) {
            r.config.width = size.width;
            r.config.height = size.height;
            r.surface.configure(&r.renderer.device, &r.config);
        }
        let t = now();
        let elapsed = (t - r.last) / 1000.0;
        r.last = t;
        let frame = match r.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                r.surface.configure(&r.renderer.device, &r.config);
                window.request_redraw();
                return;
            }
            _ => {
                window.request_redraw();
                return;
            }
        };
        let view = frame.texture.create_view(&Default::default());
        r.game.frame(
            &mut r.renderer,
            &view,
            f64::from(r.config.width),
            f64::from(r.config.height),
            window.scale_factor(),
            elapsed.min(0.25),
        );
        window.pre_present_notify();
        r.renderer.queue.present(frame);
        // écran suivant demandé pendant cette image : il se charge sans attendre
        if r.game.loading() {
            drop(slot);
            return spawn_load(self.run.clone(), window.clone());
        }
        window.request_redraw();
    }
}

impl ApplicationHandler for WebApp {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let canvas = window()
            .document()
            .and_then(|d| d.get_element_by_id("ew5"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok());
        let attrs = Window::default_attributes()
            .with_title("Epic War 5 HD")
            .with_append(canvas.is_none())
            .with_canvas(canvas);
        let window = Arc::new(el.create_window(attrs).expect("canvas"));
        let canvas = window.canvas().expect("canvas");
        self.window = Some(window.clone());
        let run = self.run.clone();
        spawn_local(async move {
            match init(&window, canvas).await {
                Ok(r) => {
                    *run.borrow_mut() = Some(r);
                    // premier écran : chargé tout de suite
                    spawn_load(run, window);
                }
                Err(e) => {
                    log::error!("{e}");
                    show_error(&e);
                }
            }
        });
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else { return };
        if let WindowEvent::RedrawRequested = event {
            return self.redraw(&window);
        }
        // pendant un chargement, le jeu est emprunté : l'événement est ignoré
        let Ok(mut slot) = self.run.try_borrow_mut() else { return };
        if let Some(r) = slot.as_mut() {
            r.game.window_event(&event, window.scale_factor());
        }
    }
}
