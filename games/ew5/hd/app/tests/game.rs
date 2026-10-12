//! Le jeu entier : bataille lancée depuis la sauvegarde, victoire, résultats comptés dans la
//! sauvegarde, retour à la carte. Sans carte graphique lisant le BC7 (ou sans les assets), rien.

use ew5::assets::Assets;
use ew5::game::Game;
use ew5::headless::Offscreen;
use ew5::hud::HudAction;
use ew5::screens::Nav;

#[test]
fn map_battle_result_map() {
    let dir = std::env::temp_dir().join("ew5-game-test");
    let _ = std::fs::remove_dir_all(&dir);
    std::env::set_var("EW5_SAVE_DIR", &dir);
    let Ok(mut game) = pollster::block_on(Game::new(Assets::new(), Nav::Battle(1))) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let Ok(mut off) = Offscreen::new(960, 412) else {
        eprintln!("pas de carte graphique lisant le BC7 : test ignoré");
        return;
    };
    let view = off.view();
    let mut frame = |g: &mut Game, dt: f64| g.frame(&mut off.renderer, &view, 960.0, 412.0, 1.0, dt);
    frame(&mut game, 0.0);
    assert_eq!(game.nav, Nav::Battle(1));
    // la sauvegarde a donné l'armée de départ du héros 1 (Little Hobbit, Dwarf Defender)
    assert_eq!(game.battle_mut().unwrap().battle.setup().slots.len(), 2);
    game.battle_mut().unwrap().battle.result = Some(ew5_sim::Outcome::Win);
    for _ in 0..70 {
        frame(&mut game, 0.1);
    }
    let r = game.battle_mut().unwrap().result.clone().expect("résultats");
    assert!(r.win && r.unit_name == "Elf Hunter", "récompense du niveau 1 : {r:?}");
    assert_eq!(game.ctx.save.stage_value(1), 1, "victoire comptée");
    game.battle_mut().unwrap().act(HudAction::CloseResult);
    frame(&mut game, 0.1);
    frame(&mut game, 0.1);
    assert_eq!(game.nav, Nav::Map(0));
    assert!(dir.join("ew5-remake-save-1.json").exists(), "sauvegarde écrite");
}
