// Données du jeu original (public/assets/data/game.json, produit par tools/extract-data.mjs)
// et construction des types d'unités utilisés par la simulation.

export const FLASH_FPS = 22;

export interface UnitRow {
  id: number;
  name_id: string;
  name_str: string;
  desc: string;
  pop: number;
  health: number;
  unit_size: string;
  blood_color: string;
  enable_hit: boolean;
  enable_move: boolean;
  attack: number;
  attack_type: string;
  attack_elemental: string;
  resist_strike: number;
  resist_slash: number;
  resist_pierce: number;
  resist_magic: number;
  guard_stun: number;
  guard_fly: number;
  guard_fatality: number;
  guard_burn: number;
  guard_freeze: number;
  guard_shock: number;
  guard_poison: number;
  speed: number;
  wait_action: number;
  wait_spawn: number;
  rank: number;
  abilities: string[];
}

export interface AbilityRow {
  id: number; name_id: string; name_str: string; desc: string; rank: number; spell_manacost?: number;
  health?: number; health_boost?: number; health_regen?: number; attack?: number; damage_mult?: number; defense_mult?: number;
  attack_building?: number; attack_elemental?: string; speed?: number; pop?: number;
  resist_strike?: number; resist_slash?: number; resist_pierce?: number; resist_magic?: number;
}

type Lit = string | number | boolean | null;
/** onHit : dans le bloc « if (setHitTest(…)) { … } », n'a lieu que si le coup touche */
export interface ScriptAction { fn: string; args: Lit[]; onHit?: boolean }

export interface StageUnit { type: string; unit: string; x: number; y: number; group: number; hp: number; attack: number; element: string; scale: number }
export interface StageData {
  id: number;
  fn: string;
  background: string;
  /** setupBackground(…, variante) : 0 aucune météo, 1 neige, 2 pluie, 3 pluie de sang */
  backgroundVariant?: number;
  length: number;
  units: StageUnit[];
  portals: { kind: string; x: number; group: number; hp: number; attack: number; spawn: string; level: number }[];
  waves: { pool: string; level: number; delay: number }[];
  expReward?: number;
  /** musique (SoundManager : bgm_battle, bgm_battle_boss, bgm_battle_heroic) */
  bgm?: string;
  unitReward?: string;
  itemReward?: string;
}

export interface GameData {
  units: UnitRow[];
  items: { id: number; name_id: string; name_str: string; desc: string; rank: number; ability_name_id: string }[];
  abilities: AbilityRow[];
  unitSymbols: Record<string, { symbol: string; base: string }>;
  unitScripts: Record<string, { symbol: string; class: string; events: { frames: number[]; actions: ScriptAction[] }[] }>;
  enemyVariants: Record<string, { type: string; unit: string; hp: number; attack: number; element: string; scale: number }>;
  wavePools: Record<string, Record<string, string[]>>;
  stages: StageData[];
  worldMap: { area: number; nodes: { button: string; stage: number; title: string; desc: string; target: string; unlock: string | null }[] }[];
}

export async function loadGameData(url = '/assets/data/game.json'): Promise<GameData> {
  return (await fetch(url)).json();
}

/** Un coup porté à une image donnée (setHitTest du script de l'unité). */
export interface HitDef {
  /** currentFrame Flash (1..n) */
  frame: number;
  maxTargets: number;
  mult: number;
  /** "stun" ou "fly" */
  effect: string;
  stun: number;
  knock: number;
  fatality: number;
  /** impact visuel quand le coup touche (EffectManager) : position relative, regard à gauche */
  fx?: { fn: string; dx: number; dy: number; scale: number };
  /** sons joués seulement si le coup touche (dans le « if (setHitTest(…)) » d'origine) */
  sounds?: [string, number][];
}

/** Son d'une image d'animation (playSoundEffect hors coup : élan, tir…). */
export interface SoundDef { frame: number; name: string; volume: number }

/** Tir d'un projectile (castArrow) : type, hauteur de départ, vitesse, visée directe. */
export interface ShotDef {
  frame: number;
  ammo: string;
  /** décalage vertical du départ (clip.y - N → -N) */
  dy: number;
  speed: number;
  speedRand: number;
  aimed: boolean;
}

export interface UnitType {
  /** nom dans le jeu original (goblin, heroknight…) */
  id: string;
  /** clé du type dans la simulation : id, ou « +id » pour la version du joueur (compétences, objet) */
  key: string;
  /** identifiant numérique (icônes : image n° id de icon_unit) */
  num: number;
  symbol: string;
  name: string;
  hp: number;
  attack: number;
  attackType: string;
  /** pixels par seconde */
  speed: number;
  /** secondes entre deux actions (wait_action) */
  cooldown: number;
  spawnDelay: number;
  pop: number;
  guardStun: number;
  resist: Record<string, number>;
  /** élément ajouté aux coups (fire, ice, thunder, poison, dark…) */
  elemental: string;
  /** résistance aux effets : stun, fly, fatality, burn, freeze, shock, poison */
  guard: Record<string, number>;
  hits: HitDef[];
  shots: ShotDef[];
  /** images où l'unité lance sa magie (castMagic) */
  magic: number[];
  /** sons joués à une image donnée, sans condition */
  sounds: SoundDef[];
  structure: boolean;
  canHit: boolean;
  /** part des dégâts reçus retirée (reduce_damage, compétences p_rdm*) */
  reduceDamage: number;
  /** soins toutes les 5 s (health_regen) */
  regen: number;
  /** dégâts ajoutés contre les bâtiments (attack_building) */
  attackBuilding: number;
  /** couleur du sang : red, purple, black ou '' (aucun) */
  blood: string;
  /** name_id de CharBaseStat (ex. « elf » pour toutes ses variantes) */
  nameId: string;
  /** unit_size : small, medium ou big (son d'atterrissage) */
  size: string;
}

/** Compétences apprises (identifiants, 0 = non apprise) et objet porté d'une unité du joueur. */
export interface PlayerBonus { abilities: number[]; item: number }

const RESISTS = ['strike', 'slash', 'pierce', 'magic'] as const;

/**
 * CharTotalStat.init après unlockAbilityPlayer : stats d'une unité du joueur avec ses
 * compétences et l'effet de son objet. Les compétences remplacent l'élément et les
 * résistances ; l'objet ne remplace une résistance que s'il l'améliore.
 */
export function totalStats(data: GameData, row: UnitRow, bonus?: PlayerBonus) {
  const ab = (bonus?.abilities ?? []).map((id) => data.abilities.find((a) => a.id === id)).filter((a): a is AbilityRow => !!a);
  const itemName = bonus?.item ? data.items.find((it) => it.id === bonus.item)?.ability_name_id : undefined;
  const itemAb = itemName ? data.abilities.find((a) => a.name_id === itemName) : undefined;
  const all = itemAb ? [...ab, itemAb] : ab;
  const sum = (k: keyof AbilityRow) => all.reduce((t, a) => t + (Number(a[k]) || 0), 0);
  // les champs « int » de l'original tronquent
  let health = Math.trunc(row.health + sum('health'));
  health = Math.trunc(health + health * sum('health_boost'));
  let attack = Math.trunc(row.attack + sum('attack'));
  attack = Math.trunc(attack + attack * sum('damage_mult'));
  let elemental = row.attack_elemental ?? '';
  for (const a of all) if (a.attack_elemental) elemental = a.attack_elemental;
  const resist: Record<string, number> = {};
  for (const r of RESISTS) {
    let v = row[`resist_${r}`];
    for (const a of ab) if (a[`resist_${r}`]) v = a[`resist_${r}`]!;
    const it = itemAb?.[`resist_${r}`] ?? 0;
    if (it && it > v) v = it;
    resist[r] = v;
  }
  return {
    health, attack, elemental, resist,
    pop: row.pop + sum('pop'),
    speed: row.speed + sum('speed'),
    reduceDamage: sum('defense_mult'),
    regen: sum('health_regen'),
    attackBuilding: sum('attack_building'),
  };
}

/**
 * Type d'unité à partir de son nom (ex. « goblin », « heroknight », « portal »). Avec
 * `bonus`, c'est la version du joueur (clé « +nom ») : compétences et objet appliqués.
 */
export function unitTypeFrom(data: GameData, name: string, bonus?: PlayerBonus): UnitType {
  const sym = data.unitSymbols[name];
  const base = sym?.base ?? name;
  const row = data.units.find((u) => u.name_id === base);
  if (!row) throw new Error(`Unité inconnue : ${name}`);
  const hits: HitDef[] = [];
  for (const ev of data.unitScripts[name]?.events ?? data.unitScripts[base]?.events ?? []) {
    const h = ev.actions.find((a) => a.fn === 'setHitTest');
    if (!h) continue;
    const [, , maxTargets, mult, effect, stun, knock, fatality] = h.args;
    const fxa = ev.actions.find((a) => /Effect$/.test(a.fn) && a.fn !== 'playSoundEffect');
    const off = (v: Lit | undefined) => { const m = /([+-])\s*(\d+)/.exec(String(v ?? '')); return m ? (m[1] === '-' ? -1 : 1) * Number(m[2]) : 0; };
    const fx = fxa ? { fn: fxa.fn, dx: off(fxa.args[0]), dy: off(fxa.args[1]), scale: Number(fxa.args[2] ?? 1) } : undefined;
    const hitSounds = ev.actions.filter((a) => a.fn === 'playSoundEffect' && a.onHit).map((a) => [String(a.args[0]), Number(a.args[1] ?? 1)] as [string, number]);
    for (const frame of ev.frames) {
      hits.push({ frame, maxTargets: Number(maxTargets ?? 3), mult: Number(mult ?? 1), effect: String(effect ?? 'stun'), stun: Number(stun ?? 0), knock: Number(knock ?? 0), fatality: Number(fatality ?? 0), fx, sounds: hitSounds });
    }
  }
  hits.sort((a, b) => a.frame - b.frame);
  // Tirs et magie : « clip.y - 70 » → -70 ; « 16 + Math.random() * 8 » → 16 et 8
  const shots: ShotDef[] = [];
  const magic: number[] = [];
  const sounds: SoundDef[] = [];
  const num = (v: Lit | undefined, re: RegExp) => Number(re.exec(String(v ?? ''))?.[1] ?? 0);
  for (const ev of data.unitScripts[name]?.events ?? data.unitScripts[base]?.events ?? []) {
    for (const a of ev.actions) {
      if (a.fn === 'castArrow') {
        for (const frame of ev.frames) {
          shots.push({
            frame, ammo: String(a.args[0] || 'ARROW'),
            dy: -num(a.args[2], /-\s*(\d+)/), speed: num(a.args[3], /=?\s*(\d+)/), speedRand: num(a.args[3], /\*\s*(\d+)/),
            aimed: a.args[4] === true,
          });
        }
      } else if (a.fn === 'castMagic') magic.push(...ev.frames);
    }
    // sons joués à chaque fois (hors du bloc « si le coup touche ») : élan, impact au sol…
    for (const a of ev.actions) {
      if (a.fn === 'playSoundEffect' && !a.onHit) for (const frame of ev.frames) sounds.push({ frame, name: String(a.args[0]), volume: Number(a.args[1] ?? 1) });
    }
  }
  const st = totalStats(data, row, bonus);
  return {
    id: name,
    key: bonus ? `+${name}` : name,
    num: row.id,
    symbol: sym?.symbol ?? `${name}_mc`,
    name: row.name_str,
    hp: st.health,
    attack: st.attack,
    attackType: row.attack_type,
    speed: st.speed * FLASH_FPS,
    cooldown: row.wait_action,
    spawnDelay: row.wait_spawn,
    pop: st.pop,
    guardStun: row.guard_stun,
    resist: st.resist,
    elemental: st.elemental,
    guard: { stun: row.guard_stun, fly: row.guard_fly, fatality: row.guard_fatality, burn: row.guard_burn, freeze: row.guard_freeze, shock: row.guard_shock, poison: row.guard_poison },
    hits,
    shots,
    magic,
    sounds,
    structure: !row.enable_move,
    canHit: row.enable_hit,
    reduceDamage: st.reduceDamage,
    regen: st.regen,
    attackBuilding: st.attackBuilding,
    blood: row.blood_color ?? '',
    nameId: row.name_id,
    size: row.unit_size ?? 'medium',
  };
}
