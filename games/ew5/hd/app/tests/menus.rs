//! Début d'une partie : écran titre (Play au clavier), choix du héros (Start à la souris), prologue
//! (fermé par Échap), carte du monde ; la nouvelle partie est écrite avec son armée de départ.
//! Puis la formation, ouverte depuis la barre de la carte et refermée.
//! Sans carte graphique lisant le BC7 (ou sans les assets), rien.

use ew5::assets::Assets;
use ew5::game::Game;
use ew5::headless::Offscreen;
use ew5::screens::Nav;

#[test]
fn cover_hero_prologue_map() {
    let dir = std::env::temp_dir().join("ew5-menus-test");
    let _ = std::fs::remove_dir_all(&dir);
    std::env::set_var("EW5_SAVE_DIR", &dir);
    let Ok(mut game) = pollster::block_on(Game::new(Assets::new(), Nav::Cover)) else {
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
    assert_eq!(game.nav, Nav::Cover);
    // Play : zoom et fondu au noir (0,8 s), puis le choix du héros
    game.key_down("Enter", false);
    for _ in 0..12 {
        frame(&mut game, 0.1);
    }
    assert_eq!(game.nav, Nav::HeroSelect);
    // Start (scène de 1920 × 824 à demi-échelle) : nouvelle partie du héros 1, prologue
    game.pointer_move(704.0, 380.0);
    game.pointer_down();
    frame(&mut game, 0.1);
    game.pointer_up();
    frame(&mut game, 0.1);
    frame(&mut game, 0.1);
    assert_eq!(game.nav, Nav::Cutscene("prologue-1".into(), Box::new(Nav::Map(0))));
    let save = std::fs::read_to_string(dir.join("ew5-remake-save-1.json")).expect("nouvelle partie écrite");
    assert!(save.contains("\"heroId\":1"), "{save}");
    game.key_down("Escape", false);
    frame(&mut game, 0.1);
    frame(&mut game, 0.1);
    assert_eq!(game.nav, Nav::Map(0));
    // Formation (premier bouton de la barre de la carte), puis Échap : retour à la carte
    game.pointer_move(163.5, 380.0);
    game.pointer_down();
    frame(&mut game, 0.1);
    game.pointer_up();
    frame(&mut game, 0.1);
    frame(&mut game, 0.1);
    assert_eq!(game.nav, Nav::Formation);
    game.key_down("Escape", false);
    frame(&mut game, 0.1);
    frame(&mut game, 0.1);
    assert_eq!(game.nav, Nav::Map(0));
}
