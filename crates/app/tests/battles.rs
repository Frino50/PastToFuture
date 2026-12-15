//! Batailles de référence : chaque scénario (`references/battles.json`) donne un niveau, un
//! héros, son armée et ses sorts, une graine et une suite d'ordres (drapeaux, sorts). La bataille
//! est préparée comme en jeu (`BattleScene::load`), rejouée, et doit retrouver tous les 100 pas
//! la même empreinte de son état visible : unités (sorte, camp, position, points de vie), mana,
//! résultat. L'empreinte ne dépend pas de la façon dont la simulation range ses données : on peut
//! la réorganiser librement, la moindre différence de déroulement est vue.
//!
//! Après un changement voulu des règles, les empreintes se réécrivent avec
//! `EW5_WRITE_REFERENCES=1 cargo test --release -p ew5 --test battles` ; sans le fichier, les
//! scénarios sont créés (`SCENARIOS`, ordres tirés une fois pour toutes).

use ew5::assets::Assets;
use ew5::scene::{BattleScene, GameSetup};
use ew5_sim::data::{parse_game_data, GameData, PlayerBonus};
use ew5_sim::{Battle, Command, Outcome};
use serde::{Deserialize, Serialize};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../references/battles.json");
/// Longueur d'un scénario (pas de 1/22 s : environ 3 minutes de bataille).
const STEPS: u64 = 4000;
/// Un ordre tous les `ORDER_EVERY` pas.
const ORDER_EVERY: u64 = 40;

/// Niveau, héros et graine de chaque scénario créé.
const SCENARIOS: [(i64, &str, u32); 10] = [
    (1, "viegraf", 1),
    (3, "skullknight", 2),
    (4, "etheriea", 3),
    (7, "viegraf", 4),
    (12, "skullknight", 5),
    (33, "etheriea", 6),
    (34, "viegraf", 7),
    (38, "skullknight", 8),
    (52, "etheriea", 9),
    (53, "viegraf", 10),
];

#[derive(Serialize, Deserialize)]
struct Scenario {
    stage: i64,
    hero: String,
    formation: Vec<String>,
    spells: Vec<String>,
    seed: u32,
    steps: u64,
    commands: Vec<Command>,
    /// empreinte de l'état tous les 100 pas
    snapshots: Vec<u32>,
}

impl Scenario {
    fn name(&self) -> String {
        format!("niveau {} ({}, graine {})", self.stage, self.hero, self.seed)
    }
}

/// Hasard des ordres créés (xorshift), indépendant de celui de la simulation.
struct Dice(u32);

impl Dice {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        f64::from(self.0) / f64::from(u32::MAX)
    }
    fn pick<'a, T>(&mut self, list: &'a [T]) -> &'a T {
        &list[((self.next() * list.len() as f64) as usize).min(list.len() - 1)]
    }
}

/// Un scénario neuf : l'armée du héros (les 5 premières unités de sa faction, par numéro) et ses
/// sorts, des
/// ordres au hasard sur toute la longueur du niveau.
fn create(data: &GameData, stage: i64, hero: &str, seed: u32) -> Scenario {
    let h = data.units.iter().find(|u| u.name_id == hero).expect("héros");
    let faction = h.desc.split_whitespace().next().unwrap_or_default().to_string();
    let mut army: Vec<_> = data.units.iter().filter(|u| u.desc == format!("{faction} unit")).collect();
    army.sort_by_key(|u| u.id);
    let formation: Vec<String> = army.iter().take(5).map(|u| u.name_id.clone()).collect();
    let spells: Vec<String> = h
        .abilities
        .iter()
        .filter(|a| a.starts_with("s_") || a.starts_with("b_"))
        .cloned()
        .collect();
    let length = data.stages.iter().find(|s| s.id == stage).map_or(2000.0, |s| s.length);
    let mut dice = Dice(seed.wrapping_mul(2_654_435_761) | 1);
    let mut commands = Vec::new();
    for step in (0..STEPS).step_by(ORDER_EVERY as usize) {
        let x = dice.next() * length;
        if spells.is_empty() || dice.next() < 0.6 {
            let slot = (dice.next() * (formation.len() as f64 + 1.0)) as i32 - 1;
            commands.push(Command::Flag {
                step,
                slot: slot.into(),
                x,
            });
        } else {
            let name = dice.pick(&spells).clone();
            commands.push(Command::Spell { step, name, x, cost: 0.0 });
        }
    }
    Scenario {
        stage,
        hero: hero.to_string(),
        formation,
        spells,
        seed,
        steps: STEPS,
        commands,
        snapshots: Vec::new(),
    }
}

/// Empreinte (FNV-1a) de l'état visible : unités vivantes triées, mana, résultat.
fn snapshot(b: &Battle) -> u32 {
    let u = b.units();
    let kinds = &b.setup().kinds;
    let mut units: Vec<(u8, &str, u32, u32, u32)> = (0..b.high())
        .filter(|&i| u.alive[i] != 0)
        .map(|i| {
            (
                u.team[i],
                kinds[u.kind[i] as usize].key.as_str(),
                u.x[i].to_bits(),
                u.y[i].to_bits(),
                u.hp[i].to_bits(),
            )
        })
        .collect();
    units.sort();
    let mut h: u32 = 0x811c_9dc5;
    let mut eat = |bytes: &[u8]| {
        for &c in bytes {
            h = (h ^ u32::from(c)).wrapping_mul(0x0100_0193);
        }
    };
    for (team, kind, x, y, hp) in units {
        eat(&[team]);
        eat(kind.as_bytes());
        eat(&x.to_le_bytes());
        eat(&y.to_le_bytes());
        eat(&hp.to_le_bytes());
    }
    eat(&b.mana.to_bits().to_le_bytes());
    eat(&[match b.result {
        None => 0,
        Some(Outcome::Win) => 1,
        Some(_) => 2,
    }]);
    h
}

/// Rejoue un scénario : empreintes tous les 100 pas.
fn replay(assets: &Assets, data: &GameData, s: &Scenario) -> Vec<u32> {
    let setup = GameSetup {
        heroes: Vec::new(),
        stage: s.stage,
        hero: s.hero.clone(),
        formation: s.formation.clone(),
        spells: vec![(s.hero.clone(), s.spells.clone())],
        bonus: vec![(
            s.hero.clone(),
            PlayerBonus {
                abilities: vec![],
                item: 0,
            },
        )],
    };
    let scene = pollster::block_on(BattleScene::load(assets, data, &setup, s.seed)).unwrap_or_else(|e| panic!("{} : {e}", s.name()));
    let mut b = scene.battle;
    let mut next = 0;
    let mut sums = Vec::new();
    while b.steps < s.steps {
        while next < s.commands.len() && s.commands[next].step() <= b.steps {
            b.apply(&s.commands[next]);
            next += 1;
        }
        b.step();
        b.take_events();
        if b.steps.is_multiple_of(100) {
            sums.push(snapshot(&b));
        }
    }
    sums
}

#[test]
fn same_battles_as_references() {
    let assets = Assets::new();
    let Ok(bytes) = pollster::block_on(assets.read("data/game.json")) else {
        eprintln!("assets absents : test ignoré");
        return;
    };
    let data = parse_game_data(&bytes).unwrap();
    if std::env::var_os("EW5_WRITE_REFERENCES").is_some() {
        let mut scenarios: Vec<Scenario> = match std::fs::read_to_string(FILE) {
            Ok(text) => serde_json::from_str(&text).expect("battles.json illisible"),
            Err(_) => SCENARIOS
                .iter()
                .map(|&(stage, hero, seed)| create(&data, stage, hero, seed))
                .collect(),
        };
        for s in &mut scenarios {
            s.snapshots = replay(&assets, &data, s);
        }
        std::fs::write(FILE, serde_json::to_string_pretty(&scenarios).unwrap()).unwrap();
        println!("{} scénarios écrits dans references/battles.json", scenarios.len());
        return;
    }
    let text = std::fs::read_to_string(FILE).expect("references/battles.json absent (EW5_WRITE_REFERENCES=1 pour le créer)");
    let scenarios: Vec<Scenario> = serde_json::from_str(&text).expect("battles.json illisible");
    assert!(!scenarios.is_empty(), "aucun scénario");
    for s in &scenarios {
        let sums = replay(&assets, &data, s);
        if let Some(k) = sums.iter().zip(&s.snapshots).position(|(a, b)| a != b) {
            panic!("{} : diverge entre les pas {} et {}", s.name(), k * 100, (k + 1) * 100);
        }
        assert_eq!(sums.len(), s.snapshots.len(), "{}", s.name());
        println!("{} : {} empreintes identiques", s.name(), sums.len());
    }
}
