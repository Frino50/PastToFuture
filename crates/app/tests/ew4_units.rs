//! Unités venues d'Epic War 4 (planches extraites avec flash-toolkit) : le Yeti et le Phantom
//! entrent en bataille, avancent (le Yeti par à-coups) et frappent l'ennemi aux images de leur
//! attaque reprises du code d'origine (Yeti.as : image 236, Phantom.as : image 75).

use ew5::assets::Assets;
use ew5::scene::{BattleScene, GameSetup};
use ew5_sim::battle::{Event, DT};
use ew5_sim::data::{parse_game_data, PlayerBonus};
use ew5_sim::Battle;

/// Bataille du niveau 1 avec `unit` seule dans la formation, contre un seul ennemi très
/// résistant posté en `enemy_x`. None sans les assets.
fn battle(unit: &str, enemy_x: f64) -> Option<Battle> {
    let assets = Assets::new();
    let data = parse_game_data(&pollster::block_on(assets.read("data/game.json")).ok()?).unwrap();
    let setup = GameSetup {
        stage: 1,
        hero: "viegraf".into(),
        formation: vec![unit.into()],
        spells: vec![("viegraf".into(), vec![])],
        bonus: vec![("viegraf".into(), PlayerBonus::default())],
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

/// L'unité `unit` sort, va jusqu'à l'ennemi et le frappe (son de coup `hit` entendu, PV de
/// l'ennemi entamés) dans le temps donné. Renvoie le temps (s) jusqu'au premier coup.
fn first_hit(unit: &str, hit: (&str, f64), seconds: f64) -> Option<f64> {
    let mut b = battle(unit, 250.0)?;
    let key = format!("+{unit}");
    let mut seen = false;
    for step in 0..(seconds / DT) as usize {
        b.step();
        seen |= (0..b.high()).any(|i| kind_key(&b, i) == key);
        let heard = b
            .events
            .iter()
            .any(|e| matches!(e, Event::Sound(n, v, _) if n == hit.0 && (v - hit.1).abs() < 1e-9));
        if heard {
            let enemy = (0..b.high()).find(|&i| !kind_key(&b, i).starts_with('+')).expect("l'ennemi");
            assert!(b.units().hp[enemy] < 1e6, "{unit} : coup entendu mais l'ennemi n'a rien perdu");
            return Some(step as f64 * DT);
        }
    }
    panic!(
        "{unit} : {} mais n'a pas frappé en {seconds} s",
        if seen { "sorti" } else { "jamais sorti" }
    );
}

#[test]
fn yeti_walks_in_strides_and_smashes() {
    let Some(t) = first_hit("yeti", ("hit_strike3", 0.7), 90.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    println!("yeti : premier coup après {t:.1} s");
}

#[test]
fn phantom_slashes() {
    let Some(t) = first_hit("phantom", ("hit_slash", 0.5), 60.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    println!("phantom : premier coup après {t:.1} s");
}

/// L'unité `unit` sort, s'approche de l'ennemi et lui fait perdre des PV dans le temps donné
/// (corps à corps, tir ou magie : peu importe). Renvoie le temps (s) jusqu'aux premiers dégâts.
fn first_damage(unit: &str, seconds: f64) -> Option<f64> {
    let mut b = battle(unit, 250.0)?;
    let key = format!("+{unit}");
    let mut seen = false;
    for step in 0..(seconds / DT) as usize {
        b.step();
        seen |= (0..b.high()).any(|i| kind_key(&b, i) == key);
        let enemy = (0..b.high()).find(|&i| !kind_key(&b, i).starts_with('+')).expect("l'ennemi");
        if b.units().hp[enemy] < 1e6 {
            return Some(step as f64 * DT);
        }
    }
    panic!("{unit} : {} mais n'a rien frappé en {seconds} s", if seen { "sorti" } else { "jamais sorti" });
}

/// Les unités ajoutées avec flash-toolkit/tools/add-unit.mjs (games/ew4/units-to-add.json).
#[test]
fn added_ew4_units_fight() {
    // (le Pixie soigne ses alliés au lieu de frapper : pas de dégâts à mesurer)
    for unit in ["centaur", "blackknight", "holypaladin", "sylph", "tiger", "valkyrie"] {
        let Some(t) = first_damage(unit, 90.0) else {
            eprintln!("assets absents : test ignoré");
            return;
        };
        println!("{unit} : premiers dégâts après {t:.1} s");
    }
}

/// Les unités d'Epic War 3 ajoutées avec flash-toolkit/tools/add-unit.mjs (games/ew3/units-to-add.json).
#[test]
fn added_ew3_units_fight() {
    for unit in ["zombie", "witch3", "barbare", "mermaid", "demon"] {
        let Some(t) = first_damage(unit, 90.0) else {
            eprintln!("assets absents : test ignoré");
            return;
        };
        println!("{unit} : premiers dégâts après {t:.1} s");
    }
}
