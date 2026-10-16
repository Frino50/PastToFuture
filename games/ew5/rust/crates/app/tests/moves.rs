//! Actions hors de l'attaque : le bomber se tue, fonce et explose dans son animation de mort ;
//! le phénix au repos brûle les ennemis qui touchent son corps.

use ew5::assets::Assets;
use ew5::scene::{BattleScene, GameSetup};
use ew5_sim::battle::{Event, State};
use ew5_sim::data::{parse_game_data, PlayerBonus};
use ew5_sim::Battle;

/// Bataille du niveau 1 avec `unit` dans la formation, contre un seul ennemi très résistant
/// posté en `enemy_x`. None sans les assets.
fn battle(unit: &str, enemy_x: f64) -> Option<Battle> {
    let assets = Assets::new();
    let data = parse_game_data(&pollster::block_on(assets.read("data/game.json")).ok()?).unwrap();
    let setup = GameSetup {
        stage: 1,
        hero: "heroknight".into(),
        formation: vec![unit.into()],
        spells: vec![],
        bonus: vec![("heroknight".into(), PlayerBonus::default())],
    };
    let mut setup = pollster::block_on(BattleScene::load(&assets, &data, &setup, 1))
        .unwrap()
        .battle
        .setup()
        .clone();
    setup.stage.units.retain(|u| u.role != "object");
    setup.stage.units.truncate(1);
    setup.stage.units[0].role = "unit".into();
    setup.stage.units[0].x = enemy_x;
    setup.stage.units[0].hp = Some(1e6);
    setup.stage.portals.clear();
    setup.stage.waves.clear();
    Some(Battle::new(setup, 1))
}

fn kind_key(b: &Battle, i: usize) -> &str {
    &b.setup().kinds[b.units().kind[i] as usize].key
}

/// Son joué ce pas-ci.
fn heard(b: &Battle, name: &str, volume: f64) -> bool {
    b.events
        .iter()
        .any(|e| matches!(e, Event::Sound(n, v, _) if n == name && (v - volume).abs() < 1e-9))
}

#[test]
fn bomber_dashes_and_explodes() {
    let Some(mut b) = battle("bomber", 250.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let mut bomber = None;
    let mut dead_x = None;
    for _ in 0..1000 {
        b.step();
        bomber = bomber.or_else(|| (0..b.high()).find(|&i| kind_key(&b, i) == "+bomber"));
        let Some(i) = bomber else { continue };
        if dead_x.is_none() && b.units().state[i] == State::Dead {
            assert_eq!(b.kills(), [0, 0], "le bomber se tue lui-même, personne ne l'a tué");
            dead_x = Some(f64::from(b.units().x[i]));
        }
        // le coup de l'explosion (image 106) a touché l'ennemi
        if let Some(x) = dead_x.filter(|_| heard(&b, "hit_strike3", 0.3)) {
            let dash = f64::from(b.units().x[i]) - x;
            assert!((dash - 130.0).abs() < 5.0, "élan de 26 images × 5 px pendant la mort : {dash}");
            return;
        }
    }
    panic!(
        "le bomber n'a pas explosé sur l'ennemi (apparu : {}, mort en {dead_x:?})",
        bomber.is_some()
    );
}
#[test]
fn phoenix_burns_at_rest() {
    let Some(mut b) = battle("phoenix", 300.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    // le phénix, collé à l'ennemi pendant la recharge de son attaque, le brûle au repos (son
    // propre à ce coup)
    for _ in 0..3000 {
        b.step();
        let resting = (0..b.high()).any(|i| kind_key(&b, i) == "+phoenix" && b.units().state[i] == State::Idle);
        if resting && heard(&b, "hit_strike3", 0.3) {
            return;
        }
    }
    panic!("le phénix au repos doit brûler l'ennemi qui le touche");
}
