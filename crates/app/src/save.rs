//! Sauvegarde (calquée sur DataManager.as du jeu d'origine), en JSON : un emplacement par héros (`ew5-remake-save-<héros>`).
//!   unités : par identifiant → statut (0 verrouillée, 1 débloquée, 2 équipée), expérience,
//!            objet, compétences 1..9 (identifiant de compétence débloquée, 0 sinon)
//!   niveaux : nombre de victoires par niveau normal (12), extra (8) et épreuve (5)

use std::collections::BTreeMap;

use ew5_sim::data::{GameData, PlayerBonus, StageData};
use serde::{Deserialize, Serialize};

use crate::storage;

/// Nom historique gardé tel quel : changer la clé ferait perdre les sauvegardes existantes.
fn key(hero: i64) -> String {
    format!("ew5-remake-save-{hero}")
}
/// Outil de développement : chaque héros chargé a sa partie terminée à 100 % (`complete_all`),
/// tout de suite enregistrée. `EW5_UNLOCK_ALL=1` sur PC, `?unlockall` dans l'adresse sur le web.
fn unlock_all_requested() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.location().search().ok())
            .is_some_and(|s| s.contains("unlockall"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os("EW5_UNLOCK_ALL").is_some()
    }
}

/// Niveaux comptés dans la progression (getStageClear : 12 normaux, 8 extra, 5 épreuves).
const STAGE_TOTAL: usize = 25;

/// Nombre écrit sans décimale s'il est entier (15, pas 15.0), comme les sauvegardes déjà écrites.
fn js_number<S: serde::Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    if v.fract() == 0.0 && v.abs() < 9e15 {
        s.serialize_i64(*v as i64)
    } else {
        s.serialize_f64(*v)
    }
}

fn is_zero(v: &i64) -> bool {
    *v == 0
}

fn js_number_opt<S: serde::Serializer>(v: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    match v {
        Some(v) => js_number(v, s),
        None => s.serialize_none(),
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct UnitSave {
    pub stat: i64,
    #[serde(serialize_with = "js_number")]
    pub exp: f64,
    pub item: i64,
    pub abilities: Vec<i64>,
}

/// Les 5 goblins de l'Extra 6, séparés en 0.0.2 (unités 63 à 67), ne forment plus qu'une unité,
/// les Power Goblins (69) : elle reprend la progression du plus avancé et son objet, prend la
/// place du premier équipé ; les objets des autres retournent dans l'inventaire.
pub fn merge_power_goblins(d: &mut SaveData) {
    const OLD: std::ops::RangeInclusive<i64> = 63..=67;
    const TEAM: i64 = 69;
    let old: Vec<(i64, UnitSave)> = OLD.filter_map(|id| d.units.get(&id).filter(|u| u.stat > 0).map(|u| (id, u.clone()))).collect();
    if old.is_empty() {
        return;
    }
    let best = old.iter().max_by(|a, b| a.1.exp.total_cmp(&b.1.exp)).map(|(id, _)| *id).expect("un goblin");
    let mut team = d.units.get(&best).cloned().unwrap_or_default();
    for (id, u) in &old {
        if *id != best && u.item > 0 {
            if let Some(c) = usize::try_from(u.item - 1).ok().and_then(|k| d.items.get_mut(k)) {
                *c += 1;
            }
        }
    }
    let mut placed = false;
    for e in d.equip.iter_mut() {
        if OLD.contains(e) {
            *e = if placed { 0 } else { TEAM };
            placed = true;
        }
    }
    team.stat = if placed { 2 } else { 1 };
    d.units.insert(TEAM, team);
    for id in OLD {
        d.units.insert(id, UnitSave::default());
    }
}

impl Default for UnitSave {
    fn default() -> Self {
        Self {
            stat: 0,
            exp: 0.0,
            item: 0,
            abilities: vec![0; 9],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SaveData {
    pub version: i64,
    pub hero_id: i64,
    pub units: BTreeMap<i64, UnitSave>,
    /// unit_equip1..6_id
    pub equip: Vec<i64>,
    pub items: Vec<i64>,
    pub stage_normal: Vec<i64>,
    pub stage_extra: Vec<i64>,
    pub stage_trial: Vec<i64>,
    #[serde(serialize_with = "js_number")]
    pub bgm_volume: f64,
    #[serde(serialize_with = "js_number")]
    pub se_volume: f64,
    pub help_battle: i64,
    /// opt_show_blood, opt_show_health_bar (1 par défaut)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_blood: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_health_bar: Option<i64>,
    /// vitesse des batailles, 1 à 3 (1 par défaut) ; ajoutée par la version HD
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_speed: Option<i64>,
    /// achiev_stat : 10 succès (0 non obtenu, 2 obtenu)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub achiev: Option<Vec<i64>>,
    /// total_kill
    #[serde(default, skip_serializing_if = "Option::is_none", serialize_with = "js_number_opt")]
    pub total_kill: Option<f64>,
    // --- campagne façon EW4 (voir war.rs) ---
    /// victoires de chaque niveau de la campagne (101 à 125)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub war: Vec<i64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub war_init: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub gold: i64,
    /// niveau de chaque nœud de l'arbre
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tree: BTreeMap<String, i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub squad_heroes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub squad_units: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub squad_spells: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hero_items: Vec<i64>,
}

/// Succès (WorldMapAchievement) : nom, description, récompense.
pub const ACHIEVEMENTS: [(&str, &str, &str); 10] = [
    ("Perservering Warrior", "Beat half of normal stages", "Portable Mjolnir"),
    ("Ruler of the Worlds", "Beat all normal stages", "Phoenix Badge"),
    ("Complete Conquest", "Beat all extra stages", "Unlock Black Dragon"),
    ("Glorious Achievement", "Beat all trial stages", "Unlock Lord Of Hell"),
    ("The Doombringer", "Slay 5000 Units", "Unlock White Tiger"),
    ("Living Deity", "Complete All Hero Upgrade", "Unlock Golem"),
    ("Master of the Wilds", "Defeat Goblin Ranger", "Unlock Iron Fortress"),
    ("The Ultimate Foe", "Defeat The End Of Hope", "Unlock Inferno"),
    ("Inspiring Hero", "Unlock 20 Units", " Omega Seal"),
    ("Absolute Tyrant", "Unlock All Units", "Artlogic's Badge"),
];

/// Ce que l'écran des résultats affiche (applyResult).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rewards {
    pub exp: f64,
    pub bonus: f64,
    pub unit_id: i64,
    pub unit_name: String,
    pub item_id: i64,
    pub item_name: String,
}

pub struct Save {
    pub data: SaveData,
}

impl Save {
    pub fn new(game: &GameData) -> Self {
        Self {
            data: Self::fresh(game, 1),
        }
    }

    fn read(hero: i64) -> Option<SaveData> {
        let raw = storage::read(&key(hero))?;
        serde_json::from_str::<SaveData>(&raw).ok().filter(|d| d.version == 1)
    }

    pub fn write(&self) {
        if let Ok(json) = serde_json::to_string(&self.data) {
            storage::write(&key(self.data.hero_id), &json);
        }
    }

    /// loadData : charge l'emplacement du héros ; false (et partie vierge) s'il est vide.
    pub fn load(&mut self, game: &GameData, hero: i64) -> bool {
        let found = match Self::read(hero) {
            Some(mut d) => {
                merge_power_goblins(&mut d);
                self.data = d;
                true
            }
            None => {
                self.data = Self::fresh(game, hero);
                false
            }
        };
        if unlock_all_requested() {
            if !found {
                self.equip_starting();
            }
            self.complete_all(game);
            self.write();
            return true;
        }
        found
    }

    /// deleteData : efface l'emplacement du héros.
    pub fn erase(&mut self, game: &GameData, hero: i64) {
        storage::remove(&key(hero));
        if self.data.hero_id == hero {
            self.data = Self::fresh(game, hero);
        }
    }

    fn cleared(d: &SaveData) -> usize {
        let old = d.stage_normal.iter().chain(&d.stage_extra).chain(&d.stage_trial).filter(|&&v| v >= 1).count();
        old.max(d.war.iter().filter(|&&v| v >= 1).count())
    }

    /// getStageClear : pourcentage des 25 niveaux gagnés au moins une fois.
    pub fn progress(&self) -> usize {
        Self::cleared(&self.data) * 100 / STAGE_TOTAL
    }

    /// Progression de l'emplacement d'un héros, sans le charger ; None s'il est vide.
    pub fn progress_of(hero: i64) -> Option<usize> {
        Self::read(hero).map(|d| Self::cleared(&d) * 100 / STAGE_TOTAL)
    }

    /// CoverHeroSelect.startClick (nouvelle partie) : les deux unités de départ du héros.
    pub fn equip_starting(&mut self) {
        let (a, b) = match self.data.hero_id {
            2 => (18, 16),
            3 => (20, 27),
            // héros d'Epic War 4 : Popo avec les nains, Simon avec le magicien et l'elfe,
            // Cassandra avec l'elfe et le centaure
            4 => (11, 25),
            5 => (13, 12),
            6 => (12, 16),
            _ => (10, 11),
        };
        self.data.equip[0] = a;
        self.data.equip[1] = b;
        self.unit(a).stat = 2;
        self.unit(b).stat = 2;
    }

    /// DataManager.resetGameData : chaque héros commence avec sa 1re compétence.
    pub fn fresh(game: &GameData, hero: i64) -> SaveData {
        let mut units: BTreeMap<i64, UnitSave> = game.units.iter().map(|u| (u.id, UnitSave::default())).collect();
        // unit_heroknight = "0,0,0,51,…", heroqueen 59, herodemon 51 ; héros d'Epic War 4 : Popo
        // First Aid (51), Simon Heal (52), Cassandra Rain of Arrow (60)
        for (id, ab) in [(1, 51), (2, 59), (3, 51), (4, 51), (5, 52), (6, 60)] {
            units.entry(id).or_default().abilities[0] = ab;
        }
        SaveData {
            version: 1,
            hero_id: hero,
            units,
            equip: vec![0; 6],
            items: vec![0; 30],
            stage_normal: vec![0; 12],
            stage_extra: vec![0; 8],
            stage_trial: vec![0; 5],
            bgm_volume: 1.0,
            se_volume: 3.0,
            help_battle: 0,
            show_blood: None,
            show_health_bar: None,
            game_speed: None,
            achiev: None,
            total_kill: None,
            war: Vec::new(),
            war_init: false,
            gold: 0,
            tree: BTreeMap::new(),
            squad_heroes: Vec::new(),
            squad_units: Vec::new(),
            squad_spells: Vec::new(),
            hero_items: Vec::new(),
        }
    }

    /// Outil de développement : partie terminée à 100 % (niveaux, succès, unités, y compris celles
    /// ajoutées par la version HD, compétences, objets en 10 exemplaires). Les unités déjà
    /// équipées le restent ; les 5 goblins de l'Extra 6 ne sortent qu'ensemble (Power Goblins).
    pub fn complete_all(&mut self, game: &GameData) {
        let hero = self.data.hero_id;
        let d = &mut self.data;
        for v in d
            .stage_normal
            .iter_mut()
            .chain(d.stage_extra.iter_mut())
            .chain(d.stage_trial.iter_mut())
        {
            *v = 1;
        }
        d.achiev = Some(vec![2; 10]);
        d.war = vec![1; crate::war::WAR_COUNT];
        d.total_kill = Some(d.total_kill.unwrap_or(0.0).max(5000.0));
        d.items = vec![11; 30];
        for row in &game.units {
            if row.id != hero && (row.id < 10 || (80..=87).contains(&row.id) || (63..=67).contains(&row.id)) {
                continue;
            }
            let abilities: Vec<i64> = (0..9)
                .map(|k| {
                    row.abilities
                        .get(k)
                        .and_then(|n| game.abilities.iter().find(|a| &a.name_id == n))
                        .map_or(0, |a| a.id)
                })
                .collect();
            let u = self.unit(row.id);
            if row.id != hero && u.stat == 0 {
                u.stat = 1;
            }
            u.abilities = abilities;
        }
        self.data.help_battle = 1;
    }

    pub fn unit(&mut self, id: i64) -> &mut UnitSave {
        self.data.units.entry(id).or_default()
    }

    pub fn unit_ref(&self, id: i64) -> UnitSave {
        self.data.units.get(&id).cloned().unwrap_or_default()
    }

    pub fn unit_name(game: &GameData, id: i64) -> String {
        game.units
            .iter()
            .find(|u| u.id == id)
            .map(|u| u.name_id.clone())
            .unwrap_or_default()
    }

    pub fn unit_id(game: &GameData, name: &str) -> i64 {
        game.units.iter().find(|u| u.name_id == name).map_or(0, |u| u.id)
    }

    pub fn hero_name(&self, game: &GameData) -> String {
        Self::unit_name(game, self.data.hero_id)
    }

    /// Les 9 compétences apprises (identifiants) et l'objet porté : stats en bataille.
    pub fn bonus(&self, game: &GameData, name: &str) -> PlayerBonus {
        let u = self.unit_ref(Self::unit_id(game, name));
        PlayerBonus {
            abilities: u.abilities,
            item: u.item,
        }
    }

    /// Unités équipées (formation), dans l'ordre des emplacements.
    pub fn formation(&self, game: &GameData) -> Vec<String> {
        self.data
            .equip
            .iter()
            .filter(|&&id| id > 0)
            .map(|&id| Self::unit_name(game, id))
            .collect()
    }

    /// Sorts et constructions débloqués d'une unité (compétences s_* / b_* acquises).
    pub fn spells_of(&self, game: &GameData, name: &str) -> Vec<String> {
        let Some(row) = game.units.iter().find(|u| u.name_id == name) else {
            return Vec::new();
        };
        let save = self.unit_ref(row.id);
        row.abilities
            .iter()
            .enumerate()
            .filter(|(k, ab)| save.abilities.get(*k).is_some_and(|&v| v > 0) && (ab.starts_with("s_") || ab.starts_with("b_")))
            .map(|(_, ab)| ab.clone())
            .collect()
    }

    // --- Options et succès ------------------------------------------------------------------

    pub fn show_blood(&self) -> bool {
        self.data.show_blood.unwrap_or(1) > 0
    }
    pub fn set_show_blood(&mut self, v: bool) {
        self.data.show_blood = Some(i64::from(v));
    }
    pub fn show_health_bar(&self) -> bool {
        self.data.show_health_bar.unwrap_or(1) > 0
    }
    /// Vitesse des batailles (× 1 à × 3), la même pour toutes.
    pub fn game_speed(&self) -> u8 {
        self.data.game_speed.unwrap_or(1).clamp(1, 3) as u8
    }
    pub fn set_game_speed(&mut self, v: u8) {
        self.data.game_speed = Some(i64::from(v.clamp(1, 3)));
    }
    pub fn set_show_health_bar(&mut self, v: bool) {
        self.data.show_health_bar = Some(i64::from(v));
    }
    pub fn total_kill(&self) -> f64 {
        self.data.total_kill.unwrap_or(0.0)
    }

    /// achievGetValue(n), n = 1..10
    pub fn achievement(&self, n: usize) -> i64 {
        self.data.achiev.as_ref().and_then(|a| a.get(n - 1).copied()).unwrap_or(0)
    }

    /// getTotalUnitUnlock : unités débloquées hors héros (30 au total).
    pub fn units_unlocked(&self, game: &GameData) -> usize {
        game.units
            .iter()
            .filter(|u| (10..=60).contains(&u.id) && self.unit_ref(u.id).stat > 0)
            .count()
    }

    /// DataManager.achievementUpdate : débloque au plus UN succès par appel (le premier rempli
    /// dans l'ordre), avec sa récompense. Renvoie son numéro, ou 0.
    pub fn achievement_update(&mut self, game: &GameData) -> usize {
        let unlock = |s: &mut Self, id: i64| {
            if s.unit(id).stat <= 0 {
                s.unit(id).stat = 1;
            }
        };
        // unités ajoutées par la version HD (hors succès) : le Devil Goblin après le niveau 7,
        // les Power Goblins après l'Extra 6, le Dark Angel après l'Extra 7, l'Undying Primal après
        // l'Épreuve 4 ; venus d'Epic War 4 : le Phantom après le niveau 10, le Yeti après l'Extra 4
        if self.stage_value(7) > 0 {
            unlock(self, 61);
        }
        if self.stage_value(54) > 0 {
            unlock(self, 68);
        }
        if self.stage_value(36) > 0 {
            unlock(self, 69);
        }
        if self.stage_value(37) > 0 {
            unlock(self, 62);
        }
        if self.stage_value(10) > 0 {
            unlock(self, 71);
        }
        if self.stage_value(34) > 0 {
            unlock(self, 70);
        }
        if self.stage_value(2) > 0 {
            unlock(self, 72);
        }
        if self.stage_value(8) > 0 {
            unlock(self, 73);
        }
        if self.stage_value(9) > 0 {
            unlock(self, 74);
        }
        if self.stage_value(3) > 0 {
            unlock(self, 75);
        }
        if self.stage_value(4) > 0 {
            unlock(self, 76);
        }
        if self.stage_value(11) > 0 {
            unlock(self, 77);
        }
        if self.stage_value(5) > 0 {
            unlock(self, 78);
        }
        if self.stage_value(1) > 0 {
            unlock(self, 79);
        }
        if self.stage_value(12) > 0 {
            unlock(self, 88);
        }
        if self.stage_value(11) > 0 {
            unlock(self, 89);
        }
        if self.stage_value(6) > 0 {
            unlock(self, 90);
        }
        if self.stage_value(35) > 0 {
            unlock(self, 91);
        }
        let all = |v: &[i64]| v.iter().all(|&x| x > 0);
        let hero = self.unit_ref(self.data.hero_id).abilities;
        let unlocked = self.units_unlocked(game);
        let conds = [
            self.stage_value(6) > 0,
            self.stage_value(12) > 0,
            all(&self.data.stage_extra),
            all(&self.data.stage_trial),
            self.total_kill() >= 5000.0,
            hero.len() >= 9 && all(&hero[..9]),
            self.stage_value(53) > 0,
            self.stage_value(55) > 0,
            unlocked >= 20,
            unlocked >= 30,
        ];
        let a = self.data.achiev.get_or_insert_with(|| vec![0; 10]);
        let Some(k) = (0..10).find(|&k| conds[k] && a[k] <= 0) else {
            return 0;
        };
        a[k] = 2;
        match k {
            0 => self.data.items[28] = 2,
            1 => self.data.items[25] = 2,
            2 => unlock(self, 58),
            3 => unlock(self, 60),
            4 => unlock(self, 53),
            5 => unlock(self, 51),
            6 => unlock(self, 56),
            7 => unlock(self, 59),
            8 => self.data.items[24] = 2,
            _ => self.data.items[29] = 2,
        }
        k + 1
    }

    // --- Niveaux ----------------------------------------------------------------------------

    /// stageGetValue : nombre de victoires (ids : 1..12 normaux, 31..38 extra, 51..55 épreuves).
    pub fn stage_value(&self, id: i64) -> i64 {
        let d = &self.data;
        let at = |v: &Vec<i64>, i: i64| usize::try_from(i).ok().and_then(|i| v.get(i).copied()).unwrap_or(0);
        if id >= 101 {
            at(&d.war, id - 101)
        } else if id >= 51 {
            at(&d.stage_trial, id - 51)
        } else if id >= 31 {
            at(&d.stage_extra, id - 31)
        } else {
            at(&d.stage_normal, id - 1)
        }
    }

    pub fn clear_stage(&mut self, id: i64) {
        let d = &mut self.data;
        let bump = |v: &mut Vec<i64>, i: i64| {
            if let Some(x) = usize::try_from(i).ok().and_then(|i| v.get_mut(i)) {
                *x += 1;
            }
        };
        if id >= 101 {
            bump(&mut d.war, id - 101);
        } else if id >= 51 {
            bump(&mut d.stage_trial, id - 51);
        } else if id >= 31 {
            bump(&mut d.stage_extra, id - 31);
        } else if id >= 1 {
            bump(&mut d.stage_normal, id - 1);
        }
    }

    pub fn normal_clear(&self) -> usize {
        self.data.stage_normal.iter().filter(|&&v| v > 0).count()
    }
    pub fn extra_clear(&self) -> usize {
        self.data.stage_extra.iter().filter(|&&v| v > 0).count()
    }

    /// Évalue une condition de déblocage de la carte, telle qu'extraite du code d'origine :
    /// `stageGetValue("normal",1) >= 1` · `getStageNormalClear() >= 12` · `getStageExtraClear() >= 8`,
    /// reliées par `&&`. Une partie non reconnue compte comme remplie.
    pub fn unlocked(&self, cond: Option<&str>) -> bool {
        let Some(cond) = cond else { return true };
        cond.split("&&").all(|part| {
            let part = part.trim();
            let Some((lhs, op, n)) = ["==", ">=", ">"]
                .iter()
                .find_map(|op| part.split_once(op).map(|(l, r)| (l.trim(), *op, r.trim())))
            else {
                return true;
            };
            let Ok(n) = n.parse::<i64>() else { return true };
            let v = if let Some(args) = lhs.strip_prefix("stageGetValue(").and_then(|a| a.strip_suffix(')')) {
                let Some((kind, num)) = args.split_once(',') else { return true };
                let Ok(num) = num.trim().parse::<i64>() else { return true };
                let base = match kind.trim().trim_matches('"') {
                    "normal" => 0,
                    "extra" => 30,
                    "war" => 100,
                    _ => 50,
                };
                self.stage_value(base + num)
            } else if lhs.starts_with("getStageNormalClear") {
                self.normal_clear() as i64
            } else if lhs.starts_with("getStageExtraClear") {
                self.extra_clear() as i64
            } else {
                return true;
            };
            match op {
                ">=" => v >= n,
                ">" => v > n,
                _ => v == n,
            }
        })
    }

    /// BattleResult : expérience au héros et aux unités équipées, unité / objet débloqués,
    /// victoire comptée. Renvoie ce que l'écran des résultats affiche.
    pub fn apply_result(&mut self, game: &GameData, stage: &StageData, win: bool, kills: f64) -> Rewards {
        if crate::war::is_war(stage.id) {
            return self.war_result(stage, win, kills);
        }
        let mut exp = if win { stage.exp_reward.unwrap_or(0.0) } else { 0.0 };
        let mut bonus = (kills * 0.3).floor();
        if !win {
            bonus = (bonus * 0.5).floor();
        }
        let mut r = Rewards::default();
        let ids: Vec<i64> = std::iter::once(self.data.hero_id)
            .chain(self.data.equip.iter().copied())
            .filter(|&id| id > 0)
            .collect();
        for id in ids {
            self.unit(id).exp += exp + bonus;
        }
        self.data.total_kill = Some((self.total_kill() + kills).min(9_999_999.0));
        if win {
            let reward = stage.unit_reward.as_deref().map_or(0, |n| Self::unit_id(game, n));
            if reward > 0 && self.unit(reward).stat == 0 {
                self.unit(reward).stat = 1;
                r.unit_id = reward;
                r.unit_name = game
                    .units
                    .iter()
                    .find(|u| u.id == reward)
                    .map(|u| u.name_str.clone())
                    .unwrap_or_default();
            }
            if let Some(item) = stage
                .item_reward
                .as_deref()
                .and_then(|n| game.items.iter().find(|i| i.name_id == n))
            {
                // itemGetValue : 0 jamais trouvé, sinon nombre en réserve + 1
                let k = (item.id - 1) as usize;
                if let Some(v) = self.data.items.get_mut(k) {
                    *v = (*v).max(1) + 1;
                }
                r.item_id = item.id;
                r.item_name = item.name_str.clone();
            }
            self.clear_stage(stage.id);
        } else {
            exp = 0.0;
        }
        self.write();
        r.exp = exp;
        r.bonus = bonus;
        r
    }
}
