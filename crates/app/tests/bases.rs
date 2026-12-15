//! Niveaux à bases (façon EW4) : 3 héros, leurs emplacements, le retour d'un héros mort, la
//! victoire en détruisant la base ennemie et la défaite si la nôtre tombe.

use ew5::assets::Assets;
use ew5::scene::{BattleScene, GameSetup};
use ew5_sim::data::{parse_game_data, PlayerBonus};
use ew5_sim::setup::{Setup, Squad};
use ew5_sim::{Battle, Outcome};

const FORMATION: [&str; 6] = ["hobbit", "elf", "dwarf", "wizard", "amazon", "paladin"];

fn setup(stage: i64) -> Option<Setup> {
    let assets = Assets::new();
    let data = parse_game_data(&pollster::block_on(assets.read("data/game.json")).ok()?).unwrap();
    let heroes: Vec<String> = ["viegraf", "etheriea", "skullknight"].map(String::from).into();
    let s = GameSetup {
        stage,
        hero: heroes[0].clone(),
        heroes: heroes.clone(),
        formation: FORMATION.map(String::from).into(),
        spells: heroes.iter().map(|h| (h.clone(), vec![])).collect(),
        bonus: heroes.iter().map(|h| (h.clone(), PlayerBonus::default())).collect(),
    };
    Some(pollster::block_on(BattleScene::load(&assets, &data, &s, 1)).unwrap().battle.setup().clone())
}

#[test]
fn three_heroes_and_two_bases() {
    let Some(s) = setup(101) else { return };
    let b = Battle::new(s, 1);
    assert_eq!(b.hero_count(), 3);
    assert!((0..3).all(|h| b.hero_hp_of(h) > 0.0));
    assert!(b.base_hp(0).is_some() && b.base_hp(1).is_some());
}

#[test]
fn enemy_base_falls_means_win() {
    let Some(mut s) = setup(101) else { return };
    s.stage.enemy_base.as_mut().unwrap().hp = Some(1.0);
    let mut b = Battle::new(s, 1);
    for h in 0..3 {
        b.set_flag(Squad::Hero(h), 1900.0);
    }
    for _ in 0..24 * 400 {
        b.step();
        if b.result.is_some() {
            break;
        }
    }
    assert_eq!(b.result, Some(Outcome::Win));
}

#[test]
fn player_base_falls_means_lose() {
    let Some(mut s) = setup(125) else { return };
    s.stage.player_base.as_mut().unwrap().hp = Some(1.0);
    let mut b = Battle::new(s, 1);
    for _ in 0..24 * 600 {
        b.step();
        if b.result.is_some() {
            break;
        }
    }
    let u = b.units();
    let near: Vec<f64> = (0..b.high()).filter(|&i| u.team[i] == 1).map(|i| u.x[i] as f64).collect();
    assert_eq!(b.result, Some(Outcome::Lose), "base {:?} ennemis {:?}", b.base_hp(0), near);
}

#[test]
fn dead_hero_returns_and_blocks_its_slots() {
    let Some(mut s) = setup(125) else { return };
    s.stage.player_base.as_mut().unwrap().hp = Some(1e9);
    let mut b = Battle::new(s, 1);
    b.set_flag(Squad::Hero(0), 1990.0);
    let mut dead_at = None;
    for step in 0..24 * 600 {
        b.step();
        if dead_at.is_none() && b.hero_respawn(0).is_some() {
            dead_at = Some(step);
            // héros mort : les héros 1 et 2 sont toujours là
            assert!(b.hero_hp_of(1) > 0.0 || b.hero_respawn(1).is_some());
        }
        if dead_at.is_some() && b.hero_respawn(0).is_none() && b.hero_hp_of(0) > 0.0 {
            return; // revenu
        }
    }
    panic!("le héros n'est jamais mort puis revenu (mort à {dead_at:?})");
}

/// Une unité ne sert qu'un seul héros : la remettre ailleurs l'échange, les doublons d'une
/// ancienne sauvegarde sont vidés, et un emplacement vide garde sa place sans rien faire sortir.
#[test]
fn a_unit_serves_one_hero_only() {
    let Ok(bytes) = pollster::block_on(Assets::new().read("data/game.json")) else { return };
    let data = parse_game_data(&bytes).unwrap();
    std::env::set_var("EW5_SAVE_DIR", std::env::temp_dir().join("ew5-bases-test"));
    let mut save = ew5::save::Save::new(&data);
    save.ensure_war(&data);
    let start = save.war_units(&data);
    assert_eq!(start[..3], ["hobbit", "dwarf", "elf"]);
    // l'elfe passe sur l'emplacement 0 : le hobbit prend sa place
    save.set_unit(0, "elf");
    let units = save.war_units(&data);
    assert_eq!((units[0].as_str(), units[2].as_str()), ("elf", "hobbit"));
    // doublon venu d'ailleurs : seul le premier reste
    save.data.squad_units = ["elf", "elf", "", "", "", ""].map(String::from).into();
    assert_eq!(save.war_units(&data), ["elf", "", "", "", "", ""]);

    let setup = save.war_setup(&data, 101);
    let assets = Assets::new();
    let scene = pollster::block_on(BattleScene::load(&assets, &data, &setup, 1)).unwrap();
    let slots = &scene.battle.setup().slots;
    assert_eq!(slots.len(), 6, "les emplacements vides gardent leur place");
    let mut b = Battle::new(scene.battle.setup().clone(), 1);
    for _ in 0..24 * 60 {
        b.step();
    }
    assert!(b.group_count(slots[0].group) > 0);
    assert!((1..6).all(|s| b.group_count(slots[s].group) == 0));
}
