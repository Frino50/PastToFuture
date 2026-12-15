//! Actions hors de l'attaque : le bomber se tue, fonce et explose dans son animation de mort ;
//! le phénix au repos brûle les ennemis qui touchent son corps ; le Golem et l'Iron Fortress marchent par
//! à-coups ; le château fait sortir des hobbits, l'autel soigne.

use ew5::assets::Assets;
use ew5::scene::{BattleScene, GameSetup};
use ew5_sim::battle::{Event, State, DT};
use ew5_sim::data::{parse_game_data, PlayerBonus};
use ew5_sim::setup::Squad;
use ew5_sim::Battle;

/// Bataille du niveau 1 avec `unit` dans la formation, contre un seul ennemi très résistant
/// posté en `enemy_x`. None sans les assets.
fn battle(unit: &str, enemy_x: f64) -> Option<Battle> {
    battle_with("viegraf", &[unit], None, enemy_x)
}

fn battle_with(hero: &str, formation: &[&str], spell: Option<&str>, enemy_x: f64) -> Option<Battle> {
    let assets = Assets::new();
    let data = parse_game_data(&pollster::block_on(assets.read("data/game.json")).ok()?).unwrap();
    let setup = GameSetup {
        heroes: Vec::new(),
        stage: 1,
        hero: hero.into(),
        formation: formation.iter().map(|&u| u.into()).collect(),
        spells: vec![(hero.into(), spell.into_iter().map(String::from).collect())],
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
    let Some(mut b) = battle("legendaryphoenix", 300.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    // le phénix, collé à l'ennemi pendant la recharge de son attaque, le brûle au repos (son
    // propre à ce coup)
    for _ in 0..3000 {
        b.step();
        let resting = (0..b.high()).any(|i| kind_key(&b, i) == "+legendaryphoenix" && b.units().state[i] == State::Idle);
        if resting && heard(&b, "hit_strike3", 0.3) {
            return;
        }
    }
    panic!("le phénix au repos doit brûler l'ennemi qui le touche");
}

/// Le héros marche tout droit vers la caverne de gobelins du niveau 3 : ses coups ont des élans
/// (le chevalier avance pendant son attaque), qui doivent s'arrêter au contact. Il reste devant la
/// caverne tant qu'elle tient, au lieu de la traverser et de continuer.
#[test]
fn hero_dashes_stop_at_the_cave() {
    let assets = Assets::new();
    let Ok(bytes) = pollster::block_on(assets.read("data/game.json")) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let data = parse_game_data(&bytes).unwrap();
    let setup = GameSetup {
        heroes: Vec::new(),
        stage: 3,
        hero: "viegraf".into(),
        formation: vec!["hobbit".into(), "dwarf".into()],
        spells: vec![("viegraf".into(), vec![])],
        bonus: vec![("viegraf".into(), PlayerBonus::default())],
    };
    let mut b = pollster::block_on(BattleScene::load(&assets, &data, &setup, 1)).unwrap().battle;
    let cave = (0..b.high()).find(|&i| kind_key(&b, i) == "portalcave").expect("caverne");
    let hero = b.hero().expect("héros");
    b.set_flag(Squad::Hero(0), ew5::scene::MARCH_X);
    let mut attacks = 0;
    for step in 0..(60.0 / DT) as usize {
        b.step();
        b.take_events();
        let u = b.units();
        if u.state[cave] == State::Dead || u.state[hero] == State::Dead {
            break;
        }
        attacks += usize::from(u.state[hero] == State::Attack);
        assert!(
            u.x[hero] < u.x[cave],
            "le héros en {} a traversé la caverne en {} (pas {step}, {:?})",
            u.x[hero],
            u.x[cave],
            u.state[hero]
        );
    }
    assert!(attacks > 0, "le héros n'a jamais attaqué");
}

/// Secondes mises par la première unité `unit` de la formation pour aller de son entrée à x = 50
/// (le drapeau est à 100). None si elle n'y arrive pas en une minute.
fn time_to_flag(unit: &str) -> Option<f64> {
    let mut b = battle(unit, 3000.0)?;
    let key = format!("+{unit}");
    let mut start = None;
    for step in 0..(60.0 / DT) as usize {
        b.step();
        let Some(i) = (0..b.high()).find(|&i| kind_key(&b, i) == key) else {
            continue;
        };
        let t = step as f64 * DT;
        let t0 = *start.get_or_insert(t);
        if b.units().x[i] >= 50.0 {
            return Some(t - t0);
        }
    }
    None
}

#[test]
fn golem_and_gaia_walk_in_strides() {
    if pollster::block_on(Assets::new().read("data/game.json")).is_err() {
        eprintln!("assets absents : test ignoré");
        return;
    }
    // le golem (vitesse 0 dans ses statistiques) avance pendant ses pas : 1 px par image sur 42
    // des 59 images de sa marche, environ 16 px/s
    let golem = time_to_flag("golem").expect("le golem doit marcher");
    // l'Iron Fortress ne bondit que de 67 px par tour de marche (180 images), environ 8 px/s
    let fortress = time_to_flag("ironfortress").expect("l'Iron Fortress doit marcher");
    println!("golem : {golem:.1} s, Iron Fortress : {fortress:.1} s");
    assert!((5.0..20.0).contains(&golem), "golem : {golem} s");
    assert!(fortress > 8.0, "Iron Fortress trop rapide : {fortress} s");
}

/// Bataille avec un bâtiment du joueur construit en `x` (sans payer de mana).
fn with_building(hero: &str, spell: &str, x: f64, enemy_x: f64) -> Option<Battle> {
    let mut b = battle_with(hero, &["hobbit"], Some(spell), enemy_x)?;
    b.step();
    assert!(b.cast_spell(spell, x, 0.0), "{spell} : rien construit");
    Some(b)
}

#[test]
fn building_spells_build() {
    for (hero, spell) in [("skullknight", "b_castle"), ("etheriea", "b_altar"), ("viegraf", "b_wall")] {
        if with_building(hero, spell, 300.0, 3000.0).is_none() {
            eprintln!("assets absents : test ignoré");
            return;
        }
    }
}

#[test]
fn castle_sends_hobbits() {
    let Some(mut b) = with_building("skullknight", "b_castle", 300.0, 3000.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let hobbits = |b: &Battle| {
        (0..b.high())
            .filter(|&i| b.units().alive[i] != 0 && b.units().group[i] == 82)
            .count()
    };
    for _ in 0..(20.0 / DT) as usize {
        b.step();
    }
    // un hobbit tout de suite, puis un toutes les 4,4 à 8,7 s
    let n = hobbits(&b);
    assert!((3..=5).contains(&n), "hobbits sortis du château en 20 s : {n}");
}

/// Les sorts alliés (soin, rage, régénération, bouclier) touchent toutes les unités de leur zone,
/// comme dans le jeu Flash ; seuls les sorts contre l'ennemi s'arrêtent à 11 cibles.
#[test]
fn ally_spells_reach_every_unit_in_their_area() {
    let formation = ["hobbit", "dwarf", "elf", "wizard", "amazon"];
    let Some(mut b) = battle_with("viegraf", &formation, Some("s_rage"), 3000.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    // l'armée rassemblée autour de son drapeau
    for _ in 0..(20.0 / DT) as usize {
        b.step();
    }
    let (x0, x1, _) = b.spell_area("s_rage").expect("zone de la rage");
    let army: Vec<usize> = (0..b.high())
        .filter(|&i| b.units().alive[i] != 0 && b.units().team[i] == 0 && b.units().state[i] != State::Dead)
        .collect();
    let x = army.iter().map(|&i| f64::from(b.units().x[i])).sum::<f64>() / army.len() as f64;
    let inside: Vec<usize> = army
        .iter()
        .copied()
        .filter(|&i| (x + x0..=x + x1).contains(&f64::from(b.units().x[i])))
        .collect();
    assert!(inside.len() > 11, "seulement {} unités dans la zone : le test ne prouve rien", inside.len());
    assert!(b.cast_spell("s_rage", x, 0.0), "rage non lancée");
    for _ in 0..(5.0 / DT) as usize {
        b.step();
    }
    let missed = inside.iter().filter(|&&i| b.units().t_rage[i] <= 0.0).count();
    assert_eq!(missed, 0, "{missed} des {} unités de la zone sans rage", inside.len());
}

/// La lance du Centaurion perce, comme dans le jeu Flash : elle continue sa course après une
/// touche et frappe jusqu'à 3 ennemis. Contre un groupe serré, plus d'une touche par lance.
#[test]
fn centaurion_spears_pierce() {
    let assets = Assets::new();
    let Ok(bytes) = pollster::block_on(assets.read("data/game.json")) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let data = parse_game_data(&bytes).unwrap();
    let setup = GameSetup {
        heroes: Vec::new(),
        stage: 1,
        hero: "viegraf".into(),
        formation: vec!["centaurion".into()],
        spells: vec![("viegraf".into(), vec![])],
        bonus: vec![("viegraf".into(), PlayerBonus::default())],
    };
    let mut setup = pollster::block_on(BattleScene::load(&assets, &data, &setup, 1))
        .unwrap()
        .battle
        .setup()
        .clone();
    // un groupe de 5 ennemis immobiles et très résistants, devant les centaures
    setup.stage.units.retain(|u| u.role != "object");
    setup.stage.units.truncate(1);
    let mut enemy = setup.stage.units[0].clone();
    enemy.role = "unit".into();
    enemy.hp = Some(1e6);
    setup.stage.units = (0..5)
        .map(|k| {
            let mut e = enemy.clone();
            e.x = 700.0 + k as f64 * 15.0;
            e
        })
        .collect();
    setup.stage.portals.clear();
    setup.stage.waves.clear();
    let mut b = Battle::new(setup, 1);
    b.set_flag(Squad::Slot(0), 350.0);
    let (mut shots, mut hits) = (0, 0);
    for _ in 0..(40.0 / DT) as usize {
        b.step();
        shots += b.events.iter().filter(|e| matches!(e, Event::Sound(n, ..) if n == "se_shoot2")).count();
        hits += b.events.iter().filter(|e| matches!(e, Event::Sound(n, ..) if n == "hit_stab2")).count();
        b.take_events();
    }
    assert!(shots >= 5, "les centaures n'ont tiré que {shots} lances");
    let per_spear = hits as f64 / shots as f64;
    assert!(per_spear > 1.2, "{hits} touches pour {shots} lances : les lances ne percent pas");
}

/// Les Power Goblins : un seul emplacement fait sortir les 5 goblins, un de chaque couleur.
#[test]
fn power_goblins_send_one_of_each() {
    let Some(mut b) = battle_with("viegraf", &["powergoblins"], None, 3000.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    assert_eq!(b.setup().slots.len(), 1, "un seul emplacement");
    for _ in 0..(60.0 / DT) as usize {
        b.step();
    }
    let mut keys: Vec<String> = (0..b.high())
        .filter(|&i| b.units().alive[i] != 0 && b.units().group[i] == b.setup().slots[0].group)
        .map(|i| kind_key(&b, i).to_string())
        .collect();
    keys.sort();
    assert_eq!(keys, ["+bluegoblin", "+greengoblin", "+pinkgoblin", "+redgoblin", "+yellowgoblin"]);
}

#[test]
fn altar_heals_allies() {
    // l'autel au milieu des troupes (drapeau en 100), un ennemi à portée : il s'anime et soigne
    // les alliés autour de lui
    let Some(mut b) = with_building("etheriea", "b_altar", 110.0, 200.0) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    for _ in 0..(30.0 / DT) as usize {
        b.step();
        if b.events.iter().any(|e| matches!(e, Event::Text(t, ..) if t.starts_with('+'))) {
            return;
        }
    }
    panic!("l'autel n'a soigné personne");
}
