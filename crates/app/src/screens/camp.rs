//! Le camp (campagne façon Epic War 4) : l'or, l'arbre de déblocage et l'équipe.
//!
//! - **Équipe** : 3 héros, 2 unités par héros, un objet par héros et 3 sorts globaux, en
//!   médaillons. On choisit un emplacement, puis ce qu'on y met parmi ce que l'arbre a débloqué ;
//!   une unité ne sert qu'un seul héros (la choisir ailleurs l'échange).
//! - **Arbre** : en étoile, comme Path of Exile : héros, unités, sorts et objets partent du
//!   centre, chaque nœud relié à celui qu'il demande. On le fait glisser à la souris, on zoome,
//!   un clic achète le niveau suivant (or), le survol montre la fiche du nœud.

use ew5_sim::data::{GameData, TreeNode};

use super::{GameCtx, Nav, Screen};
use crate::bricks::{ink, Layers, Ring, Ui};
use crate::fonts::{rgb, Face, TextStyle};
use crate::menu_data::{item_image, portrait_of, request, skill_image, ITEM_BG};
use crate::paint::{disc, line, Color, Rect};
use crate::ui::UiRequest;
use crate::war::{HEROES, SPELLS};

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Squad,
    Tree,
}

/// L'emplacement de l'équipe en cours de choix.
#[derive(Clone, Copy, PartialEq)]
enum Pick {
    Hero(usize),
    Unit(usize),
}

const GOLD: u32 = 0xffd23f;
const STEEL: u32 = 0x8f959a;
/// Choix d'unités : par page.
const PICK_COLS: usize = 12;
const PICK_ROWS: usize = 2;

pub struct CampScreen {
    back: u8,
    tab: Tab,
    pick: Option<Pick>,
    pick_page: usize,
    /// arbre : décalage (px) et zoom
    pan: (f64, f64),
    zoom: f64,
    /// arbre : dernière place du pointeur pendant un glissé, et chemin parcouru
    drag: Option<(f64, f64)>,
    moved: f64,
}

impl CampScreen {
    pub fn new(back: u8) -> Self {
        Self {
            back,
            tab: Tab::Squad,
            pick: None,
            pick_page: 0,
            pan: (0.0, 0.0),
            zoom: 0.7,
            drag: None,
            moved: 0.0,
        }
    }
}

fn unit_id(data: &GameData, name: &str) -> i64 {
    data.units.iter().find(|u| u.name_id == name).map_or(0, |u| u.id)
}

/// Images d'un médaillon : portrait (héros, unité), icône de compétence (sort) ou objet.
fn layers_of(data: &GameData, kind: &str, name: &str) -> Vec<String> {
    match kind {
        "hero" | "unit" => portrait_of(unit_id(data, name)).map(|p| p.to_vec()).unwrap_or_default(),
        "item" => {
            let id = data.items.iter().find(|i| i.name_id == name).map_or(0, |i| i.id);
            std::iter::once(ITEM_BG.to_string()).chain(item_image(id)).collect()
        }
        _ => {
            let id = data.abilities.iter().find(|a| a.name_id == name).map_or(0, |a| a.id);
            skill_image(id).map(|p| p.to_vec()).unwrap_or_default()
        }
    }
}

fn item_layers(data: &GameData, id: i64) -> Vec<String> {
    match data.items.iter().find(|i| i.id == id) {
        Some(it) => layers_of(data, "item", &it.name_id),
        None => Vec::new(),
    }
}

fn medallion(ui: &mut Ui, r: Rect, paths: &[String], ring: Option<Ring>) {
    let layers = Layers {
        images: paths.iter().map(String::as_str).collect(),
        cover: false,
    };
    ui.medallion(r, &layers, true, ring);
}

/// Voile sombre sur un médaillon (verrouillé, vide).
fn shade(ui: &mut Ui, r: Rect, a: f64) {
    disc(&mut ui.out, r[0] + r[2] / 2.0, r[1] + r[3] / 2.0, r[2] / 2.0, [0.0, 0.0, 0.0, a]);
}

fn name_of(data: &GameData, kind: &str, name: &str) -> String {
    match kind {
        "hero" | "unit" => data.units.iter().find(|u| u.name_id == name).map(|u| u.name_str.clone()),
        "item" => data.items.iter().find(|i| i.name_id == name).map(|i| i.name_str.clone()),
        _ => data.abilities.iter().find(|a| a.name_id == name).map(|a| a.name_str.clone()),
    }
    .unwrap_or_else(|| name.to_string())
}

/// Nom affiché d'un nœud (nom du jeu d'origine).
fn title(data: &GameData, n: &TreeNode) -> String {
    name_of(data, &n.kind, &n.name)
}

/// Fiche d'un nœud : lignes de texte (la première est le titre).
fn node_sheet(ctx: &GameCtx, n: &TreeNode) -> Vec<String> {
    let data = &ctx.data;
    let save = &ctx.save;
    let lvl = save.node_level(&n.id);
    let mut v = vec![title(data, n)];
    let kind = match n.kind.as_str() {
        "hero" => "Hero",
        "unit" => "Unit",
        "spell" => "Spell",
        _ => "Item",
    };
    v.push(format!("{kind} - level {lvl}/{}", n.costs.len()));
    match n.kind.as_str() {
        "hero" | "unit" => {
            if let Some(u) = data.units.iter().find(|u| u.name_id == n.name) {
                v.push(format!("Health {}  -  Power {}", u.health, u.attack));
            }
            if n.costs.len() > 1 {
                v.push("Levels 2 to 4 learn its passive skills".to_string());
            }
        }
        "spell" => {
            if let Some(a) = data.abilities.iter().find(|a| a.name_id == n.name) {
                if !a.desc.is_empty() {
                    v.push(a.desc.clone());
                }
                if let Some(c) = a.spell_manacost {
                    v.push(format!("Mana {c}"));
                }
            }
        }
        _ => {
            if let Some(it) = data.items.iter().find(|i| i.name_id == n.name) {
                v.push(it.desc.clone());
            }
        }
    }
    for r in &n.req {
        let (id, need) = r.split_once(':').map_or((r.as_str(), 1), |(i, l)| (i, l.parse().unwrap_or(1)));
        if save.node_level(id) < need {
            let other = data.tree.iter().find(|x| x.id == id).map_or(id.to_string(), |x| title(data, x));
            v.push(format!("Requires {other} level {need}"));
        }
    }
    v.push(match save.next_cost(n) {
        None => "Maximum level".to_string(),
        Some(c) if save.data.gold < c => format!("Next level: {c} gold (not enough)"),
        Some(c) => format!("Click: next level for {c} gold"),
    });
    v
}

/// Coupe le segment au rectangle (Liang-Barsky) ; None s'il en sort.
fn clip_line(a: (f64, f64), b: (f64, f64), r: Rect) -> Option<((f64, f64), (f64, f64))> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, a.0 - r[0]), (dx, r[0] + r[2] - a.0), (-dy, a.1 - r[1]), (dy, r[1] + r[3] - a.1)] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let t = q / p;
        if p < 0.0 {
            t0 = t0.max(t);
        } else {
            t1 = t1.min(t);
        }
    }
    (t0 <= t1).then(|| ((a.0 + t0 * dx, a.1 + t0 * dy), (a.0 + t1 * dx, a.1 + t1 * dy)))
}

/// Le disque tient entier dans le rectangle (les disques ne se coupent pas).
fn inside(c: (f64, f64), rad: f64, r: Rect) -> bool {
    c.0 - rad >= r[0] && c.0 + rad <= r[0] + r[2] && c.1 - rad >= r[1] && c.1 + rad <= r[1] + r[3]
}

/// Nom raccourci pour tenir sous un médaillon.
fn short(s: &str) -> String {
    if s.chars().count() <= 14 {
        s.to_string()
    } else {
        s.chars().take(13).collect::<String>() + "."
    }
}

impl CampScreen {
    // --- Équipe -------------------------------------------------------------------------

    fn squad(&mut self, ui: &mut Ui, ctx: &mut GameCtx, p: Rect) {
        let data = &ctx.data;
        let head = ink(TextStyle::new(Face::TextBold, 19.0, rgb(0xe6dcc4)));
        let small = ink(TextStyle::new(Face::TextBold, 15.0, rgb(0xffffff)));
        let heroes = ctx.save.data.squad_heroes.clone();
        let units = ctx.save.war_units(data);
        let (x0, y0) = (p[0] + 40.0, p[1] + 110.0);
        let col_w = (p[2] - 80.0) / HEROES as f64;
        // les trois groupes : héros (grand) et son objet, ses deux unités
        for h in 0..HEROES {
            let cx = x0 + col_w * h as f64 + col_w / 2.0;
            let hero = heroes.get(h).cloned().unwrap_or_default();
            let hr = [cx - 170.0, y0, 110.0, 110.0];
            let sel = self.pick == Some(Pick::Hero(h));
            medallion(ui, hr, &layers_of(data, "hero", &hero), Some(if sel { Ring::Gold } else { Ring::Steel }));
            if ui.hovered(hr) {
                ui.lighten_disc(hr[0] + 55.0, hr[1] + 55.0, 55.0);
            }
            if ui.clicked(hr) {
                self.pick = Some(Pick::Hero(h));
                self.pick_page = 0;
            }
            ui.tag(hr[0] + 55.0, hr[1] + 120.0, 180.0, &name_of(data, "hero", &hero), 14.0);
            // objet : un clic passe au suivant de ceux de l'arbre (puis aucun)
            let item = ctx.save.data.hero_items.get(h).copied().unwrap_or(0);
            let ir = [hr[0] + 84.0, hr[1] - 6.0, 42.0, 42.0];
            medallion(ui, ir, &item_layers(data, item), Some(Ring::Steel));
            if item == 0 {
                ui.label_centered(&ink(TextStyle::new(Face::TextBold, 11.0, rgb(0xb9a98a))), "Item", ir);
            }
            if ui.hovered(ir) {
                ui.lighten_disc(ir[0] + 21.0, ir[1] + 21.0, 21.0);
            }
            if ui.clicked(ir) {
                let owned = ctx.save.owned_items(data);
                let next = if item == 0 {
                    owned.first().copied().unwrap_or(0)
                } else {
                    owned.iter().position(|&i| i == item).and_then(|k| owned.get(k + 1).copied()).unwrap_or(0)
                };
                let items = &mut ctx.save.data.hero_items;
                items.resize(HEROES, 0);
                items[h] = next;
                ctx.save.write();
            }
            for s in 0..2 {
                let k = h * 2 + s;
                let u = units.get(k).cloned().unwrap_or_default();
                let ur = [cx - 6.0 + s as f64 * 120.0, y0 + 14.0, 84.0, 84.0];
                let sel = self.pick == Some(Pick::Unit(k));
                medallion(ui, ur, &layers_of(data, "unit", &u), Some(if sel { Ring::Gold } else { Ring::Steel }));
                if u.is_empty() {
                    ui.label_centered(&small, "Empty", ur);
                }
                if ui.hovered(ur) {
                    ui.lighten_disc(ur[0] + 42.0, ur[1] + 42.0, 42.0);
                }
                if ui.clicked(ur) {
                    self.pick = Some(Pick::Unit(k));
                    self.pick_page = 0;
                }
                if !u.is_empty() {
                    ui.tag(ur[0] + 42.0, ur[1] + 106.0, 112.0, &short(&name_of(data, "unit", &u)), 12.0);
                }
            }
        }

        // choix possibles pour l'emplacement : médaillons avec leur nom
        let y = y0 + 190.0;
        let (kind, title_s) = match self.pick {
            Some(Pick::Hero(_)) => ("hero", "Choose a hero"),
            Some(Pick::Unit(_)) => ("unit", "Choose a unit (one hero each: taking it from another hero swaps them)"),
            None => ("", "Click a hero or a unit slot above"),
        };
        ui.label(&head, title_s, x0, y);
        let mut owned = ctx.save.owned(data, kind);
        if kind == "unit" {
            owned.insert(0, String::new());
        }
        let per = PICK_COLS * PICK_ROWS;
        let pages = owned.len().div_ceil(per).max(1);
        self.pick_page = self.pick_page.min(pages - 1);
        if pages > 1 {
            let bx = p[0] + p[2] - 40.0 - 200.0;
            if ui.button([bx, y - 28.0, 90.0, 40.0], 4, "<", 18.0, self.pick_page > 0) {
                self.pick_page -= 1;
            }
            if ui.button([bx + 110.0, y - 28.0, 90.0, 40.0], 4, ">", 18.0, self.pick_page + 1 < pages) {
                self.pick_page += 1;
            }
        }
        let cell = (p[2] - 80.0) / PICK_COLS as f64;
        let mut chosen = None;
        for (k, name) in owned.iter().enumerate().skip(self.pick_page * per).take(per) {
            let k = k - self.pick_page * per;
            let (c, r) = (k % PICK_COLS, k / PICK_COLS);
            let cx = x0 + cell * c as f64 + cell / 2.0;
            let mr = [cx - 36.0, y + 26.0 + r as f64 * 118.0, 72.0, 72.0];
            // déjà sur un emplacement : le numéro de son héros
            let used = match kind {
                "unit" if !name.is_empty() => units.iter().position(|u| u == name).map(|o| o / 2),
                "hero" => heroes.iter().position(|u| u == name),
                _ => None,
            };
            medallion(ui, mr, &layers_of(data, kind, name), Some(if used.is_some() { Ring::Gold } else { Ring::Steel }));
            if name.is_empty() {
                ui.label_centered(&small, "Empty", mr);
            }
            if let Some(o) = used {
                ui.tag(mr[0] + 64.0, mr[1] - 6.0, 36.0, &format!("H{}", o + 1), 12.0);
            }
            if ui.hovered(mr) {
                ui.lighten_disc(mr[0] + 36.0, mr[1] + 36.0, 36.0);
            }
            if !name.is_empty() {
                ui.label_centered(&small, &short(&name_of(data, kind, name)), [cx - cell / 2.0, mr[1] + 78.0, cell, 22.0]);
            }
            if ui.clicked(mr) {
                chosen = Some(name.clone());
            }
        }
        if let Some(name) = chosen {
            match self.pick {
                Some(Pick::Hero(h)) => {
                    let d = &mut ctx.save.data;
                    d.squad_heroes.resize(HEROES, String::new());
                    // le héros déjà ailleurs prend la place de l'ancien
                    if let Some(o) = d.squad_heroes.iter().position(|x| *x == name) {
                        d.squad_heroes[o] = d.squad_heroes[h].clone();
                    }
                    d.squad_heroes[h] = name;
                    ctx.save.write();
                }
                Some(Pick::Unit(k)) => ctx.save.set_unit(k, &name),
                None => {}
            }
        }

        // sorts équipés
        let sy = y + 26.0 + PICK_ROWS as f64 * 118.0 + 30.0;
        let equipped = ctx.save.data.squad_spells.clone();
        ui.label(&head, &format!("Spells {}/{SPELLS} (mana is only for spells)", equipped.len()), x0, sy);
        let owned = ctx.save.owned(&ctx.data, "spell");
        let step = ((p[2] - 80.0) / 12.0).min(130.0);
        let tiny = ink(TextStyle::new(Face::TextBold, 13.0, rgb(0xffffff)));
        let mut toggled = None;
        for (k, name) in owned.iter().enumerate().take(12 * 2) {
            let (k, row) = (k % 12, k / 12);
            let cx = x0 + step * k as f64 + step / 2.0;
            let mr = [cx - 30.0, sy + 20.0 + row as f64 * 100.0, 60.0, 60.0];
            let on = equipped.contains(name);
            medallion(ui, mr, &layers_of(&ctx.data, "spell", name), Some(if on { Ring::Gold } else { Ring::Steel }));
            if !on {
                shade(ui, mr, 0.35);
            }
            if ui.hovered(mr) {
                ui.lighten_disc(mr[0] + 30.0, mr[1] + 30.0, 30.0);
            }
            ui.label_centered(&tiny, &short(&name_of(&ctx.data, "spell", name)), [cx - step / 2.0, mr[1] + 66.0, step, 20.0]);
            if ui.clicked(mr) {
                toggled = Some(name.clone());
            }
        }
        if let Some(n) = toggled {
            ctx.save.toggle_spell(&ctx.data, &n);
        }
    }

    // --- Arbre --------------------------------------------------------------------------

    fn tree(&mut self, ui: &mut Ui, ctx: &mut GameCtx, p: Rect) {
        let v = [p[0] + 30.0, p[1] + 100.0, p[2] - 60.0, p[3] - 130.0];
        ui.board(v);
        // glisser pour déplacer
        let mouse = ui.input.mouse;
        let over = mouse.is_some_and(|(x, y)| x >= v[0] && x < v[0] + v[2] && y >= v[1] && y < v[1] + v[3]);
        if ui.input.pressed && over {
            self.drag = mouse;
            self.moved = 0.0;
        }
        if ui.input.down {
            if let (Some((lx, ly)), Some((x, y))) = (self.drag, mouse) {
                self.pan.0 += x - lx;
                self.pan.1 += y - ly;
                self.moved += (x - lx).abs() + (y - ly).abs();
                self.drag = mouse;
            }
        }
        let dragged = self.moved > 8.0;
        let z = self.zoom;
        let (cx, cy) = (v[0] + v[2] / 2.0 + self.pan.0, v[1] + v[3] / 2.0 + self.pan.1);
        let at = |n: &TreeNode| (cx + n.x * z, cy + n.y * z);
        let data = &ctx.data;
        let save = &ctx.save;
        let start = ui.out.len();

        // liens : doré entre deux nœuds acquis, acier vers un nœud qu'on peut prendre, sombre sinon
        let hub = (cx, cy);
        for n in &data.tree {
            let parents: Vec<&TreeNode> = n
                .req
                .iter()
                .filter_map(|r| data.tree.iter().find(|x| x.id == r.split(':').next().unwrap_or("")))
                .collect();
            let ends: Vec<((f64, f64), bool)> = if parents.is_empty() {
                vec![(hub, true)]
            } else {
                parents.iter().map(|q| (at(q), save.node_level(&q.id) >= 1)).collect()
            };
            let own = save.node_level(&n.id) >= 1;
            for (from, open) in ends {
                let color: Color = if own && open {
                    rgb(GOLD)
                } else if open {
                    rgb(STEEL)
                } else {
                    rgb(0x3a3f44)
                };
                let w = if own && open { 9.0 } else { 5.0 } * z;
                if let Some((a, b)) = clip_line(from, at(n), v) {
                    line(&mut ui.out, a, b, w + 4.0, rgb(0x07080a));
                    line(&mut ui.out, a, b, w, color);
                }
            }
        }
        // le centre
        let hr = 56.0 * z;
        if inside(hub, hr + 8.0, v) {
            disc(&mut ui.out, hub.0, hub.1, hr + 6.0, rgb(0x07080a));
            disc(&mut ui.out, hub.0, hub.1, hr + 3.0, rgb(GOLD));
            disc(&mut ui.out, hub.0, hub.1, hr, rgb(0x1c1f22));
            let st = ink(TextStyle::new(Face::Title, 15.0, rgb(0xffe08a)).upper());
            ui.label_centered(&st, "Camp", [hub.0 - hr, hub.1 - hr, 2.0 * hr, 2.0 * hr]);
        }

        // nœuds : doré acquis, acier achetable, rouge pas assez d'or, sombre verrouillé
        let mut hover = None;
        let mut buy = None;
        for n in &data.tree {
            let c = at(n);
            let rad = if n.kind == "hero" { 48.0 } else { 40.0 } * z;
            if !inside(c, rad + 12.0, v) {
                continue;
            }
            let r = [c.0 - rad, c.1 - rad, 2.0 * rad, 2.0 * rad];
            let lvl = save.node_level(&n.id);
            let open = save.req_met(n);
            let ring = if lvl >= 1 {
                Some(Ring::Gold)
            } else if save.can_buy(n) {
                Some(Ring::Steel)
            } else if open {
                Some(Ring::Red)
            } else {
                None
            };
            if ring.is_none() {
                disc(&mut ui.out, c.0, c.1, rad + 6.0, rgb(0x07080a));
                disc(&mut ui.out, c.0, c.1, rad + 3.0, rgb(0x3a3f44));
            }
            medallion(ui, r, &layers_of(data, &n.kind, &n.name), ring);
            if lvl == 0 {
                shade(ui, r, if open { 0.3 } else { 0.7 });
            }
            if n.costs.len() > 1 {
                ui.tag(c.0, c.1 + rad - 6.0, 34.0, &format!("{lvl}/{}", n.costs.len()), 10.0);
            }
            if ui.hovered(r) {
                ui.lighten_disc(c.0, c.1, rad);
                hover = Some(n.clone());
            }
            if ui.clicked(r) && !dragged {
                buy = Some(n.id.clone());
            }
        }
        ui.clip_since(start, v);

        // zoom et recentrage
        let zx = v[0] + v[2] - 16.0 - 3.0 * 58.0;
        if ui.button([zx, v[1] + 14.0, 50.0, 44.0], 4, "-", 22.0, self.zoom > 0.35) {
            self.zoom = (self.zoom - 0.1).max(0.3);
        }
        if ui.button([zx + 58.0, v[1] + 14.0, 50.0, 44.0], 4, "+", 22.0, self.zoom < 1.15) {
            self.zoom = (self.zoom + 0.1).min(1.2);
        }
        if ui.button([zx + 116.0, v[1] + 14.0, 50.0, 44.0], 4, "o", 20.0, true) {
            self.pan = (0.0, 0.0);
        }
        let hint = ink(TextStyle::new(Face::TextBold, 16.0, rgb(0xb9a98a)));
        ui.label(&hint, "Drag to move  -  click a node to unlock it or level it up", v[0] + 18.0, v[1] + v[3] - 16.0);

        // fiche du nœud survolé, par-dessus
        if let Some(n) = hover.filter(|_| self.drag.is_none() || !dragged) {
            let lines = node_sheet(ctx, &n);
            let t_st = ink(TextStyle::new(Face::TextBold, 21.0, rgb(0xffffff)));
            let l_st = ink(TextStyle::new(Face::TextBold, 16.0, rgb(0xe6dcc4)));
            let w = lines
                .iter()
                .enumerate()
                .map(|(k, s)| ui.measure(if k == 0 { &t_st } else { &l_st }, s))
                .fold(260.0, f64::max)
                + 36.0;
            let h = 26.0 + 30.0 + (lines.len() as f64 - 1.0) * 24.0;
            let (mx, my) = mouse.unwrap_or((v[0], v[1]));
            let x = (mx + 22.0).min(v[0] + v[2] - w - 8.0);
            let y = (my + 22.0).min(v[1] + v[3] - h - 8.0);
            ui.board([x, y, w, h]);
            let mut ly = y + 34.0;
            for (k, s) in lines.iter().enumerate() {
                ui.label(if k == 0 { &t_st } else { &l_st }, s, x + 18.0, ly);
                ly += if k == 0 { 30.0 } else { 24.0 };
            }
        }
        if let Some(id) = buy {
            ctx.save.buy(&ctx.data, &id);
        }
        if !ui.input.down {
            self.drag = None;
        }
    }
}

impl Screen for CampScreen {
    fn requests(&self, ctx: &GameCtx) -> Vec<UiRequest> {
        let data = &ctx.data;
        let mut v: Vec<UiRequest> = Vec::new();
        for n in &data.tree {
            for p in layers_of(data, &n.kind, &n.name) {
                if v.iter().all(|r| r.name != p) {
                    v.push(request(&p));
                }
            }
        }
        v
    }

    fn frame(&mut self, ui: &mut Ui, ctx: &mut GameCtx) -> Option<Nav> {
        ctx.save.ensure_war(&ctx.data);
        let (mid, bar) = ui.menu_screen("Camp", 520.0, 520.0);
        let w = mid[2].min(1700.0);
        let p = [mid[0] + (mid[2] - w) / 2.0, mid[1], w, mid[3]];
        ui.panel(p);
        for (k, (t, label)) in [(Tab::Squad, "Squad"), (Tab::Tree, "Unlock tree")].into_iter().enumerate() {
            if ui.choice_button([p[0] + 40.0 + k as f64 * 260.0, p[1] + 32.0, 240.0, 52.0], 1, label, 22.0, self.tab == t) {
                self.tab = t;
            }
        }
        let gold = ink(TextStyle::new(Face::TextBold, 26.0, rgb(0xffe08a)));
        let g = format!("Gold: {}", ctx.save.data.gold);
        ui.label(&gold, &g, p[0] + p[2] - 40.0 - ui.measure(&gold, &g), p[1] + 68.0);
        match self.tab {
            Tab::Squad => self.squad(ui, ctx, p),
            Tab::Tree => self.tree(ui, ctx, p),
        }
        let r = [bar[0] + (bar[2] - 280.0) / 2.0, bar[1] + (bar[3] - 54.0) / 2.0, 280.0, 54.0];
        if ui.button(r, 4, "Back", 22.0, true) {
            ctx.save.write();
            return Some(Nav::Map(self.back));
        }
        None
    }

    fn key(&mut self, code: &str, ctx: &mut GameCtx) -> Option<Nav> {
        if code == "Escape" {
            ctx.save.write();
            return Some(Nav::Map(self.back));
        }
        None
    }

    fn dev(&mut self, arg: &str, _ctx: &GameCtx) {
        match arg {
            "tree" => self.tab = Tab::Tree,
            "squad" => self.tab = Tab::Squad,
            "pick" => self.pick = Some(Pick::Unit(1)),
            _ => {}
        }
    }
}
