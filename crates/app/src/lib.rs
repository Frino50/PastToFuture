//! Epic War 5 HD en Rust : le jeu complet (rendu wgpu, fenêtre winit), pour PC et pour le web.
//! La simulation de bataille est dans la crate `ew5-sim` (../sim).

pub mod area;
pub mod assets;
pub mod atlas;
pub mod audio;
pub mod banner;
pub mod bricks;
pub mod cursor;
pub mod draw;
pub mod fonts;
pub mod fx;
pub mod game;
pub mod gpu;
pub mod headless;
pub mod hud;
pub mod menu_data;
pub mod paint;
pub mod save;
pub mod scene;
pub mod screens;
pub mod storage;
pub mod text;
pub mod ui;
pub mod war;
#[cfg(target_arch = "wasm32")]
pub mod web;

/// Animations chargées → ce que la simulation en lit.
pub fn anim_info(a: &atlas::UnitAnimData) -> ew5_sim::data::AnimInfo {
    ew5_sim::data::AnimInfo {
        anims: a
            .anims
            .iter()
            .map(|(k, r)| {
                (
                    k.clone(),
                    ew5_sim::setup::AnimRange {
                        start: r.start,
                        length: r.length,
                    },
                )
            })
            .collect(),
        frames: a.frame_count.len(),
        body: a.body,
        reach: a.reach,
        hit_boxes: a.hit_boxes.clone(),
    }
}
