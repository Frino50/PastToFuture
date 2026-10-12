//! Interface WebAssembly pour le jeu web (src/game/rustSim.ts) : fonctions C simples, sans
//! wasm-bindgen. Le jeu écrit le JSON de la bataille dans la mémoire du module (`ew5_alloc`),
//! crée la bataille, la fait avancer pas à pas, lui passe les ordres du joueur, et lit l'état
//! directement dans la mémoire du module (`ew5_array`, `ew5_scalar`).

use crate::battle::{Battle, Event};
use crate::setup::Setup;

/// Réserve `len` octets dans la mémoire du module (pour y écrire du texte).
#[no_mangle]
pub extern "C" fn ew5_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Rend une réserve faite par `ew5_alloc`.
///
/// # Safety
/// `ptr` et `len` doivent venir d'un appel à `ew5_alloc`.
#[no_mangle]
pub unsafe extern "C" fn ew5_free(ptr: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(ptr, 0, len.max(1)));
}

unsafe fn text<'a>(ptr: *const u8, len: usize) -> &'a str {
    std::str::from_utf8(std::slice::from_raw_parts(ptr, len)).unwrap_or("")
}

thread_local! {
    /// Dernière erreur (JSON illisible), et derniers événements, lisibles par le jeu.
    static OUT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn set_out(bytes: Vec<u8>) {
    OUT.with(|o| *o.borrow_mut() = bytes);
}

/// Adresse et longueur du dernier texte rendu (erreur ou événements).
#[no_mangle]
pub extern "C" fn ew5_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}
#[no_mangle]
pub extern "C" fn ew5_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

/// Crée une bataille depuis le JSON de simSetup ; null si le JSON est illisible (l'erreur est
/// alors dans `ew5_out_*`).
///
/// # Safety
/// `ptr` / `len` : texte UTF-8 écrit dans une réserve de `ew5_alloc`.
#[no_mangle]
pub unsafe extern "C" fn ew5_battle_new(ptr: *const u8, len: usize, seed: u32) -> *mut Battle {
    match serde_json::from_str::<Setup>(text(ptr, len)) {
        Ok(setup) => Box::into_raw(Box::new(Battle::new(setup, seed))),
        Err(e) => {
            set_out(e.to_string().into_bytes());
            std::ptr::null_mut()
        }
    }
}

/// # Safety
/// `b` vient de `ew5_battle_new` et n'est plus utilisée ensuite.
#[no_mangle]
pub unsafe extern "C" fn ew5_battle_drop(b: *mut Battle) {
    drop(Box::from_raw(b));
}

/// Un pas de simulation.
///
/// # Safety
/// `b` vient de `ew5_battle_new`.
#[no_mangle]
pub unsafe extern "C" fn ew5_step(b: *mut Battle) {
    (*b).step();
}

/// Drapeau du héros (-1) ou d'un groupe.
///
/// # Safety
/// `b` vient de `ew5_battle_new`.
#[no_mangle]
pub unsafe extern "C" fn ew5_set_flag(b: *mut Battle, slot: i32, x: f64) {
    (*b).set_flag(slot, x);
}

/// Sort du joueur : 1 s'il est parti.
///
/// # Safety
/// `b` vient de `ew5_battle_new` ; `ptr` / `len` : nom du sort en UTF-8.
#[no_mangle]
pub unsafe extern "C" fn ew5_cast(b: *mut Battle, ptr: *const u8, len: usize, x: f64, cost: f64) -> i32 {
    (*b).cast_spell(text(ptr, len), x, cost) as i32
}

/// # Safety
/// `b` vient de `ew5_battle_new`.
#[no_mangle]
pub unsafe extern "C" fn ew5_checksum(b: *const Battle) -> u32 {
    (*b).checksum()
}

/// # Safety
/// `b` vient de `ew5_battle_new`.
#[no_mangle]
pub unsafe extern "C" fn ew5_scalar(b: *const Battle, id: u32) -> f64 {
    (*b).scalar(id)
}

/// # Safety
/// `b` vient de `ew5_battle_new`.
#[no_mangle]
pub unsafe extern "C" fn ew5_array(b: *const Battle, id: u32) -> *const u8 {
    (*b).array_ptr(id)
}

/// Sons et textes émis depuis le dernier appel, en JSON dans `ew5_out_*` :
/// `[[0, nom, volume, x], [1, texte, style, x, y], …]`.
///
/// # Safety
/// `b` vient de `ew5_battle_new`.
#[no_mangle]
pub unsafe extern "C" fn ew5_take_events(b: *mut Battle) {
    let events = (*b).take_events();
    let list: Vec<serde_json::Value> = events
        .into_iter()
        .map(|e| match e {
            Event::Sound(name, v, x) => serde_json::json!([0, name, v, x]),
            Event::Text(t, style, x, y) => serde_json::json!([1, t, style, x, y]),
        })
        .collect();
    set_out(serde_json::to_vec(&list).unwrap_or_default());
}
