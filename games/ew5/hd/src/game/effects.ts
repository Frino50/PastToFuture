// Projectiles, magies, sorts et impacts — repris de Ammo/*.as, Spell/*.as, SpellMgr.as,
// CharacterBase.castArrow / castMagic et EffectManager.
//
// Tout est stocké en « structure de tableaux » comme les unités. Les valeurs d'origine
// sont exprimées par image Flash (22 i/s) : un pas de simulation avance de FF = 22 × DT images.
//
// Repère vertical : y = 0 est le sol (getFloorY = 320 dans le Flash), les unités sont
// entre -20 et 0, le haut de l'écran Flash est vers y = -320.
import type { AnimRange, Box, UnitAnimData, UnitAtlas } from 'flash-toolkit/runtime/unitData';
import { FLASH_FPS } from './gameData';
import { Random, random } from './random';
import { atan2, cos, DRAG_98, sin } from './simMath';
import type { World } from './world';

/** Images Flash par pas de simulation. */
export const FF = FLASH_FPS / 30;

/** Paramètres d'un coup (setHitTest / setDamageHit). */
export interface HitParams {
  maxTargets: number;
  mult: number;
  effect: 'stun' | 'fly' | string;
  /** chance d'étourdir / projeter (avant résistance) */
  impact: number;
  push: number;
  fatality: number;
}

const hp = (maxTargets: number, mult: number, effect: string, impact: number, push: number, fatality: number): HitParams =>
  ({ maxTargets, mult, effect, impact, push, fatality });

// --- Projectiles (Ammo/*.as) -------------------------------------------------------------
type Snd = [string, number][];
export interface AmmoDef { symbol: string; gravity: number; bomb: boolean; elemental: string; hit: HitParams; hitFrame?: number; sound?: Snd }
export const AMMO: Record<string, AmmoDef> = {
  ARROW: { symbol: 'arrow_mc', gravity: 0.3, bomb: false, elemental: '', hit: hp(1, 1, 'stun', 0.5, 2, 0), sound: [['hit_arrow2', 0.3]] },
  SPEAR: { symbol: 'spear_mc', gravity: 0.3, bomb: false, elemental: '', hit: hp(1, 1, 'stun', 0.5, 2, 0), sound: [['hit_stab2', 0.3]] },
  STONE: { symbol: 'stone_mc', gravity: 0.3, bomb: false, elemental: '', hit: hp(1, 0.4, 'stun', 0.5, 2, 0), sound: [['hit_stab2', 0.3], ['hit_strike4', 0.3]] },
  BOMB: { symbol: 'bomb_mc', gravity: 0.3, bomb: true, elemental: '', hit: hp(3, 1, 'fly', 0.7, 2, 1), hitFrame: 12, sound: [['hit_explode', 0.5], ['hit_strike', 0.5]] },
  BOMB_FIRE: { symbol: 'bomb_fire_mc', gravity: 2, bomb: true, elemental: 'fire', hit: hp(3, 1, 'fly', 0.7, 2, 1), hitFrame: 12, sound: [['hit_explode', 0.4], ['hit_strike', 0.6]] },
  BOMB_ICE: { symbol: 'bomb_ice_mc', gravity: 2, bomb: true, elemental: 'ice', hit: hp(3, 1, 'stun', 0.7, 2, 1), hitFrame: 12, sound: [['hit_strike', 0.6], ['se_ice', 0.6]] },
  BOMB_THUNDER: { symbol: 'bomb_thunder_mc', gravity: 2, bomb: true, elemental: 'thunder', hit: hp(3, 0.5, 'stun', 0.7, 2, 1), hitFrame: 12, sound: [['hit_strike', 0.6], ['se_shock', 1]] },
};

// --- Magies d'unités (castMagic → Ammo/Magic*.as) ----------------------------------------
export interface MagicDef { symbol: string; atCaster: boolean; hits: { frames: number[]; hit: HitParams }[]; cast?: Snd; sound?: Snd }
export const MAGIC: Record<string, MagicDef> = {
  fire: { symbol: 'magic_fire_mc', atCaster: false, hits: [{ frames: [6, 8, 10], hit: hp(3, 0.4, 'fly', 1, 3, 0) }], cast: [['se_swoosh', 0.3]], sound: [['hit_stab3', 0.3]] },
  ice: { symbol: 'magic_ice_mc', atCaster: false, hits: [{ frames: [22, 29, 37], hit: hp(3, 0.4, 'stun', 1, 4, 0) }], cast: [['se_ice', 0.3]], sound: [['hit_stab3', 0.3]] },
  thunder: { symbol: 'magic_thunder_mc', atCaster: true, hits: [{ frames: [8], hit: hp(1, 0.5, 'stun', 1, 7, 0) }], cast: [['se_shock', 0.5]], sound: [['hit_strike', 0.3]] },
  poison: { symbol: 'magic_poison_mc', atCaster: false, hits: [{ frames: [12, 15], hit: hp(5, 0.5, 'stun', 1, 2, 0) }], cast: [['se_swoosh', 0.3]], sound: [['hit_stab3', 0.3]] },
  dark: { symbol: 'magic_dark_mc', atCaster: false, hits: [{ frames: [5, 10], hit: hp(4, 0.3, 'stun', 1, 7, 0) }, { frames: [22], hit: hp(4, 0.4, 'stun', 1, -6, 0) }], cast: [['se_swoosh', 0.3]], sound: [['hit_stab3', 0.3]] },
};

// --- Sorts du joueur (SpellMgr.summonSpell → Spell/*.as) ---------------------------------
export type SpellKind = 'damage' | 'heal' | 'firstaid' | 'rage' | 'shield' | 'regen' | 'meteor' | 'tornado' | 'arrows' | 'build';
export interface SpellPart { dx: number; delay: number; scale: number }
export interface SpellDef {
  kind: SpellKind;
  symbol: string;
  frames: number[];
  damage: number;
  mult: number;
  elemental: string;
  hit: HitParams;
  /** copies décalées (Feu 2/3, Météores) : décalage x, retard en images Flash, échelle */
  parts: SpellPart[];
  /** bâtiment invoqué (b_tower…) */
  building?: string;
  /** sons au lancement, et quand le sort touche */
  cast?: Snd;
  sound?: Snd;
}
const one: SpellPart[] = [{ dx: 0, delay: 0, scale: 1 }];
const dmg = (symbol: string, damage: number, frames: number[], mult: number, effect: string, elemental: string, impact: number, push: number, fatality: number, parts = one): SpellDef =>
  ({ kind: 'damage', symbol, frames, damage, mult, elemental, hit: hp(11, mult, effect, impact, push, fatality), parts });
const heal = (power: number): SpellDef => ({ kind: 'heal', symbol: 'spell_heal_mc', frames: [34], damage: power, mult: 1, elemental: '', hit: hp(11, 1, '', 0, 0, 0), parts: one });
const buff = (kind: SpellKind, symbol: string, frame: number): SpellDef => ({ kind, symbol, frames: [frame], damage: 0, mult: 1, elemental: '', hit: hp(11, 1, '', 0, 0, 0), parts: one });
/** Écarts des météores autour du point visé : tirés une fois (graine fixe), comme avant pour une session. */
const meteorSpread = new Random(5);
const meteors = (n: number): SpellPart[] => Array.from({ length: n }, (_, k) => ({ dx: -50 + meteorSpread.next() * 100, delay: k * 20, scale: 1 }));
const build = (building: string): SpellDef => ({ kind: 'build', symbol: '', frames: [], damage: 0, mult: 1, elemental: '', hit: hp(0, 0, '', 0, 0, 0), parts: one, building });

/** Sons des sorts (Spell/*.as) : au lancement / à l'impact. */
const SPELL_SOUNDS: Record<string, [Snd, Snd]> = {
  s_firstaid: [[['hit_heal', 0.3]], []], s_heal: [[['se_heal2', 1]], []], s_rage: [[['se_rage2', 1]], []],
  s_regen: [[['se_regen2', 1]], []], s_shield: [[['se_shield2', 1]], []],
  s_fire: [[['se_fire', 1]], [['hit_strike', 0.5]]], s_ice: [[['se_ice2', 1]], [['hit_strike', 0.5]]],
  s_thunder: [[['se_thunder', 1], ['hit_thunder', 1]], [['hit_strike', 0.5]]],
  s_poison: [[['se_poison', 1], ['hit_poison', 1]], [['hit_strike', 0.5]]],
  s_tornado: [[['se_tornado', 1], ['se_tornado2', 1]], [['hit_strike', 0.5]]],
  s_meteor: [[['se_meteor', 0.5]], [['hit_meteor', 1], ['hit_strike', 0.5]]],
  s_arrow: [[['se_shoot', 0.6]], [['hit_arrow2', 0.3]]],
};

export const SPELLS: Record<string, SpellDef> = {
  s_firstaid: { ...buff('firstaid', 'spell_firstaid_mc', 25) },
  s_heal: heal(100), s_heal2: heal(320), s_heal3: heal(750), s_heal4: heal(1600), s_heal5: heal(3500),
  s_rage: buff('rage', 'spell_rage_mc', 44),
  s_regen: buff('regen', 'spell_regen_mc', 48),
  s_shield: buff('shield', 'spell_shield_mc', 49),
  s_arrow: { kind: 'arrows', symbol: 'spell_arrow_mc', frames: [], damage: 20, mult: 1, elemental: '', hit: hp(1, 1, 'stun', 1, 0, 0), parts: one },
  s_fire: dmg('spell_fire_mc', 500, [17, 23, 28, 33], 0.3, 'fly', 'fire', 0.8, 2, 0.5),
  s_fire2: dmg('spell_fire_mc', 500, [17, 23, 28, 33], 0.3, 'fly', 'fire', 0.8, 2, 0.5, [{ dx: -100, delay: 20, scale: 1 }, { dx: 0, delay: 0, scale: 1 }, { dx: 100, delay: 40, scale: 1 }]),
  s_fire3: dmg('spell_fire_mc', 500, [17, 23, 28, 33], 0.3, 'fly', 'fire', 0.8, 2, 0.5, [-200, -100, 0, 100, 200].map((dx, k) => ({ dx, delay: [60, 20, 0, 40, 80][k], scale: 1 }))),
  s_ice: dmg('spell_ice_mc', 650, [25, 30, 42], 0.4, 'stun', 'ice', 1, 2, 0.2),
  s_ice2: dmg('spell_ice_mc', 650, [25, 30, 42], 0.4, 'stun', 'ice', 1, 2, 0.2, [{ dx: 0, delay: 0, scale: 2 }]),
  s_thunder: dmg('spell_thunder_mc', 700, [6, 10, 14], 0.35, 'stun', 'thunder', 0.9, 3, 0.7),
  s_poison: dmg('spell_poison_mc', 300, [33], 1, 'stun', 'poison', 1, 3, 0),
  s_tornado: { ...dmg('spell_tornado_mc', 120, [29, 33], 0.5, 'fly', '', 0.8, 2, 0.5), kind: 'tornado' },
  s_meteor: { ...dmg('spell_meteor_mc', 800, [16, 19, 22, 25, 28, 31], 0.2, 'fly', 'fire', 0.8, 2, 0.5), kind: 'meteor', parts: meteors(3) },
  s_meteor2: { ...dmg('spell_meteor_mc', 800, [16, 19, 22, 25, 28, 31], 0.2, 'fly', 'fire', 0.8, 2, 0.5), kind: 'meteor', parts: meteors(5) },
  b_towerarrow: build('towerarrow'), b_towerfire: build('towerfire'), b_towerice: build('towerice'), b_towerthunder: build('towerthunder'),
  b_altar: build('altar'), b_wall: build('wall'), b_castle: build('castle'),
};
// variantes (Feu 2, Soins 3…) : mêmes sons que le sort de base
for (const [name, def] of Object.entries(SPELLS)) {
  const snd = SPELL_SOUNDS[name] ?? SPELL_SOUNDS[name.replace(/\d+$/, '')];
  if (snd) { def.cast = snd[0]; def.sound = snd[1]; }
}

// --- Impacts visuels (EffectManager) ----------------------------------------------------
export const HIT_FX: Record<string, string> = {
  slashEffect: 'hit_slash_mc', pierceEffect: 'hit_pierce_mc', strikeEffect: 'hit_strike_mc',
  crushEffect: 'hit_crush_mc', fatalEffect: 'hit_fatal_mc', magicEffect: 'hit_magic_mc', impactEffect: 'hit_impact_mc',
};

// --- Moteur des effets ------------------------------------------------------------------

const enum Mode { Projectile, Bomb, Anim, Meteor, Tornado, Rain, Visual, Decal, Part }

/** EffectManager.bodyBreakPart : préfixe des 3 morceaux (<préfixe>_part0..2) par name_id. */
const BODY_PARTS: Record<string, string> = {
  anubis: 'anubis', elf: 'archer', hobbit: 'hobbit', dwarf: 'dwarf', vampire: 'vampire', valkyrie: 'valkyrie',
  cavalry: 'cavalry', centaurion: 'centaur', dwarfenginer: 'dwarfenginer', goblin: 'goblin', succubus: 'succubus',
  tank: 'tank', taurus: 'taurus', witch: 'witch', wizard: 'wizard',
};
/** Symboles des morceaux d'une unité (vide si elle n'en a pas). */
export const bodyPartSymbols = (nameId: string) => (BODY_PARTS[nameId] ? [0, 1, 2].map((k) => `${BODY_PARTS[nameId]}_part${k}`) : []);
export const ALL_BODY_PARTS = Object.keys(BODY_PARTS).flatMap(bodyPartSymbols);
/** BodyPart : retirés sous y = 550 (Flash), soit 230 sous le sol */
const PART_FLOOR = 230;

/** EffectManager.bloodSpurt / bloodSpurt2 / bloodSplat : symbole selon la couleur du sang. */
export const BLOOD: Record<string, [string, string, string]> = {
  red: ['blood_spurt_mc', 'blood_spurt2_mc', 'blood_splat_mc'],
  purple: ['blood_spurt_purple_mc', 'blood_spurt2_purple_mc', 'blood_splat_purple_mc'],
  black: ['blood_spurt_black_mc', 'blood_spurt2_black_mc', 'blood_splat_black_mc'],
};
export const BLOOD_SYMBOLS = Object.values(BLOOD).flat();
const MAX_DECALS = 400;

interface FxKind { name: string; data: UnitAnimData; all: AnimRange; boom?: AnimRange }

/** Paramètres de dégâts portés par un effet (ceux de son lanceur, ou fixes pour un sort). */
interface Source { team: number; owner: number; atk: number; atkB?: number; attackType: string; elemental: string; fixed: boolean }

export class Effects {
  readonly kinds: FxKind[] = [];
  private kindIndex = new Map<string, number>();
  count = 0;
  private cap = 0;
  // état par effet
  kind = new Uint16Array(0);
  mode = new Uint8Array(0);
  team = new Uint8Array(0);
  owner = new Int32Array(0);
  x = new Float32Array(0);
  y = new Float32Array(0);
  prevX = new Float32Array(0);
  prevY = new Float32Array(0);
  vx = new Float32Array(0);
  vy = new Float32Array(0);
  rot = new Float32Array(0);
  scale = new Float32Array(0);
  flip = new Int8Array(0);
  /** temps (en images Flash) depuis le début de l'animation ; < 0 = en attente */
  frame = new Float32Array(0);
  life = new Float32Array(0);
  /** paramètres de dégâts */
  atk = new Float32Array(0);
  /** dégâts ajoutés contre les bâtiments (attack_building du tireur) */
  atkB = new Float32Array(0);
  fixed = new Uint8Array(0);
  /** sang et morceaux du corps : toujours simulés, dessinés seulement avec l'option « blood » */
  gore = new Uint8Array(0);
  attackType: string[] = [];
  elemental: string[] = [];
  def: (AmmoDef | MagicDef | SpellDef | null)[] = [];
  private buf: number[] = [];

  constructor(atlas: UnitAtlas, private world: World) {
    const names = new Set<string>([
      ...Object.values(AMMO).map((a) => a.symbol), ...Object.values(MAGIC).map((m) => m.symbol),
      ...Object.values(SPELLS).map((s) => s.symbol).filter(Boolean), ...Object.values(HIT_FX), ...BLOOD_SYMBOLS, ...ALL_BODY_PARTS, 'blood_explode_mc',
    ]);
    for (const name of names) {
      const data = atlas.units.get(name);
      if (!data) continue; // non chargé pour ce niveau (requiredAssets)
      this.kindIndex.set(name, this.kinds.length);
      this.kinds.push({ name, data, all: data.anims.all ?? { start: 0, length: data.frameCount.length, loop: false }, boom: data.anims.destroy });
    }
    this.grow(256);
  }

  /** Au moins n effets possibles (version Rust : l'état est recopié ici à chaque pas). */
  reserve(n: number) {
    if (n > this.cap) this.grow(n);
  }

  private grow(n: number) {
    let cap = Math.max(this.cap, 256);
    while (cap < n) cap *= 2;
    const re = <T extends Uint8Array | Int8Array | Uint16Array | Int32Array | Float32Array>(a: T, C: new (n: number) => T): T => { const b = new C(cap); b.set(a as never); return b; };
    this.kind = re(this.kind, Uint16Array); this.mode = re(this.mode, Uint8Array); this.team = re(this.team, Uint8Array);
    this.owner = re(this.owner, Int32Array); this.x = re(this.x, Float32Array); this.y = re(this.y, Float32Array);
    this.prevX = re(this.prevX, Float32Array); this.prevY = re(this.prevY, Float32Array);
    this.vx = re(this.vx, Float32Array); this.vy = re(this.vy, Float32Array); this.rot = re(this.rot, Float32Array);
    this.scale = re(this.scale, Float32Array); this.flip = re(this.flip, Int8Array); this.frame = re(this.frame, Float32Array);
    this.life = re(this.life, Float32Array); this.atk = re(this.atk, Float32Array); this.atkB = re(this.atkB, Float32Array); this.fixed = re(this.fixed, Uint8Array);
    this.gore = re(this.gore, Uint8Array);
    this.cap = cap;
  }

  clear() { this.count = 0; this.decals = 0; }

  /** flaques en cours : plafonnées pour les très grandes batailles */
  private decals = 0;

  private add(symbol: string, mode: Mode, x: number, y: number, src: Source, def: AmmoDef | MagicDef | SpellDef | null): number {
    const k = this.kindIndex.get(symbol);
    if (k === undefined) return -1;
    if (this.count === this.cap) this.grow(this.count + 1);
    const i = this.count++;
    this.kind[i] = k; this.mode[i] = mode; this.team[i] = src.team; this.owner[i] = src.owner;
    this.x[i] = this.prevX[i] = x; this.y[i] = this.prevY[i] = y;
    this.vx[i] = this.vy[i] = this.rot[i] = 0; this.scale[i] = 1; this.flip[i] = 1; this.frame[i] = 0; this.life[i] = 0;
    this.atk[i] = src.atk; this.atkB[i] = src.atkB ?? 0; this.fixed[i] = src.fixed ? 1 : 0; this.gore[i] = 0; this.attackType[i] = src.attackType; this.elemental[i] = src.elemental; this.def[i] = def;
    return i;
  }

  private remove(i: number) {
    const j = --this.count;
    if (i === j) return;
    // on déplace le dernier à la place de i
    this.kind[i] = this.kind[j]; this.mode[i] = this.mode[j]; this.team[i] = this.team[j]; this.owner[i] = this.owner[j];
    this.x[i] = this.x[j]; this.y[i] = this.y[j]; this.prevX[i] = this.prevX[j]; this.prevY[i] = this.prevY[j];
    this.vx[i] = this.vx[j]; this.vy[i] = this.vy[j]; this.rot[i] = this.rot[j]; this.scale[i] = this.scale[j]; this.flip[i] = this.flip[j];
    this.frame[i] = this.frame[j]; this.life[i] = this.life[j]; this.atk[i] = this.atk[j]; this.atkB[i] = this.atkB[j]; this.fixed[i] = this.fixed[j]; this.gore[i] = this.gore[j];
    this.attackType[i] = this.attackType[j]; this.elemental[i] = this.elemental[j]; this.def[i] = this.def[j];
  }

  private unitSource(u: number, elemental?: string): Source {
    const w = this.world, t = w.kinds[w.kind[u]].type;
    return { team: w.team[u], owner: u, atk: w.attackOf(u), atkB: t.attackBuilding, attackType: t.attackType, elemental: elemental ?? t.elemental, fixed: false };
  }

  // --- Lancements -------------------------------------------------------------------------

  /** castArrow : depuis l'unité u, vers l'avant (x ± 100, 10 px plus haut) ou vers sa cible si visé. */
  shoot(u: number, ammoName: string, dy: number, speed: number, aimed: boolean) {
    const w = this.world;
    const ammo = AMMO[ammoName] ?? AMMO.ARROW;
    const x = w.x[u], y = w.y[u] + dy * w.scale[u];
    let tx = x + w.dir[u] * 100, ty = y - 10;
    if (aimed) {
      const t = w.targetInReach(u);
      if (t >= 0) { tx = w.x[t]; ty = w.y[t] - w.bodyHeight(t) * 0.5; }
    }
    const i = this.add(ammo.symbol, ammo.bomb ? Mode.Bomb : Mode.Projectile, x, y, { ...this.unitSource(u), elemental: ammo.elemental || w.kinds[w.kind[u]].type.elemental }, ammo);
    if (i < 0) return;
    const dx = tx - x, dyy = ty - y;
    const sp = speed + Math.abs(dx / 20);
    const a = atan2(dyy, dx);
    this.vx[i] = cos(a) * sp;
    this.vy[i] = sin(a) * sp;
  }

  /** castMagic : animation de l'élément du lanceur sur sa cible (ou 250 px devant). */
  magic(u: number) {
    const w = this.world, t = w.kinds[w.kind[u]].type;
    const m = MAGIC[t.elemental] ?? MAGIC.dark;
    let x = w.x[u];
    if (!m.atCaster) {
      const target = w.targetInReach(u);
      x = target >= 0 ? w.x[target] : x + w.dir[u] * 250;
    }
    const i = this.add(m.symbol, Mode.Anim, x, w.y[u], this.unitSource(u), m);
    if (i >= 0) this.flip[i] = -w.dir[u];
    for (const [n, v] of m.cast ?? []) w.onSound(n, v, x);
  }

  /** Impact visuel (EffectManager) à une position, regardant dans la direction dir. */
  visual(fx: string, x: number, y: number, dir: number, scale = 1) {
    const symbol = HIT_FX[fx];
    if (!symbol) return;
    const i = this.add(symbol, Mode.Visual, x, y, { team: 0, owner: -1, atk: 0, attackType: '', elemental: '', fixed: true }, null);
    if (i >= 0) { this.flip[i] = -dir; this.scale[i] = scale; }
  }

  /**
   * Option « blood » de l'original (opt_show_blood) : n'agit que sur le dessin. Le sang est
   * simulé dans tous les cas, pour que l'option ne change rien à la bataille (déterminisme).
   */
  showBlood = true;

  /** Giclée de sang (1 : bloodSpurt, 2 : bloodSpurt2), taille 0,8 à 1,2. */
  blood(color: string, kind: 1 | 2, x: number, y: number, dir: number) {
    const sym = BLOOD[color]?.[kind - 1];
    if (!sym || !this.kindIndex.has(sym)) return;
    const i = this.add(sym, Mode.Visual, x, y, { team: 0, owner: -1, atk: 0, attackType: '', elemental: '', fixed: true }, null);
    if (i >= 0) { this.flip[i] = -dir; this.scale[i] = 0.8 + random.next() * 0.4; this.gore[i] = 1; }
  }

  /**
   * Fatalité (setHitState → bloodexplode + bodyBreakPart) : gerbe de sang à mi-hauteur
   * (sauf en vol) et 3 morceaux du corps qui s'envolent en tournant puis retombent.
   */
  bodyBreak(nameId: string, x: number, floorY: number, midY: number, flying: boolean) {
    const src = { team: 0, owner: -1, atk: 0, attackType: '', elemental: '', fixed: true };
    if (!flying && this.kindIndex.has('blood_explode_mc')) this.gore[this.add('blood_explode_mc', Mode.Visual, x, midY, src, null)] = 1;
    for (const sym of bodyPartSymbols(nameId)) {
      if (!this.kindIndex.has(sym)) continue;
      const i = this.add(sym, Mode.Part, x, floorY, src, null);
      this.gore[i] = 1;
      this.vx[i] = -2 + random.next() * 4;
      this.vy[i] = -(6 + random.next() * 3);
      this.life[i] = ((20 + random.next() * 10) * Math.PI) / 180; // vitesse de rotation
    }
  }

  /** Flaque au sol (BloodSplat), qui reste 100 à 200 images, sous les unités. */
  bloodSplat(color: string, x: number, y: number) {
    const sym = BLOOD[color]?.[2];
    if (!sym || !this.kindIndex.has(sym) || this.decals >= MAX_DECALS) return;
    this.decals++;
    const i = this.add(sym, Mode.Decal, x, y, { team: 0, owner: -1, atk: 0, attackType: '', elemental: '', fixed: true }, null);
    if (i >= 0) { this.life[i] = 100 + random.next() * 100; this.gore[i] = 1; }
  }

  /**
   * Zone touchée par un sort, de part et d'autre du point visé (px du monde) : la zone de frappe
   * de son animation aux images où il touche, pour chacune de ses copies. null si le sort ne vise
   * pas une zone (First Aid se joue sur le héros, les constructions se posent au point visé).
   */
  spellArea(name: string): { x0: number; x1: number; ally: boolean } | null {
    const s = SPELLS[name];
    if (!s || s.kind === 'firstaid' || s.kind === 'build') return null;
    const ally = s.kind === 'heal' || s.kind === 'rage' || s.kind === 'shield' || s.kind === 'regen';
    if (s.kind === 'arrows') return { x0: -50, x1: 50, ally };
    const k = this.kinds[this.kindIndex.get(s.symbol) ?? -1];
    if (!k) return null;
    let b0 = Infinity, b1 = -Infinity;
    for (const f of s.frames) {
      const box = k.data.hitBoxes[f - 1] ?? k.data.hitBoxes[f] ?? k.data.reach;
      if (box) { b0 = Math.min(b0, box[0]); b1 = Math.max(b1, box[2]); }
    }
    if (b0 > b1) return null;
    // météores : chacun tombe jusqu'à 50 px du point visé
    if (s.kind === 'meteor') return { x0: b0 - 50, x1: b1 + 50, ally };
    let x0 = Infinity, x1 = -Infinity;
    for (const part of s.parts) { x0 = Math.min(x0, part.dx + b0 * part.scale); x1 = Math.max(x1, part.dx + b1 * part.scale); }
    return { x0, x1, ally };
  }

  /** summonSpell : lance un sort du joueur à la position x. Renvoie false si impossible. */
  cast(name: string, x: number, team = 0): boolean {
    const s = SPELLS[name];
    if (!s) return false;
    const w = this.world;
    const src: Source = { team, owner: -1, atk: s.damage, attackType: '', elemental: s.elemental, fixed: true };
    if (s.kind === 'firstaid') {
      // SpellFirstAid : l'animation se joue sur le héros
      const h = w.heroIndex;
      if (h < 0 || !w.isAliveUnit(h)) return false;
      const i = this.add(s.symbol, Mode.Anim, w.x[h], 0, src, s);
      return i >= 0;
    }
    for (const [n, v] of s.cast ?? []) w.onSound(n, v, x);
    if (s.kind === 'build') return w.onBuild(s.building!, x);
    if (s.kind === 'arrows') {
      // createRainOfArrow : 51 flèches en diagonale depuis le haut gauche
      for (let k = 0; k <= 50; k++) {
        const tx = x - 50 + random.next() * 100;
        const i = this.add(s.symbol, Mode.Rain, tx - 100 - 320, -320 - 50 - random.next() * 100, src, s);
        if (i < 0) return false;
        this.vx[i] = 10 + random.next() * 10;
        this.vy[i] = 10 + random.next() * 10;
        this.life[i] = (20 + random.next() * 20) * 24;
      }
      return true;
    }
    for (const p of s.parts) {
      if (s.kind === 'meteor') {
        // SpellMeteor : part de 300 px autour, très haut, et fonce vers le point visé
        const px = x + p.dx;
        const sx = px - 300 + random.next() * 600, sy = -320 - 200;
        const i = this.add(s.symbol, Mode.Meteor, sx, sy, src, s);
        if (i < 0) return false;
        const a = atan2(0 - sy, px - sx), sp = 10 + random.next() * 20;
        this.vx[i] = cos(a) * sp; this.vy[i] = sin(a) * sp;
        this.frame[i] = -p.delay;
        continue;
      }
      const i = this.add(s.symbol, s.kind === 'tornado' ? Mode.Tornado : Mode.Anim, x + p.dx, 0, src, s);
      if (i < 0) return false;
      this.scale[i] = p.scale;
      this.frame[i] = -p.delay;
      if (s.kind === 'tornado') { this.vx[i] = 4; this.life[i] = 120; }
    }
    return true;
  }

  // --- Mise à jour ------------------------------------------------------------------------

  step() {
    const w = this.world, buf = this.buf;
    for (let i = 0; i < this.count; i++) {
      this.prevX[i] = this.x[i]; this.prevY[i] = this.y[i];
      const k = this.kinds[this.kind[i]];
      const before = this.frame[i];
      const mode = this.mode[i];
      if (before < 0) { this.frame[i] = before + FF; if (this.frame[i] >= 0) this.frame[i] = 0; this.prevX[i] = this.x[i]; continue; }

      if (mode === Mode.Part) {
        // BodyPart.frameHandle : frottement 0,98, gravité 0,3, rotation qui ralentit
        if (this.y[i] > PART_FLOOR) { this.remove(i--); continue; }
        const fr = DRAG_98;
        this.vx[i] *= fr; this.vy[i] += 0.3 * FF; this.life[i] *= fr;
        this.x[i] += this.vx[i] * FF; this.y[i] += this.vy[i] * FF;
        this.rot[i] += this.life[i] * FF;
        continue;
      }
      if (mode === Mode.Decal) {
        this.life[i] -= FF;
        if (this.life[i] <= 0) { this.decals--; this.remove(i--); }
        continue;
      }
      if (mode === Mode.Projectile) {
        const ammo = this.def[i] as AmmoDef;
        if (this.y[i] > 0 || this.x[i] < -300 || this.x[i] > w.length + 300) { this.remove(i--); continue; }
        this.rot[i] = atan2(this.vy[i], this.vx[i]);
        this.x[i] += this.vx[i] * FF; this.y[i] += this.vy[i] * FF;
        this.vx[i] *= DRAG_98; this.vy[i] += ammo.gravity * FF;
        const n = this.hitTest(i, ammo.hit.maxTargets, buf);
        if (n > 0) {
          for (let j = 0; j < n; j++) this.applyHit(i, buf[j], ammo.hit);
          for (const [sn, v] of ammo.sound ?? []) w.onSound(sn, v, this.x[i]);
          this.visual(ammo.symbol === 'stone_mc' ? 'strikeEffect' : 'pierceEffect', this.x[i], this.y[i], Math.sign(this.vx[i]) || 1);
          this.remove(i--);
        }
        continue;
      }
      if (mode === Mode.Bomb) {
        const ammo = this.def[i] as AmmoDef;
        if (this.life[i] === 0) {
          // en vol jusqu'au sol, puis explosion (étiquette « destroy »)
          if (this.y[i] >= 0) { this.life[i] = 1; this.y[i] = 0; this.rot[i] = 0; this.frame[i] = k.boom ? k.boom.start : 0; continue; }
          this.rot[i] = atan2(this.vy[i], this.vx[i]);
          this.x[i] += this.vx[i] * FF; this.y[i] += this.vy[i] * FF;
          this.vx[i] *= DRAG_98; this.vy[i] += ammo.gravity * FF;
          this.frame[i] = (this.frame[i] + FF) % (k.boom ? k.boom.start : 1);
          continue;
        }
        this.frame[i] += FF;
        const hf = (ammo.hitFrame ?? 12) - 1;
        if (before < hf && this.frame[i] >= hf) {
          for (const [sn, v] of ammo.sound ?? []) w.onSound(sn, v, this.x[i]);
          const n = this.hitTest(i, ammo.hit.maxTargets, buf);
          for (let j = 0; j < n; j++) this.applyHit(i, buf[j], ammo.hit);
        }
        if (this.frame[i] >= k.all.length) this.remove(i--);
        continue;
      }
      if (mode === Mode.Rain) {
        // flèche de la pluie : ligne droite freinée, se plante au sol
        if (this.y[i] > -20) { this.life[i] -= FF; if (this.life[i] <= 0) this.remove(i--); continue; }
        this.x[i] += this.vx[i] * FF; this.y[i] += this.vy[i] * FF;
        const f = DRAG_98;
        this.vx[i] *= f; this.vy[i] *= f;
        this.rot[i] = atan2(this.vy[i], this.vx[i]);
        const s = this.def[i] as SpellDef;
        const n = this.hitTest(i, 1, buf);
        if (n > 0) { this.applyHit(i, buf[0], s.hit); this.remove(i--); continue; }
        if (this.y[i] > -20) this.life[i] = 50 + random.next() * 50;
        continue;
      }
      if (mode === Mode.Meteor) {
        const boom = k.boom?.start ?? 6;
        if (this.frame[i] < boom) {
          if (this.y[i] > -20) { this.frame[i] = boom; this.rot[i] = 0; }
          else {
            const f = DRAG_98;
            this.vx[i] *= f; this.vy[i] *= f;
            this.x[i] += this.vx[i] * FF; this.y[i] += this.vy[i] * FF;
            this.rot[i] = atan2(this.vy[i], this.vx[i]);
            this.frame[i] = (this.frame[i] + FF) % boom;
            continue;
          }
        }
      }
      if (mode === Mode.Tornado) {
        // avance à partir de l'image 19, durée de vie 120 images, puis « destroy »
        if (this.frame[i] >= 18) { this.x[i] += this.vx[i] * FF; this.vx[i] *= DRAG_98; }
        this.life[i] -= FF;
        const boom = k.boom?.start ?? k.all.length;
        if (this.life[i] > 0 && this.frame[i] + FF >= boom) this.frame[i] = 18; // boucle tant qu'il vit
      }
      // Animations (magie, sorts, impacts) : coups aux images prévues
      this.frame[i] += FF;
      const d = this.def[i];
      if (d && 'hits' in d) {
        for (const h of d.hits) for (const f of h.frames) {
          if (before < f - 1 && this.frame[i] >= f - 1) {
            const n = this.hitTest(i, h.hit.maxTargets, buf);
            for (let j = 0; j < n; j++) this.applyHit(i, buf[j], h.hit);
            if (n > 0) for (const [sn, v] of (d as MagicDef).sound ?? []) this.world.onSound(sn, v, this.x[i]);
          }
        }
      } else if (d && 'kind' in d) {
        for (const f of d.frames) if (before < f - 1 && this.frame[i] >= f - 1) this.spellEvent(i, d);
      }
      if (this.frame[i] >= k.all.length) this.remove(i--);
    }
  }

  private spellEvent(i: number, s: SpellDef) {
    const w = this.world, buf = this.buf;
    if (s.kind === 'firstaid') { w.heal(w.heroIndex, w.maxHp[w.heroIndex] * 0.6); return; }
    const ally = s.kind === 'heal' || s.kind === 'rage' || s.kind === 'shield' || s.kind === 'regen';
    const n = this.hitTest(i, 11, buf, ally);
    if (n > 0 && !ally) for (const [sn, v] of s.sound ?? []) w.onSound(sn, v, this.x[i]);
    for (let j = 0; j < n; j++) {
      const u = buf[j];
      if (s.kind === 'heal') w.heal(u, s.damage);
      else if (s.kind === 'rage' || s.kind === 'shield' || s.kind === 'regen') w.setBuff(u, s.kind);
      else this.applyHit(i, u, s.hit);
    }
  }

  /** Unités (ennemies, ou alliées si `allies`) touchées par la zone de frappe de l'effet i. */
  private hitTest(i: number, max: number, out: number[], allies = false): number {
    const k = this.kinds[this.kind[i]];
    const fi = Math.min(k.data.frameCount.length - 1, Math.max(0, Math.floor(this.frame[i])));
    const box: Box | null = k.data.hitBoxes[fi] ?? k.data.reach;
    if (!box) return 0;
    const s = this.scale[i], fl = this.flip[i];
    let x0 = box[0] * s, x1 = box[2] * s;
    const y0 = box[1] * s, y1 = box[3] * s;
    if (fl < 0) { const t = x0; x0 = -x1; x1 = -t; }
    // rotation (projectiles) : boîte englobante de la zone tournée
    let bx0 = x0, bx1 = x1, by0 = y0, by1 = y1;
    const r = this.rot[i];
    if (r) {
      const c = cos(r), sn = sin(r);
      const xs = [x0, x1, x0, x1], ys = [y0, y0, y1, y1];
      bx0 = by0 = Infinity; bx1 = by1 = -Infinity;
      for (let q = 0; q < 4; q++) {
        const px = xs[q] * c - ys[q] * sn, py = xs[q] * sn + ys[q] * c;
        bx0 = Math.min(bx0, px); bx1 = Math.max(bx1, px); by0 = Math.min(by0, py); by1 = Math.max(by1, py);
      }
    }
    const team = allies ? this.team[i] : 1 - this.team[i];
    return this.world.unitsInRect(team, this.x[i] + bx0, this.y[i] + by0, this.x[i] + bx1, this.y[i] + by1, max, out);
  }

  private applyHit(i: number, u: number, h: HitParams) {
    const w = this.world;
    const dir = Math.sign(this.vx[i]) || -this.flip[i] || 1;
    if (this.fixed[i]) {
      // setDamageHit (sorts) : dégâts fixes
      w.hitFixed(u, this.atk[i] * h.mult, h.effect, this.elemental[i], h.impact, h.push, h.fatality);
    } else {
      // setHitTest du lanceur (projectiles, magies)
      w.hitBy(this.team[i], this.atk[i], this.attackType[i], this.elemental[i], dir, u, h, this.atkB[i]);
    }
  }

  // --- Rendu ------------------------------------------------------------------------------

  /** Écrit les instances des effets : flaques (sous les unités) ou le reste (au-dessus). */
  draw(r: import('flash-toolkit/runtime/renderer').InstancedRenderer, alpha: number, decals = false) {
    for (let i = 0; i < this.count; i++) {
      if (this.frame[i] < 0 || (this.mode[i] === Mode.Decal) !== decals || (this.gore[i] && !this.showBlood)) continue;
      const k = this.kinds[this.kind[i]];
      const data = k.data;
      const fpos = Math.min(data.frameCount.length - 1, Math.max(0, this.frame[i] + alpha * FF));
      const frame = Math.floor(fpos);
      const px = this.prevX[i] + (this.x[i] - this.prevX[i]) * alpha;
      const py = this.prevY[i] + (this.y[i] - this.prevY[i]) * alpha;
      const s = this.scale[i], fl = this.flip[i];
      const c = Math.cos(this.rot[i]), sn = Math.sin(this.rot[i]);
      const count = data.frameCount[frame];
      const first = data.frameStart[frame];
      let wo = r.alloc(count) * 10;
      const f32 = r.f32, u32 = r.u32, inst = data.inst, packed = data.packed;
      for (let p = first * 15, q = first * 4, end = (first + count) * 15; p < end; p += 15, q += 4, wo += 10) {
        // pièce → miroir → échelle → rotation → position
        const a = inst[p + 1] * fl * s, b = inst[p + 2] * s, cc = inst[p + 3] * fl * s, d = inst[p + 4] * s;
        const tx = inst[p + 5] * fl * s, ty = inst[p + 6] * s;
        f32[wo] = c * a - sn * b; f32[wo + 1] = sn * a + c * b;
        f32[wo + 2] = c * cc - sn * d; f32[wo + 3] = sn * cc + c * d;
        f32[wo + 4] = c * tx - sn * ty + px; f32[wo + 5] = sn * tx + c * ty + py;
        u32[wo + 6] = packed[q]; u32[wo + 7] = packed[q + 1]; u32[wo + 8] = packed[q + 2]; u32[wo + 9] = packed[q + 3];
      }
    }
  }
}
