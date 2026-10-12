// Simulation du champ de bataille, en « structure de tableaux » (un tableau typé par
// propriété) : pas d'objet par unité, donc pas de ramasse-miettes et un parcours
// mémoire très rapide, même avec des milliers d'unités.
//
// Comportement repris de CharacterBase.as :
// - chaque unité a un POSTE (drapeau du groupe, position de garde, ou cible d'une vague) ;
// - toutes les 12 images Flash, si son délai d'action est écoulé : un ennemi touche sa
//   zone de frappe → elle attaque ; sinon un ennemi à moins de 100 px de son poste →
//   elle va vers lui ; sinon elle rejoint son poste ; reculer se fait sans combattre ;
// - attaque : coups (setHitTest), tirs (castArrow) et magie (castMagic) aux images prévues ;
// - dégâts : attaque × mult + 0..10, résistance au type, bouclier ÷2, 5 % de critiques ×2 ;
//   étourdissement / projection selon la garde de la cible ; effets élémentaires ;
// - états : brûlure et poison (dégâts réguliers), gel et foudre (paralysie),
//   rage (attaque ×1,5), bouclier, régénération.
//
// Repère vertical : y = 0 est le sol, les unités sont entre -20 et 0 (getFloorY - random × 20).
import type { AnimRange, Box, UnitAnimData, UnitAtlas } from 'flash-toolkit/runtime/unitData';
import { FF, type Effects, type HitParams } from './effects';
import { FLASH_FPS, type UnitType } from './gameData';
import { random } from './random';
import { DRAG_30 } from './simMath';

/** Pas de simulation fixe ; le rendu interpole entre deux pas. */
export const DT = 1 / 30;
/** Profondeur de la ligne de combat (CharacterBase : getFloorY - random * 20). */
export const LANE_DEPTH = 20;
/** Durée du fondu après la fin de l'animation de mort. */
const FADE_TIME = 1;
/** Délai entre deux décisions de l'IA (12 images Flash). */
const AI_DELAY = 12 / FLASH_FPS;
/**
 * updateStateAttack : _timer_wait_action = wait_action × 24 + random × 24 images. Ce délai
 * court aussi pendant l'animation d'attaque : quand elle est plus longue (chevalier : 76
 * images), l'unité réattaque aussitôt. Sinon, pendant le reste du délai, une unité au corps à
 * corps reprend sa marche vers sa cible (elle avance un peu entre deux coups), tandis qu'une
 * unité à distance reste sur place tant qu'un ennemi est à sa portée (un archer garde ses
 * distances).
 */
const attackDelay = (waitAction: number) => (waitAction * 24 + random.next() * 24) / FLASH_FPS;
/** Portée de vue autour du poste (getTargetInSightRange). */
const SIGHT = 100;
/** Durées des états, en images Flash. */
const BUFF_TIME = 30 * 24, DOT_TIME = 20 * 24, STUN_TIME = 5 * 24, DOT_PERIOD = 60;

export const enum State { Move, Idle, Attack, Hit, Dead, Fly }
// Identifiants d'animation (index dans Kind.anims)
export const enum Anim { Standby, Move, Attack, Hit, Dead, Fly, Recover, HitStun }
const ANIM_NAMES = ['standby', 'move', 'attack', 'hit', 'dead', 'fly', 'recover', 'hit_stun'];

export const enum Role { Unit, Hero, Boss, Structure }

/** Événement d'attaque : coup au corps à corps, tir ou magie, à un instant de l'animation. */
type AttackEvent =
  | { time: number; type: 'hit'; hit: HitParams; box: Box; fx?: { fn: string; dx: number; dy: number; scale: number }; sounds?: [string, number][] }
  | { time: number; type: 'shot'; ammo: string; dy: number; speed: number; speedRand: number; aimed: boolean }
  | { time: number; type: 'magic' }
  | { time: number; type: 'sound'; name: string; volume: number };

export interface Kind {
  type: UnitType;
  data: UnitAnimData;
  anims: AnimRange[];
  events: AttackEvent[];
  /** attaque à distance (tirs ou magie) : garde ses distances entre deux attaques */
  ranged: boolean;
  /** l'unité attaque-t-elle ? (coups, tirs ou magie) */
  attacks: boolean;
}

/** Résistance (−2..2) → multiplicateur de réduction, comme getResistanceMult (y compris 2 → 0,5). */
function resistMult(r: number) {
  if (r >= 1) return 0.5;
  if (r === -1) return -0.5;
  if (r <= -2) return -1;
  return 0;
}

/** Teintes des états (colorTransform…, ajout RVB sur 255) : brûlure, poison, gel, foudre, rage, bouclier, régén. */
export const TINTS = {
  burn: [120, 30, 0], poison: [30, 0, 120], freeze: [0, 60, 180], shock: [90, 180, 30],
  rage: [30, 0, 0], shield: [30, 30, 10], regen: [0, 30, 0],
} as const;

export class World {
  readonly kinds: Kind[] = [];
  readonly kindIndex = new Map<string, number>();
  readonly fps: number;
  capacity = 0;
  /** Plus grand index utilisé + 1 (on parcourt 0..high). */
  high = 0;
  aliveCount = 0;
  kills = [0, 0];
  /** Incrémenté à chaque apparition : le rendu ne retrie la profondeur que s'il change. */
  spawnVersion = 0;
  /** Longueur du terrain (limites des projectiles). */
  length = 3000;
  heroIndex = -1;
  /** Projectiles, magies, sorts, impacts. */
  fx!: Effects;
  /** Nombre d'unités vivantes par groupe (recalculé à chaque pas). */
  readonly groupCount = new Int32Array(256);
  /** Appelé quand une unité meurt (héros, boss, bâtiment…). */
  onDeath: (i: number) => void = () => {};
  /** Appelé quand un bâtiment déclenche son action (portail : faire apparaître une unité). */
  onStructureAction: (i: number) => void = () => {};
  /** playSoundEffect(nom, volume) à la position x (branché sur le moteur audio par le jeu). */
  onSound: (name: string, volume: number, x: number) => void = () => {};
  /**
   * setHitDamageText : texte au-dessus de l'unité (style : 0 dégâts, 1 brûlure, 2 soin,
   * 3 poison, 4 gel, 5 foudre).
   */
  onText: (text: string, style: number, x: number, y: number) => void = () => {};

  /** Texte à la position de setHitDamageText (clip.y - boxBody.height). */
  private say(e: number, text: string, style: number) {
    const b = this.kinds[this.kind[e]].data.body;
    this.onText(text, style, this.x[e], this.y[e] + this.lift[e] - (b[3] - b[1]) * this.scale[e]);
  }
  /** Sorts de construction (b_tower…) : renvoie true si le bâtiment a été posé. */
  onBuild: (name: string, x: number) => boolean = () => false;

  alive!: Uint8Array;
  team!: Uint8Array;
  kind!: Uint8Array;
  state!: Uint8Array;
  anim!: Uint8Array;
  group!: Uint8Array;
  role!: Uint8Array;
  /** Direction du regard : -1 gauche, +1 droite (les dessins regardent à gauche). */
  dir!: Int8Array;
  /** Index du prochain événement de l'attaque en cours. */
  nextEvent!: Uint8Array;
  x!: Float32Array;
  prevX!: Float32Array;
  y!: Float32Array;
  /** hauteur au-dessus du sol pendant une projection (≤ 0 = en l'air) et sa vitesse */
  lift!: Float32Array;
  prevLift!: Float32Array;
  liftV!: Float32Array;
  /** vitesse de recul (px par image Flash) */
  vx!: Float32Array;
  hp!: Float32Array;
  maxHp!: Float32Array;
  atk!: Float32Array;
  scale!: Float32Array;
  speed!: Float32Array;
  /** Poste (drapeau, garde) et destination courante. */
  post!: Float32Array;
  moveTo!: Float32Array;
  /** Délai avant la prochaine décision / action (s). */
  actionTimer!: Float32Array;
  animTime!: Float32Array;
  /** États (en images Flash restantes) */
  tRage!: Float32Array; tShield!: Float32Array; tRegen!: Float32Array;
  /** compteurs (images Flash) de la récupération au repos et de health_regen */
  tRecover!: Float32Array; tRegen2!: Float32Array;
  tBurn!: Float32Array; tPoison!: Float32Array; tFreeze!: Float32Array; tShock!: Float32Array;
  burnDmg!: Float32Array; poisonDmg!: Float32Array;
  fresh!: Uint8Array;
  private free: number[] = [];

  // Listes des combattants de chaque équipe, triées par x (pour les recherches de cibles)
  private sortedIdx = [new Int32Array(0), new Int32Array(0)];
  private sortedX = [new Float32Array(0), new Float32Array(0)];
  private sortedCount = [0, 0];
  private sortKeys = [new Float64Array(0), new Float64Array(0)];
  /** Unités apparues depuis le dernier pas (à insérer dans les listes triées). */
  private pending: number[] = [];
  /** Plus grande demi-largeur de corps : marge des recherches par x. */
  private maxBody = 0;
  private hitBuf: number[] = [];

  constructor(atlas: UnitAtlas, types: UnitType[]) {
    this.fps = atlas.fps;
    for (const type of types) {
      const data = atlas.units.get(type.symbol);
      if (!data) throw new Error(`Unité absente de l'atlas : ${type.symbol} (ajoute-la à « npm run atlas »)`);
      const anims = ANIM_NAMES.map((n, k) => data.anims[n] ?? data.anims[k === Anim.HitStun || k === Anim.Fly || k === Anim.Recover ? 'hit' : 'standby'] ?? data.anims.standby ?? data.anims.all);
      const atk = data.anims.attack ?? data.anims.standby ?? data.anims.all;
      const rel = (frame: number) => (frame - 1 - atk.start) / this.fps;
      const events: AttackEvent[] = [
        ...type.hits.map((h) => ({
          time: rel(h.frame), type: 'hit' as const, box: data.hitBoxes[h.frame - 1] ?? data.reach, fx: h.fx, sounds: h.sounds,
          hit: { maxTargets: h.maxTargets, mult: h.mult, effect: h.effect, impact: h.stun, push: h.knock, fatality: h.fatality },
        })),
        ...type.shots.map((s) => ({ time: rel(s.frame), type: 'shot' as const, ammo: s.ammo, dy: s.dy, speed: s.speed, speedRand: s.speedRand, aimed: s.aimed })),
        ...type.magic.map((f) => ({ time: rel(f), type: 'magic' as const })),
        ...type.sounds.map((s) => ({ time: rel(s.frame), type: 'sound' as const, name: s.name, volume: s.volume })),
      ].filter((e) => e.time >= 0).sort((a, b) => a.time - b.time);
      this.kindIndex.set(type.key, this.kinds.length);
      this.kinds.push({ type, data, anims, events, attacks: events.some((e) => e.type !== 'sound'), ranged: events.some((e) => e.type === 'shot' || e.type === 'magic') });
      this.maxBody = Math.max(this.maxBody, Math.abs(data.body[0]), Math.abs(data.body[2]));
    }
    this.grow(1024);
  }

  /** Au moins n unités possibles (version Rust : l'état est recopié ici à chaque pas). */
  reserve(n: number) {
    if (n > this.capacity) this.grow(n);
  }

  private grow(min: number) {
    let cap = Math.max(this.capacity, 1024);
    while (cap < min) cap *= 2;
    const re = <T extends Uint8Array | Int8Array | Float32Array | Int32Array>(old: T | undefined, C: new (n: number) => T): T => {
      const a = new C(cap);
      if (old) a.set(old as never);
      return a;
    };
    this.alive = re(this.alive, Uint8Array); this.team = re(this.team, Uint8Array); this.kind = re(this.kind, Uint8Array);
    this.state = re(this.state, Uint8Array); this.anim = re(this.anim, Uint8Array); this.group = re(this.group, Uint8Array);
    this.role = re(this.role, Uint8Array); this.dir = re(this.dir, Int8Array); this.nextEvent = re(this.nextEvent, Uint8Array);
    this.x = re(this.x, Float32Array); this.prevX = re(this.prevX, Float32Array); this.y = re(this.y, Float32Array);
    this.lift = re(this.lift, Float32Array); this.prevLift = re(this.prevLift, Float32Array); this.liftV = re(this.liftV, Float32Array);
    this.vx = re(this.vx, Float32Array); this.hp = re(this.hp, Float32Array); this.maxHp = re(this.maxHp, Float32Array);
    this.atk = re(this.atk, Float32Array); this.scale = re(this.scale, Float32Array); this.speed = re(this.speed, Float32Array);
    this.post = re(this.post, Float32Array); this.moveTo = re(this.moveTo, Float32Array);
    this.actionTimer = re(this.actionTimer, Float32Array); this.animTime = re(this.animTime, Float32Array);
    this.tRage = re(this.tRage, Float32Array); this.tShield = re(this.tShield, Float32Array); this.tRegen = re(this.tRegen, Float32Array);
    this.tRecover = re(this.tRecover, Float32Array); this.tRegen2 = re(this.tRegen2, Float32Array);
    this.tBurn = re(this.tBurn, Float32Array); this.tPoison = re(this.tPoison, Float32Array);
    this.tFreeze = re(this.tFreeze, Float32Array); this.tShock = re(this.tShock, Float32Array);
    this.burnDmg = re(this.burnDmg, Float32Array); this.poisonDmg = re(this.poisonDmg, Float32Array);
    this.fresh = re(this.fresh, Uint8Array);
    for (let t = 0; t < 2; t++) {
      const idx = new Int32Array(cap);
      idx.set(this.sortedIdx[t].subarray(0, Math.min(this.sortedIdx[t].length, cap)));
      this.sortedIdx[t] = idx;
      this.sortedX[t] = new Float32Array(cap);
      this.sortKeys[t] = new Float64Array(cap);
    }
    this.capacity = cap;
  }

  /**
   * Crée une unité. team 0 = joueur (regarde à droite), 1 = ennemi (regarde à gauche).
   * hp / attack / scale à 0 → valeurs du type.
   */
  spawn(kindId: number, team: number, x: number, y: number, opts: { group?: number; post?: number; hp?: number; attack?: number; scale?: number; role?: Role } = {}): number {
    let i = this.free.pop();
    if (i === undefined) {
      if (this.high === this.capacity) this.grow(this.high + 1);
      i = this.high++;
    }
    const k = this.kinds[kindId];
    this.alive[i] = 1;
    this.team[i] = team;
    this.kind[i] = kindId;
    this.group[i] = opts.group ?? 0;
    this.role[i] = opts.role ?? (k.type.structure ? Role.Structure : Role.Unit);
    this.dir[i] = team === 0 ? 1 : -1;
    this.x[i] = this.prevX[i] = x;
    this.y[i] = y;
    this.lift[i] = this.prevLift[i] = this.liftV[i] = this.vx[i] = 0;
    this.maxHp[i] = this.hp[i] = opts.hp || k.type.hp;
    this.atk[i] = opts.attack || k.type.attack;
    this.scale[i] = opts.scale || 1;
    // CharacterBase.setup : speed + random * 0.5 (pixels par image Flash)
    this.speed[i] = k.type.speed + random.next() * 0.5 * FLASH_FPS;
    this.post[i] = this.moveTo[i] = opts.post ?? x;
    this.actionTimer[i] = random.next() * AI_DELAY;
    this.tRecover[i] = this.tRegen2[i] = this.tRage[i] = this.tShield[i] = this.tRegen[i] = this.tBurn[i] = this.tPoison[i] = this.tFreeze[i] = this.tShock[i] = 0;
    this.setAnim(i, State.Idle, Anim.Standby);
    this.animTime[i] = random.next(); // désynchronise les cycles
    this.aliveCount++;
    this.spawnVersion++;
    this.fresh[i] = 1;
    this.pending.push(i);
    return i;
  }

  clear() {
    this.alive.fill(0);
    this.free = [];
    this.high = 0;
    this.aliveCount = 0;
    this.kills = [0, 0];
    this.spawnVersion++;
    this.fresh.fill(0);
    this.pending.length = 0;
    this.sortedCount[0] = this.sortedCount[1] = 0;
    this.groupCount.fill(0);
    this.fx?.clear();
  }

  /** commandMove : nouveau poste pour toutes les unités d'un groupe (± 50 px comme l'original). */
  commandGroup(team: number, group: number, x: number) {
    for (let i = 0; i < this.high; i++) {
      if (this.alive[i] && this.team[i] === team && this.group[i] === group && this.state[i] !== State.Dead) {
        this.post[i] = this.moveTo[i] = this.role[i] === Role.Hero ? x : x - 50 + random.next() * 100;
      }
    }
  }

  private remove(i: number) {
    this.alive[i] = 0;
    this.free.push(i);
    this.aliveCount--;
  }

  private setAnim(i: number, state: State, anim: Anim) {
    this.state[i] = state;
    this.anim[i] = anim;
    this.animTime[i] = 0;
  }

  /** Durée de l'animation courante, en secondes. */
  animDuration(i: number) {
    return this.kinds[this.kind[i]].anims[this.anim[i]].length / this.fps;
  }

  isStructure(i: number) { return this.role[i] === Role.Structure; }
  isAliveUnit(i: number) { return i >= 0 && this.alive[i] === 1 && this.state[i] !== State.Dead; }
  /** getDamage : attaque, ×1,5 sous rage. */
  attackOf(i: number) { return this.tRage[i] > 0 ? this.atk[i] * 1.5 : this.atk[i]; }
  bodyHeight(i: number) { const b = this.kinds[this.kind[i]].data.body; return (b[3] - b[1]) * this.scale[i]; }

  // --- Listes triées par x ----------------------------------------------------------

  /**
   * D'un pas à l'autre l'ordre ne change presque pas : on repart de l'ordre précédent et
   * un tri par insertion corrige les rares dépassements. Beaucoup d'apparitions → tri natif.
   */
  private buildTargets() {
    const { alive, state, team, x, fresh } = this;
    const pending = this.pending;
    if (pending.length > 256) {
      this.fullSort();
    } else {
      for (let t = 0; t < 2; t++) {
        const idx = this.sortedIdx[t];
        let n = 0;
        for (let j = 0; j < this.sortedCount[t]; j++) {
          const i = idx[j];
          if (alive[i] && !fresh[i] && state[i] !== State.Dead && team[i] === t) idx[n++] = i;
        }
        for (let j = 0; j < pending.length; j++) {
          const i = pending[j];
          if (alive[i] && team[i] === t && state[i] !== State.Dead) idx[n++] = i;
        }
        for (let j = 1; j < n; j++) {
          const v = idx[j], vx = x[v];
          let k = j - 1;
          while (k >= 0 && x[idx[k]] > vx) { idx[k + 1] = idx[k]; k--; }
          idx[k + 1] = v;
        }
        this.sortedCount[t] = n;
      }
    }
    for (let j = 0; j < pending.length; j++) fresh[pending[j]] = 0;
    pending.length = 0;
    for (let t = 0; t < 2; t++) {
      const idx = this.sortedIdx[t], xs = this.sortedX[t];
      for (let j = 0; j < this.sortedCount[t]; j++) xs[j] = x[idx[j]];
    }
  }

  private fullSort() {
    const { alive, state, team, x } = this;
    const keys = this.sortKeys;
    this.sortedCount[0] = this.sortedCount[1] = 0;
    for (let i = 0; i < this.high; i++) {
      if (!alive[i] || state[i] === State.Dead) continue;
      const t = team[i];
      keys[t][this.sortedCount[t]++] = Math.round((x[i] + 10000) * 16) * 1048576 + i;
    }
    for (let t = 0; t < 2; t++) {
      const n = this.sortedCount[t];
      const k = keys[t].subarray(0, n).sort();
      const idx = this.sortedIdx[t];
      for (let j = 0; j < n; j++) idx[j] = k[j] % 1048576;
    }
  }

  /** Premier index (dans la liste triée de l'équipe t) dont x >= v. */
  private lowerBound(t: number, v: number) {
    const xs = this.sortedX[t];
    let lo = 0, hi = this.sortedCount[t];
    while (lo < hi) { const m = (lo + hi) >> 1; if (xs[m] < v) lo = m + 1; else hi = m; }
    return lo;
  }

  /** Bornes horizontales du corps de l'unité e. */
  private bodyX(e: number, out: [number, number]) {
    const b = this.kinds[this.kind[e]].data.body;
    const ex = this.x[e], ed = this.dir[e], es = this.scale[e];
    out[0] = ed < 0 ? ex + b[0] * es : ex - b[2] * es;
    out[1] = ed < 0 ? ex + b[2] * es : ex - b[0] * es;
  }
  private bx: [number, number] = [0, 0];

  /**
   * Ennemis de l'unité i dont le corps touche la zone `box` (repère de l'unité, regard
   * vers la gauche) quand elle regarde dans la direction `dir`. Remplit `out`, renvoie le nombre.
   */
  private enemiesInBox(i: number, box: Box, dir: number, max: number, out: number[]): number {
    const x = this.x[i], s = this.scale[i];
    const h0 = dir < 0 ? x + box[0] * s : x - box[2] * s;
    const h1 = dir < 0 ? x + box[2] * s : x - box[0] * s;
    const t = 1 - this.team[i];
    const xs = this.sortedX[t], idx = this.sortedIdx[t], n = this.sortedCount[t];
    let found = 0;
    out.length = 0;
    for (let j = this.lowerBound(t, h0 - this.maxBody * 1.5); j < n && xs[j] <= h1 + this.maxBody * 1.5; j++) {
      const e = idx[j];
      this.bodyX(e, this.bx);
      if (this.bx[1] >= h0 && this.bx[0] <= h1) {
        out.push(e);
        if (++found >= max) break;
      }
    }
    return found;
  }

  /** Unités de l'équipe `team` dont le corps (2D) touche le rectangle donné (projectiles, sorts). */
  unitsInRect(team: number, x0: number, y0: number, x1: number, y1: number, max: number, out: number[]): number {
    const xs = this.sortedX[team], idx = this.sortedIdx[team], n = this.sortedCount[team];
    let found = 0;
    out.length = 0;
    for (let j = this.lowerBound(team, x0 - this.maxBody * 1.5); j < n && xs[j] <= x1 + this.maxBody * 1.5; j++) {
      const e = idx[j];
      if (this.state[e] === State.Dead) continue;
      this.bodyX(e, this.bx);
      if (this.bx[1] < x0 || this.bx[0] > x1) continue;
      const b = this.kinds[this.kind[e]].data.body, s = this.scale[e];
      const top = this.y[e] + this.lift[e] + b[1] * s, bottom = this.y[e] + this.lift[e] + b[3] * s;
      if (bottom < y0 || top > y1) continue;
      out.push(e);
      if (++found >= max) break;
    }
    return found;
  }

  /** getTargetChildInHitBox : première cible dans la zone de frappe au repos, ou -1. */
  targetInReach(i: number): number {
    const k = this.kinds[this.kind[i]];
    return this.enemiesInBox(i, k.data.reach, this.dir[i], 1, this.hitBuf) > 0 ? this.hitBuf[0] : -1;
  }

  /** Ennemi le plus proche à moins de SIGHT px du poste (getTargetInSightRange), sinon NaN. */
  private enemyNearPost(i: number): number {
    const t = 1 - this.team[i], p = this.post[i];
    const j = this.lowerBound(t, p - SIGHT);
    if (j < this.sortedCount[t] && this.sortedX[t][j] <= p + SIGHT) {
      let best = this.sortedX[t][j], bestD = Math.abs(best - p);
      for (let k = j + 1; k < this.sortedCount[t] && this.sortedX[t][k] <= p + SIGHT; k++) {
        const d = Math.abs(this.sortedX[t][k] - p);
        if (d < bestD) { bestD = d; best = this.sortedX[t][k]; }
      }
      return best;
    }
    return NaN;
  }

  // --- Dégâts, soins, états -------------------------------------------------------------

  /** setHitTest : coup d'une unité (ou de son projectile / sa magie). */
  hitBy(team: number, atk: number, attackType: string, elemental: string, dir: number, e: number, h: HitParams, atkBuilding = 0) {
    if (!this.isAliveUnit(e) || this.team[e] === team) return;
    const ke = this.kinds[this.kind[e]];
    let dmg = atk * h.mult + random.next() * 10;
    if (this.role[e] === Role.Structure) dmg += atkBuilding * h.mult;
    dmg -= dmg * resistMult(ke.type.resist[attackType] ?? 0);
    dmg -= dmg * ke.type.reduceDamage;
    if (this.tShield[e] > 0) dmg *= 0.5;
    if (random.next() <= 0.05) dmg *= 2; // coup critique
    dmg = Math.floor(dmg);
    if (dmg < 0) return;
    this.applyDamage(e, dmg, team);
    this.say(e, `-${dmg}`, 0);
    this.bleed(e);
    if (this.state[e] === State.Dead) { this.fatality(e, h.fatality); return; }
    this.reactions(e, dmg, h.effect, h.impact, dir * Math.abs(h.push), elemental);
  }

  /** setDamageHit : dégâts fixes (sorts). */
  hitFixed(e: number, damage: number, effect: string, elemental: string, impact: number, push: number, fatality: number) {
    if (!this.isAliveUnit(e)) return;
    let dmg = damage + random.next() * 10;
    if (random.next() <= 0.05) dmg *= 2;
    dmg = Math.floor(dmg);
    this.applyDamage(e, dmg, 1 - this.team[e]);
    this.say(e, `-${dmg}`, 0);
    this.bleed(e);
    if (this.state[e] === State.Dead) { this.fatality(e, fatality); return; }
    this.reactions(e, dmg, effect, impact, 1 + random.next() * push, elemental);
  }

  /**
   * setHitState sur un coup mortel : avec la probabilité (fatalité du coup − guard_fatality),
   * l'unité est détruite sur-le-champ (état « destroy ») : gerbe de sang et morceaux du corps
   * au lieu de l'animation de mort. Héros et bâtiments y résistent (guard_fatality 999).
   */
  private fatality(e: number, fatality: number) {
    const k = this.kinds[this.kind[e]];
    if (!k.type.canHit || this.role[e] === Role.Structure) return;
    const chance = Math.max(fatality - (k.type.guard.fatality ?? 0), 0);
    if (chance <= 0 || random.next() > chance) return;
    const b = k.data.body, h = (b[3] - b[1]) * this.scale[e];
    const flying = this.lift[e] < -1;
    this.fx.bodyBreak(k.type.nameId, this.x[e], this.y[e] + this.lift[e], this.y[e] + this.lift[e] - h * 0.5, flying);
    this.remove(e);
  }

  private applyDamage(e: number, dmg: number, byTeam: number) {
    this.hp[e] -= dmg;
    if (this.hp[e] <= 0) {
      this.hp[e] = 0;
      this.kills[byTeam]++;
      this.lift[e] = 0; this.liftV[e] = 0;
      this.setAnim(e, State.Dead, Anim.Dead);
      // setDamage : cri de mort d'un héros ou d'un boss (allié / ennemi)
      if (this.role[e] === Role.Hero || this.role[e] === Role.Boss) this.onSound(this.team[e] === 0 ? 'hit_slayhero' : 'hit_slayhero2', 0.8, this.x[e]);
      this.onDeath(e);
    }
  }

  /** setEffect("blood") : giclée à hauteur du corps (30 % grande), flaque au sol sauf en vol. */
  private bleed(e: number) {
    const k = this.kinds[this.kind[e]];
    if (!k.type.blood) return;
    const s = this.scale[e], b = k.data.body;
    const h = (b[3] - b[1]) * s;
    const off = 20 + random.next() * Math.min(50, h - 20);
    const y = this.y[e] + this.lift[e];
    this.fx.blood(k.type.blood, random.next() < 0.3 ? 1 : 2, this.x[e], y - off, this.dir[e]);
    if (this.state[e] !== State.Fly) this.fx.bloodSplat(k.type.blood, this.x[e], this.y[e]);
  }

  /** Projection / étourdissement (setHitState) et effets élémentaires. */
  private reactions(e: number, dmg: number, effect: string, impact: number, push: number, elemental: string) {
    const ke = this.kinds[this.kind[e]];
    if (this.role[e] === Role.Structure || !ke.type.canHit) return;
    const g = ke.type.guard;
    const chance = Math.max(impact - (g[effect] ?? 0), 0);
    if (random.next() <= chance) this.hitState(e, effect, push);
    else if (effect === 'fly' && random.next() <= chance) this.hitState(e, 'stun', push);
    // effet élémentaire si la cible n'y résiste pas
    if (elemental && random.next() > (g[elemental === 'fire' ? 'burn' : elemental === 'ice' ? 'freeze' : elemental === 'thunder' ? 'shock' : elemental] ?? 0)) {
      if (elemental === 'fire' && this.tBurn[e] <= 0) this.say(e, 'BURN', 1);
      else if (elemental === 'poison' && this.tPoison[e] <= 0) this.say(e, 'POISON', 3);
      else if (elemental === 'ice' && this.tFreeze[e] <= 0) this.say(e, 'FREEZE', 4);
      else if (elemental === 'thunder' && this.tShock[e] <= 0) this.say(e, 'STUN', 5);
      if (elemental === 'fire') { this.burnDmg[e] = dmg * 0.2; this.tBurn[e] = DOT_TIME; this.tPoison[e] = this.tFreeze[e] = this.tShock[e] = 0; }
      else if (elemental === 'poison') { this.poisonDmg[e] = dmg * 0.2; this.tPoison[e] = DOT_TIME; this.tBurn[e] = this.tFreeze[e] = this.tShock[e] = 0; }
      else if (elemental === 'ice') { this.tFreeze[e] = STUN_TIME; this.tBurn[e] = this.tPoison[e] = this.tShock[e] = 0; }
      else if (elemental === 'thunder') { this.tShock[e] = STUN_TIME; this.tBurn[e] = this.tPoison[e] = this.tFreeze[e] = 0; }
    }
  }

  private hitState(e: number, effect: string, push: number) {
    if (effect === 'fly') {
      this.vx[e] = -1 + random.next() * 2 + push;
      this.liftV[e] = -(8 + random.next() * 2 + Math.abs(push));
      this.lift[e] += this.liftV[e] * 0.5;
      this.setAnim(e, State.Fly, Anim.Fly);
    } else if (effect === 'stun') {
      this.vx[e] = push;
      this.setAnim(e, State.Hit, Anim.Hit);
    }
  }

  heal(e: number, amount: number) {
    if (!this.isAliveUnit(e)) return;
    this.hp[e] = Math.min(this.maxHp[e], this.hp[e] + amount);
    this.say(e, `+${Math.floor(amount)}`, 2); // setDamageHeal
  }

  /** setFlagRage / Shield / Regen : un seul bonus à la fois, 30 × 24 images. */
  setBuff(e: number, kind: 'rage' | 'shield' | 'regen') {
    if (!this.isAliveUnit(e) || this.role[e] === Role.Structure) return;
    if (kind === 'rage' && this.tRage[e] <= 0) this.say(e, 'RAGE', 1);
    else if (kind === 'shield' && this.tShield[e] <= 0) this.say(e, 'SHIELD', 5);
    else if (kind === 'regen' && this.tRegen[e] <= 0) this.say(e, 'REGEN', 2);
    this.tRage[e] = kind === 'rage' ? BUFF_TIME : 0;
    this.tShield[e] = kind === 'shield' ? BUFF_TIME : 0;
    this.tRegen[e] = kind === 'regen' ? BUFF_TIME : 0;
  }

  /** Teinte d'état à afficher (TINTS) ou null. */
  tint(i: number): readonly number[] | null {
    if (this.tBurn[i] > 0) return TINTS.burn;
    if (this.tPoison[i] > 0) return TINTS.poison;
    if (this.tFreeze[i] > 0) return TINTS.freeze;
    if (this.tShock[i] > 0) return TINTS.shock;
    if (this.tRage[i] > 0) return TINTS.rage;
    if (this.tShield[i] > 0) return TINTS.shield;
    if (this.tRegen[i] > 0) return TINTS.regen;
    return null;
  }

  // --- Pas de simulation ------------------------------------------------------------

  private updateTimers(i: number) {
    // updateTimerStat : dégâts / soins toutes les 60 images Flash
    const tick = (t: Float32Array) => {
      const before = t[i];
      t[i] = Math.max(0, before - FF);
      return before > 0 && Math.floor(before / DOT_PERIOD) !== Math.floor(t[i] / DOT_PERIOD);
    };
    if (tick(this.tBurn) && this.state[i] !== State.Dead) {
      const d = Math.floor(this.burnDmg[i] * (1 + random.next() * 0.2));
      this.applyDamage(i, d, 1 - this.team[i]);
      this.say(i, `-${d}`, 1);
    }
    if (tick(this.tPoison) && this.state[i] !== State.Dead) {
      const d = Math.floor(this.poisonDmg[i] * (1 + random.next() * 0.2));
      this.applyDamage(i, d, 1 - this.team[i]);
      this.say(i, `-${d}`, 3);
    }
    if (tick(this.tRegen)) this.heal(i, this.maxHp[i] * 0.05);
    // CharacterBase.frameHandle : +10 PV toutes les 24 images au repos, et health_regen toutes les 5 s
    if (this.state[i] === State.Idle && this.role[i] !== Role.Structure) {
      this.tRecover[i] -= FF;
      if (this.tRecover[i] <= 0) { this.tRecover[i] = 24; this.hp[i] = Math.min(this.maxHp[i], this.hp[i] + 10); }
    }
    const regen = this.kinds[this.kind[i]].type.regen;
    if (regen > 0) {
      this.tRegen2[i] -= FF;
      if (this.tRegen2[i] <= 0) { this.tRegen2[i] = 24 * 5; this.heal(i, regen); }
    }
    this.tRage[i] = Math.max(0, this.tRage[i] - FF);
    this.tShield[i] = Math.max(0, this.tShield[i] - FF);
    this.tFreeze[i] = Math.max(0, this.tFreeze[i] - FF);
    this.tShock[i] = Math.max(0, this.tShock[i] - FF);
  }

  step() {
    this.buildTargets();
    const { alive, state, x, prevX, animTime, actionTimer, team, dir, groupCount, group, role, moveTo } = this;
    groupCount.fill(0);
    const buf = this.hitBuf;
    for (let i = 0; i < this.high; i++) {
      if (!alive[i]) continue;
      prevX[i] = x[i];
      this.prevLift[i] = this.lift[i];
      const k = this.kinds[this.kind[i]];
      const before = animTime[i];
      animTime[i] = before + DT;
      actionTimer[i] -= DT;

      if (state[i] === State.Dead) {
        if (role[i] !== Role.Structure && role[i] !== Role.Hero && animTime[i] > this.animDuration(i) + FADE_TIME) this.remove(i);
        continue;
      }
      groupCount[group[i]]++;
      this.updateTimers(i);
      if (state[i] === State.Dead) continue;
      const st = state[i];

      if (role[i] === Role.Structure) {
        // Bâtiment : n'agit que si un ennemi est dans sa zone (portail : ± 500 px ; tours : tirs)
        if (st === State.Attack) {
          this.runAttack(i, k, before);
          if (state[i] === State.Attack && animTime[i] >= this.animDuration(i)) this.setAnim(i, State.Idle, Anim.Standby);
        } else if (actionTimer[i] <= 0 && k.type.cooldown > 0) {
          actionTimer[i] = AI_DELAY;
          if (this.enemiesInBox(i, k.data.reach, dir[i] || -1, 1, buf) > 0) {
            actionTimer[i] = attackDelay(k.type.cooldown);
            this.nextEvent[i] = 0;
            this.setAnim(i, State.Attack, Anim.Attack);
            this.onStructureAction(i);
          }
        }
        continue;
      }

      // Projection : vol balistique, puis relevé
      if (st === State.Fly) {
        this.liftV[i] += 0.9 * FF;
        this.lift[i] += this.liftV[i] * FF;
        x[i] += this.vx[i] * FF;
        if (this.lift[i] >= 0) {
          this.lift[i] = 0; this.liftV[i] = 0; this.vx[i] = 0; this.setAnim(i, State.Hit, Anim.Recover);
          // updateStateHit : son d'atterrissage selon la taille de l'unité
          const size = k.type.size;
          if (size === 'small') this.onSound('hit_landing', 1, x[i]);
          else this.onSound('hit_landing2', size === 'medium' ? 0.6 : 1, x[i]);
        }
        continue;
      }
      // Recul pendant la réaction (frottement 0,3 par image)
      if (this.vx[i]) { x[i] += this.vx[i] * FF; this.vx[i] *= DRAG_30; if (Math.abs(this.vx[i]) < 0.05) this.vx[i] = 0; }

      // Gel / foudre : paralysé
      if (this.tFreeze[i] > 0 || this.tShock[i] > 0) {
        if (this.anim[i] !== Anim.HitStun) this.setAnim(i, State.Hit, Anim.HitStun);
        continue;
      }
      if (st === State.Hit) {
        if (this.anim[i] === Anim.HitStun || animTime[i] >= this.animDuration(i)) this.setAnim(i, State.Idle, Anim.Standby);
        continue;
      }
      if (st === State.Attack) {
        this.runAttack(i, k, before);
        if (state[i] === State.Attack && animTime[i] >= this.animDuration(i)) this.setAnim(i, State.Idle, Anim.Standby);
        continue;
      }

      // Move / Idle
      const enemySide = team[i] === 0 ? 1 : -1;
      const retreating = (moveTo[i] - x[i]) * enemySide < -4; // destination derrière soi
      // une unité à l'arrêt ne repart qu'à la fin de son délai (sauf repli) ; en marche, elle continue
      const ready = actionTimer[i] <= 0;
      if (!retreating && ready) {
        if (k.attacks && this.enemiesInBox(i, k.data.reach, enemySide, 1, buf) > 0) {
          dir[i] = enemySide;
          actionTimer[i] = attackDelay(k.type.cooldown);
          this.nextEvent[i] = 0;
          this.setAnim(i, State.Attack, Anim.Attack);
          continue;
        }
        const target = this.enemyNearPost(i);
        moveTo[i] = Number.isNaN(target) ? this.post[i] : target;
        actionTimer[i] = AI_DELAY;
      }
      const delta = moveTo[i] - x[i];
      // Pendant le délai entre deux attaques : une unité au corps à corps continue d'avancer vers
      // sa cible ; une unité à distance (tirs, magie) reste sur place tant qu'un ennemi est à sa
      // portée (un archer garde ses distances).
      const mayMove = !k.ranged || st === State.Move || retreating || ready || this.enemiesInBox(i, k.data.reach, enemySide, 1, buf) === 0;
      if (Math.abs(delta) > 4 && k.type.speed > 0 && mayMove) {
        const d = Math.sign(delta);
        dir[i] = d;
        const stepX = this.speed[i] * DT;
        x[i] = Math.abs(delta) <= stepX ? moveTo[i] : x[i] + d * stepX;
        if (st !== State.Move) this.setAnim(i, State.Move, Anim.Move);
      } else {
        dir[i] = enemySide;
        if (st !== State.Idle) this.setAnim(i, State.Idle, Anim.Standby);
      }
    }
    this.fx.step();
  }

  /** Événements de l'attaque en cours franchis pendant ce pas : coups, tirs, magie. */
  private runAttack(i: number, k: Kind, before: number) {
    const buf = this.hitBuf;
    for (let ev = k.events[this.nextEvent[i]]; ev && before < ev.time && this.animTime[i] >= ev.time; ev = k.events[this.nextEvent[i]]) {
      this.nextEvent[i]++;
      if (ev.type === 'hit') {
        const n = this.enemiesInBox(i, ev.box, this.dir[i], ev.hit.maxTargets, buf);
        const targets = buf.slice(0, n);
        for (const e of targets) this.hitBy(this.team[i], this.attackOf(i), k.type.attackType, k.type.elemental, this.dir[i], e, ev.hit, k.type.attackBuilding);
        if (n > 0 && ev.fx) this.fx.visual(ev.fx.fn, this.x[i] - this.dir[i] * ev.fx.dx * this.scale[i], this.y[i] + ev.fx.dy * this.scale[i], this.dir[i], ev.fx.scale);
        if (n > 0 && ev.sounds) for (const [name, vol] of ev.sounds) this.onSound(name, vol, this.x[i]);
      } else if (ev.type === 'sound') {
        this.onSound(ev.name, ev.volume, this.x[i]);
      } else if (ev.type === 'shot') {
        this.fx.shoot(i, ev.ammo, ev.dy, ev.speed + random.next() * ev.speedRand, ev.aimed);
      } else {
        this.fx.magic(i);
      }
      if (this.state[i] !== State.Attack) return;
    }
  }
}
