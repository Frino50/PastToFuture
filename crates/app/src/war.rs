//! La campagne façon Epic War 4 : or, arbre de déblocage, 3 héros, 6 unités et 3 sorts équipés.
//!
//! - L'or vient de la destruction de la base ennemie (et des ennemis tués) et paie les nœuds de
//!   l'arbre ; un nœud a un coût par niveau, `start` le met au niveau 1 dès le début, `req` donne
//!   les nœuds à avoir avant de l'acheter (`id` : niveau 1, `id:3` : niveau 3).
//! - Héros et unités montent jusqu'à 4 niveaux : le niveau 1 débloque, les suivants apprennent
//!   un tiers de leurs compétences passives (`p_*`).
//! - Les sorts ne sont plus rattachés aux unités : on équipe 3 sorts parmi ceux de l'arbre.
//! - Un objet (accessoire) porté par héros, parmi ceux de l'arbre.

use ew5_sim::data::{GameData, PlayerBonus, StageData, TreeNode};

use crate::save::{Rewards, Save};
use crate::scene::GameSetup;

/// Premier niveau de la campagne et nombre de niveaux.
pub const WAR_FIRST: i64 = 101;
pub const WAR_COUNT: usize = 25;
/// Héros, unités et sorts équipés.
pub const HEROES: usize = 3;
pub const SQUAD: usize = 6;
pub const SPELLS: usize = 3;
/// Or de départ.
pub const START_GOLD: i64 = 200;

pub fn is_war(stage: i64) -> bool {
    (WAR_FIRST..WAR_FIRST + WAR_COUNT as i64).contains(&stage)
}

impl Save {
    /// Prépare la campagne d'une partie neuve (ou d'une ancienne sauvegarde sans campagne) :
    /// nœuds de départ, héros, unités et sorts équipés.
    pub fn ensure_war(&mut self, game: &GameData) {
        let d = &mut self.data;
        if d.war.len() < WAR_COUNT {
            d.war.resize(WAR_COUNT, 0);
        }
        if d.war_init {
            return;
        }
        d.war_init = true;
        d.gold = START_GOLD;
        for n in game.tree.iter().filter(|n| n.start) {
            d.tree.insert(n.id.clone(), 1);
        }
        let name_of = |id: i64| game.units.iter().find(|u| u.id == id).map(|u| u.name_id.clone());
        let chosen = name_of(d.hero_id);
        let mut heroes: Vec<String> = chosen.into_iter().collect();
        for n in game.tree.iter().filter(|n| n.kind == "hero" && n.start) {
            if heroes.len() < HEROES && !heroes.contains(&n.name) {
                heroes.push(n.name.clone());
            }
        }
        d.squad_heroes = heroes;
        let mut units: Vec<String> = game.tree.iter().filter(|n| n.kind == "unit" && n.start).map(|n| n.name.clone()).collect();
        units.resize(SQUAD, String::new());
        d.squad_units = units;
        d.squad_spells = game
            .tree
            .iter()
            .filter(|n| n.kind == "spell" && n.start)
            .map(|n| n.name.clone())
            .take(SPELLS)
            .collect();
        d.hero_items = vec![0; HEROES];
    }

    pub fn node<'a>(game: &'a GameData, id: &str) -> Option<&'a TreeNode> {
        game.tree.iter().find(|n| n.id == id)
    }

    /// Niveau d'un nœud (0 : pas acquis).
    pub fn node_level(&self, id: &str) -> i64 {
        self.data.tree.get(id).copied().unwrap_or(0)
    }

    /// Niveau du nœud d'une sorte (héros, unité, sort ou objet) ; 0 s'il n'existe pas ou n'est pas acquis.
    pub fn level_of(&self, game: &GameData, kind: &str, name: &str) -> i64 {
        game.tree
            .iter()
            .find(|n| n.kind == kind && n.name == name)
            .map_or(0, |n| self.node_level(&n.id))
    }

    /// Les prérequis du nœud sont remplis.
    pub fn req_met(&self, node: &TreeNode) -> bool {
        node.req.iter().all(|r| {
            let (id, lvl) = r.split_once(':').map_or((r.as_str(), 1), |(i, l)| (i, l.parse().unwrap_or(1)));
            self.node_level(id) >= lvl
        })
    }

    /// Coût du niveau suivant ; None au niveau maximal.
    pub fn next_cost(&self, node: &TreeNode) -> Option<i64> {
        node.costs.get(self.node_level(&node.id) as usize).copied()
    }

    pub fn can_buy(&self, node: &TreeNode) -> bool {
        self.req_met(node) && self.next_cost(node).is_some_and(|c| self.data.gold >= c)
    }

    /// Achète le niveau suivant du nœud.
    pub fn buy(&mut self, game: &GameData, id: &str) -> bool {
        let Some(node) = Self::node(game, id) else { return false };
        if !self.can_buy(node) {
            return false;
        }
        let cost = self.next_cost(node).unwrap_or(0);
        self.data.gold -= cost;
        *self.data.tree.entry(id.to_string()).or_insert(0) += 1;
        self.write();
        true
    }

    /// Héros, unités ou sorts acquis d'une sorte, dans l'ordre de l'arbre.
    pub fn owned(&self, game: &GameData, kind: &str) -> Vec<String> {
        game.tree
            .iter()
            .filter(|n| n.kind == kind && self.node_level(&n.id) >= 1)
            .map(|n| n.name.clone())
            .collect()
    }

    /// Les trois héros de la bataille (acquis seulement, sans doublon).
    pub fn war_heroes(&self, game: &GameData) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for h in &self.data.squad_heroes {
            if self.level_of(game, "hero", h) >= 1 && !v.contains(h) {
                v.push(h.clone());
            }
        }
        if v.is_empty() {
            v.push(self.hero_name(game));
        }
        v
    }

    /// Les emplacements d'unités, 2 par héros ; vide (`""`) : rien ne sort. Une unité ne va que
    /// sur un seul emplacement : ses doublons sont vidés.
    pub fn war_units(&self, game: &GameData) -> Vec<String> {
        let heroes = self.war_heroes(game).len();
        let mut v: Vec<String> = Vec::new();
        for k in 0..heroes * 2 {
            let u = match self.data.squad_units.get(k) {
                Some(u) if self.level_of(game, "unit", u) >= 1 && !v.contains(u) => u.clone(),
                _ => String::new(),
            };
            v.push(u);
        }
        v
    }

    /// Met `name` sur l'emplacement `k` (vide : le vide) ; s'il était déjà sur un autre
    /// emplacement, ils échangent : une unité ne sert qu'un seul héros.
    pub fn set_unit(&mut self, k: usize, name: &str) {
        let units = &mut self.data.squad_units;
        if units.len() < SQUAD {
            units.resize(SQUAD, String::new());
        }
        if k >= units.len() {
            return;
        }
        if !name.is_empty() {
            if let Some(o) = units.iter().position(|x| x == name) {
                units[o] = units[k].clone();
            }
        }
        units[k] = name.to_string();
        self.write();
    }

    /// Statistiques d'un héros ou d'une unité à son niveau : compétences passives apprises, et
    /// l'objet porté (héros seulement).
    pub fn war_bonus(&self, game: &GameData, kind: &str, name: &str, item: i64) -> PlayerBonus {
        let level = self.level_of(game, kind, name);
        let Some(row) = game.units.iter().find(|u| u.name_id == name) else {
            return PlayerBonus::default();
        };
        let passives: Vec<i64> = row
            .abilities
            .iter()
            .filter(|a| a.starts_with("p_"))
            .filter_map(|a| game.abilities.iter().find(|x| &x.name_id == a))
            .map(|a| a.id)
            .collect();
        let learned = if level <= 1 { 0 } else { (passives.len() as i64 * (level - 1) + 2) / 3 };
        PlayerBonus {
            abilities: passives.into_iter().take(learned as usize).collect(),
            item,
        }
    }

    /// Les objets de l'arbre acquis (identifiants).
    pub fn owned_items(&self, game: &GameData) -> Vec<i64> {
        self.owned(game, "item")
            .iter()
            .filter_map(|n| game.items.iter().find(|i| &i.name_id == n))
            .map(|i| i.id)
            .collect()
    }

    /// Équipe ou retire un sort (3 au plus, parmi ceux de l'arbre).
    pub fn toggle_spell(&mut self, game: &GameData, name: &str) {
        let owned = self.level_of(game, "spell", name) >= 1;
        let s = &mut self.data.squad_spells;
        if let Some(p) = s.iter().position(|x| x == name) {
            s.remove(p);
        } else if s.len() < SPELLS && owned {
            s.push(name.to_string());
        }
        self.write();
    }

    /// Les sorts équipés, acquis seulement.
    pub fn war_spells(&self, game: &GameData) -> Vec<String> {
        self.data
            .squad_spells
            .iter()
            .filter(|s| self.level_of(game, "spell", s) >= 1)
            .cloned()
            .collect()
    }

    /// La bataille d'un niveau de la campagne : 3 héros, 6 unités, 3 sorts.
    pub fn war_setup(&self, game: &GameData, stage: i64) -> GameSetup {
        let heroes = self.war_heroes(game);
        let formation = self.war_units(game);
        let first = heroes[0].clone();
        let mut bonus = Vec::new();
        for (k, h) in heroes.iter().enumerate() {
            bonus.push((h.clone(), self.war_bonus(game, "hero", h, self.data.hero_items.get(k).copied().unwrap_or(0))));
        }
        for u in formation.iter().filter(|u| !u.is_empty()) {
            if !bonus.iter().any(|(n, _)| n == u) {
                bonus.push((u.clone(), self.war_bonus(game, "unit", u, 0)));
            }
        }
        // les sorts sont globaux : rattachés au premier héros, qui les montre toujours
        let mut spells: Vec<(String, Vec<String>)> = heroes.iter().map(|h| (h.clone(), Vec::new())).collect();
        spells[0].1 = self.war_spells(game);
        GameSetup {
            stage,
            hero: first,
            heroes,
            formation,
            spells,
            bonus,
        }
    }

    /// Fin d'une bataille de la campagne : or (et victoire comptée).
    pub fn war_result(&mut self, stage: &StageData, win: bool, kills: f64) -> Rewards {
        let bounty = (kills * 0.5).floor();
        let gold = if win { stage.gold_reward + bounty } else { (bounty * 0.5).floor() };
        self.data.gold += gold as i64;
        self.data.total_kill = Some((self.total_kill() + kills).min(9_999_999.0));
        if win {
            let i = (stage.id - WAR_FIRST) as usize;
            if let Some(v) = self.data.war.get_mut(i) {
                *v += 1;
            }
        }
        self.write();
        Rewards {
            exp: if win { stage.gold_reward } else { 0.0 },
            bonus: bounty,
            ..Rewards::default()
        }
    }
}
