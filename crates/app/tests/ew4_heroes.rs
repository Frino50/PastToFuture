//! Héros venus d'Epic War 4 : Popo (boule à pointes tirée en cloche, qui éclate en aiguilles), Simon
//! (pics de glace, trois coups) et Cassandra (trois flèches de foudre). Chacun, envoyé à l'assaut
//! au niveau 1 contre un seul ennemi très résistant, doit l'atteindre avec son attaque d'origine
//! (Hero2Dwarf.as, Hero3Wizard.as, Hero4Unicorn.as) et lui faire perdre des points de vie.

use ew5::assets::Assets;
use ew5::scene::{BattleScene, GameSetup};
use ew5_sim::battle::{Event, DT};
use ew5_sim::data::{parse_game_data, PlayerBonus};
use ew5_sim::setup::Squad;
use ew5_sim::Battle;

/// Bataille du niveau 1 avec le héros `hero` seul (formation vide), contre un seul ennemi très
/// résistant posté en `enemy_x`. None sans les assets.
fn battle(hero: &str, enemy_x: f64) -> Option<Battle> {
    let assets = Assets::new();
    let data = parse_game_data(&pollster::block_on(assets.read("data/game.json")).ok()?).unwrap();
    let setup = GameSetup {
        heroes: Vec::new(),
        stage: 1,
        hero: hero.into(),
        formation: vec![],
        spells: vec![(hero.into(), vec![])],
        bonus: vec![(hero.into(), PlayerBonus::default())],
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

/// Le héros part à l'assaut et touche l'ennemi : son `hit` entendu et PV de l'ennemi entamés.
/// Renvoie le temps (s) jusqu'à la première touche.
fn first_hit(hero: &str, hit: (&str, f64)) -> Option<f64> {
    let mut b = battle(hero, 600.0)?;
    let h = b.hero().expect("le héros");
    let enemy = (0..b.high()).find(|&i| i != h).expect("l'ennemi");
    b.set_flag(Squad::Hero(0), ew5::scene::MARCH_X);
    for step in 0..(60.0 / DT) as usize {
        b.step();
        let heard = b
            .events
            .iter()
            .any(|e| matches!(e, Event::Sound(n, v, _) if n == hit.0 && (v - hit.1).abs() < 1e-9));
        if heard {
            assert!(b.units().hp[enemy] < 1e6, "{hero} : touche entendue mais l'ennemi n'a rien perdu");
            return Some(step as f64 * DT);
        }
    }
    panic!("{hero} : n'a pas touché l'ennemi en 60 s");
}

#[test]
fn popo_shells_with_spiked_balls() {
    // la boule part en cloche et éclate en aiguilles : touche d'une aiguille (SPIKE_NEEDLE)
    let Some(t) = first_hit("popo", ("hit_stab2", 0.5)) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    println!("popo : première touche après {t:.1} s");
}

#[test]
fn simon_raises_ice_spikes() {
    let Some(t) = first_hit("simon", ("hit_strike", 0.5)) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    println!("simon : première touche après {t:.1} s");
}

#[test]
fn cassandra_shoots_thunder_arrows() {
    let Some(t) = first_hit("cassandra", ("se_shock", 0.4)) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    println!("cassandra : première touche après {t:.1} s");
}

/// La boule de Popo part en cloche (elle monte d'abord), explose en l'air au bout de son vol
/// (SpikeBall.as : 30 images) et lance ses 11 aiguilles en étoile.
#[test]
fn popo_ball_bursts_into_needles() {
    let Some(mut b) = battle("popo", 600.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    b.set_flag(Squad::Hero(0), ew5::scene::MARCH_X);
    let count = |b: &Battle, name: &str| {
        let fx = b.effects();
        (0..b.fx_count())
            .filter(|&i| b.setup().fx_kinds[fx.kind[i] as usize].name == name)
            .count()
    };
    let (mut ball_top, mut ball_start, mut most_needles) = (f64::INFINITY, None, 0);
    for _ in 0..(60.0 / DT) as usize {
        b.step();
        let fx = b.effects();
        for i in 0..b.fx_count() {
            if b.setup().fx_kinds[fx.kind[i] as usize].name == "spike_ball_mc" {
                let y = f64::from(fx.y[i]);
                ball_start.get_or_insert(y);
                ball_top = ball_top.min(y);
            }
        }
        most_needles = most_needles.max(count(&b, "spike_ball_needle"));
        if most_needles >= 11 {
            break;
        }
    }
    let start = ball_start.expect("Popo n'a pas tiré");
    assert!(
        ball_top < start - 20.0,
        "la boule doit monter (départ {start}, plus haut {ball_top})"
    );
    assert_eq!(most_needles, 11, "la boule doit lancer 11 aiguilles");
}
