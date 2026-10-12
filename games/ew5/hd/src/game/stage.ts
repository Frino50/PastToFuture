// Une bataille construite à partir des données d'un niveau du jeu original
// (BattleControlEnemy.initStageN, PlayerUnit.as, EnemyWave.as, ZBuildPortal.as) :
// - le HÉROS est la base du joueur : s'il meurt, la bataille est perdue ;
// - tuer le BOSS gagne la bataille ;
// - les groupes d'unités du joueur réapparaissent (wait_spawn) jusqu'à leur population ;
// - le joueur place le drapeau du héros ou d'un groupe ; ses unités y vont ;
// - portails : une unité de leur réserve à chaque action (max 10) ; à moitié pleins, ils
//   envoient leur groupe vers le joueur ; vagues : des renforts arrivent par la droite.
import type { UnitAtlas } from 'flash-toolkit/runtime/unitData';
import { AMMO, BLOOD_SYMBOLS, bodyPartSymbols, Effects, HIT_FX, MAGIC, SPELLS } from './effects';
import { HEALTH_BAR_SYMBOLS } from './render/drawWorld';
import { WEATHER_SYMBOLS } from './render/weather';
import { FLASH_FPS, unitTypeFrom, type GameData, type PlayerBonus, type StageData, type UnitType } from './gameData';
import { DT, LANE_DEPTH, Role, State, World } from './world';
import { fingerprint, newSeed, random } from './random';

/** Bâtiments invocables par les sorts b_* (SpellMgr) → nom d'unité. */
const BUILDINGS = ['towerarrow', 'towerfire', 'towerice', 'towerthunder', 'wall', 'altar'];
const MAX_BUILDINGS = 4;
const BUILD_GROUP = 2;

/** Groupe du héros (PlayerUnit : setGroup(1)). */
const HERO_GROUP = 1;
/** Position du drapeau au départ (PlayerUnit.flag_pos_x). */
const START_FLAG = 100;
/** Groupe des vagues ennemies (EnemyWave.GROUP). */
const WAVE_GROUP = 90;
const PORTAL_MAX = 10;
const WAVE_MAX = 25;
/** Règles ci-dessus, transmises à la version Rust (simSetup.ts). */
export const STAGE_RULES = { MAX_BUILDINGS, BUILD_GROUP, HERO_GROUP, START_FLAG, WAVE_GROUP, PORTAL_MAX, WAVE_MAX };

/** Noms des unités d'un niveau : héros, formation, ennemis placés, portails, réserves de vagues. */
function stageUnitNames(data: GameData, stage: StageData, heroName: string, formation: string[]) {
  const names = new Set<string>([heroName, ...formation, ...stage.units.map((u) => u.unit), ...stage.portals.map((p) => p.kind)]);
  const pools = [...stage.portals.map((p) => [p.spawn, p.level] as const), ...stage.waves.map((w) => [w.pool, w.level] as const)];
  for (const [pool, level] of pools) {
    for (const v of data.wavePools[pool]?.[level] ?? []) names.add(data.enemyVariants[v]?.unit ?? v);
  }
  return names;
}

/**
 * Ce qu'un niveau doit charger : symboles (unités, projectiles, magies, sorts, impacts,
 * bâtiments des sorts de construction) et décor. Rien d'autre n'est téléchargé.
 */
export function requiredAssets(data: GameData, stageId: number, heroName: string, formation: string[], spells: string[]) {
  const stage = data.stages.find((s) => s.id === stageId);
  if (!stage) throw new Error(`Niveau inconnu : ${stageId}`);
  const names = stageUnitNames(data, stage, heroName, formation);
  const symbols = symbolsOf(data, names, heroName, formation, spells);
  const weather = WEATHER_SYMBOLS[stage.backgroundVariant ?? 0];
  if (weather) symbols.add(weather);
  return { symbols: [...symbols], background: stage.background || 'forest' };
}

/**
 * Ce qui sert à toutes les batailles, quel que soit le niveau : le héros, la formation, leurs
 * projectiles, magies et sorts, et les effets communs. Gardé en mémoire d'une bataille à l'autre.
 */
export function armyAssets(data: GameData, heroName: string, formation: string[], spells: string[]): string[] {
  return [...symbolsOf(data, new Set([heroName, ...formation]), heroName, formation, spells)];
}

function symbolsOf(data: GameData, names: Set<string>, heroName: string, formation: string[], spells: string[]): Set<string> {
  for (const sp of spells) if (SPELLS[sp]?.building) names.add(SPELLS[sp].building!);
  const symbols = new Set<string>([...Object.values(HIT_FX), ...HEALTH_BAR_SYMBOLS]);
  symbols.add('blood_explode_mc');
  const bloods = new Set<string>();
  for (const n of names) {
    let t: UnitType;
    try { t = unitTypeFrom(data, n); } catch { continue; }
    symbols.add(t.symbol);
    if (t.blood) bloods.add(t.blood);
    for (const p of bodyPartSymbols(t.nameId)) symbols.add(p);
    for (const shot of t.shots) symbols.add((AMMO[shot.ammo] ?? AMMO.ARROW).symbol);
    if (t.magic.length) {
      // une rune (objet p_fire, p_ice…) change l'élément de la magie d'une unité du joueur :
      // pour elles, toutes les magies élémentaires sont chargées
      const player = n === heroName || formation.includes(n);
      if (player) for (const m of Object.values(MAGIC)) symbols.add(m.symbol);
      else symbols.add((MAGIC[t.elemental] ?? MAGIC.dark).symbol);
    }
  }
  for (const sp of spells) if (SPELLS[sp]?.symbol) symbols.add(SPELLS[sp].symbol);
  // sang : seulement les couleurs présentes dans le niveau
  for (const b of BLOOD_SYMBOLS) if ([...bloods].some((c) => (c === 'red' ? !/_(purple|black)_/.test(b) : b.includes(`_${c}_`)))) symbols.add(b);
  return symbols;
}

export interface PlayerSlot {
  type: UnitType;
  kind: number;
  /** groupe = 10 + n° d'emplacement */
  group: number;
  flag: number;
  timer: number;
}

export type BattleResult = 'win' | 'lose' | null;

/**
 * Ordre du joueur, appliqué avant le pas de simulation n° step : drapeau du héros (slot -1) ou
 * d'un groupe (0..5), ou sort lancé au point x (payé cost mana s'il part). Avec la graine, la
 * liste des ordres suffit à rejouer la bataille à l'identique.
 */
export type BattleCommand =
  | { step: number; kind: 'flag'; slot: number; x: number }
  | { step: number; kind: 'spell'; name: string; x: number; cost: number };

export class StageBattle {
  readonly world: World;
  readonly stage: StageData;
  readonly length: number;
  readonly slots: PlayerSlot[] = [];
  readonly heroType: UnitType;
  hero = -1;
  heroFlag = START_FLAG;
  mana = 0;
  readonly manaMax = 100;
  time = 0;
  result: BattleResult = null;
  /** temps écoulé vers le prochain point de mana (s) */
  manaTimer = 0;
  private waves: { pool: string; level: number; delay: number; timer: number }[] = [];
  private portals = new Map<number, { spawn: string; level: number; group: number }>();
  private boss = new Set<number>();
  /** pas de simulation déjà faits depuis le début (reset) */
  steps = 0;
  /** ordres du joueur depuis le début, dans l'ordre (replay) */
  readonly commands: BattleCommand[] = [];

  constructor(
    readonly data: GameData,
    atlas: UnitAtlas,
    stageId: number,
    heroName: string,
    /** unités de la formation (6 emplacements max) */
    formation: string[],
    /** compétences apprises et objet porté de chaque unité du joueur (sauvegarde) */
    bonus: (name: string) => PlayerBonus | undefined = () => undefined,
    /** graine du hasard de la bataille (random.ts) : même graine et mêmes ordres → même bataille */
    readonly seed = newSeed(),
  ) {
    const stage = data.stages.find((s) => s.id === stageId);
    if (!stage) throw new Error(`Niveau inconnu : ${stageId}`);
    this.stage = stage;
    this.length = stage.length;

    // Tous les types nécessaires (+ bâtiments des sorts de construction s'ils ont été chargés)
    const names = stageUnitNames(data, stage, heroName, formation);
    for (const b of BUILDINGS) names.add(b);
    // noms inconnus ignorés (ex. « golem3 », cité dans une réserve mais sans définition
    // dans createEnemyUnitType : l'original ne fait alors rien apparaître non plus)
    const types = [...names].flatMap((n) => { try { return [unitTypeFrom(data, n)]; } catch { return []; } });
    // version du joueur (clé « +nom ») : PlayerUnit crée ses unités avec unlockAbilityPlayer
    for (const n of new Set([heroName, ...formation])) {
      try { types.push(unitTypeFrom(data, n, bonus(n) ?? { abilities: [], item: 0 })); } catch { /* inconnue */ }
    }
    const available = types.filter((t) => {
      if (atlas.units.has(t.symbol)) return true;
      if (!BUILDINGS.includes(t.id)) console.warn(`Unité non chargée, ignorée : ${t.id} (${t.symbol})`);
      return false;
    });
    this.world = new World(atlas, available);
    this.world.length = this.length;
    this.world.fx = new Effects(atlas, this.world);
    this.world.onBuild = (name, x) => this.build(name, x);
    this.heroType = available.find((t) => t.key === `+${heroName}`)!;
    formation.slice(0, 6).forEach((name, n) => {
      const type = available.find((t) => t.key === `+${name}`);
      if (type) this.slots.push({ type, kind: this.world.kindIndex.get(type.key)!, group: 10 + n, flag: START_FLAG, timer: 0 });
    });

    this.world.onDeath = (i) => {
      if (this.result) return;
      if (i === this.hero) this.result = 'lose';
      else if (this.boss.has(i)) {
        this.boss.delete(i);
        if (this.boss.size === 0) this.result = 'win';
      }
    };
    this.world.onStructureAction = (i) => this.portalAction(i);
    this.reset();
  }

  reset() {
    const w = this.world;
    random.seed(this.seed);
    w.clear();
    this.steps = 0;
    this.commands.length = 0;
    this.time = 0;
    this.result = null;
    this.mana = 0;
    this.manaTimer = 0;
    this.heroFlag = START_FLAG;
    this.boss.clear();
    this.portals.clear();
    this.hero = this.spawnKnown(this.heroType.key, 0, -100, { group: HERO_GROUP, post: START_FLAG, role: Role.Hero });
    w.heroIndex = this.hero;
    for (const s of this.slots) { s.flag = START_FLAG; s.timer = 0; }
    for (const u of this.stage.units) {
      const i = this.spawnKnown(u.unit, 1, u.x, { group: u.group, hp: u.hp, attack: u.attack, scale: u.scale, role: u.type === 'boss' ? Role.Boss : undefined });
      if (i >= 0 && u.type === 'boss') this.boss.add(i);
    }
    for (const p of this.stage.portals) {
      // les bâtiments sont un peu en retrait (getFloorY - 20 - random × 5)
      const i = this.spawnKnown(p.kind, 1, p.x, { group: p.group, hp: p.hp, y: -LANE_DEPTH - random.next() * 5 });
      if (i >= 0) this.portals.set(i, { spawn: p.spawn, level: p.level, group: p.group });
    }
    // EnemyWave.init : premier renfort après 1,5 × le délai
    this.waves = this.stage.waves.map((wv) => ({ ...wv, timer: wv.delay * 1.5 }));
  }

  private spawnKnown(name: string, team: number, x: number, opts: { group?: number; post?: number; hp?: number; attack?: number; scale?: number; role?: Role; y?: number } = {}) {
    const kind = this.world.kindIndex.get(name);
    if (kind === undefined) return -1;
    return this.world.spawn(kind, team, x, opts.y ?? -random.next() * LANE_DEPTH, opts);
  }

  /** Unité d'une réserve de vagues (ex. « peon » niveau 1 → hobbit, goblin2…), avec ses variantes. */
  private spawnFromPool(pool: string, level: number, x: number, group: number, post: number) {
    const list = this.data.wavePools[pool]?.[level];
    if (!list?.length) return;
    const pick = list[Math.floor(random.next() * list.length)];
    const v = this.data.enemyVariants[pick];
    this.spawnKnown(v?.unit ?? pick, 1, x, { group, post, hp: v?.hp, attack: v?.attack, scale: v?.scale });
  }

  /** ZBuildPortal.spamUnit */
  private portalAction(i: number) {
    const p = this.portals.get(i);
    if (!p || this.result) return;
    const w = this.world;
    const count = w.groupCount[p.group] - 1; // sans le portail lui-même
    if (count < PORTAL_MAX) {
      const x = w.x[i] - 50 + random.next() * 100;
      this.spawnFromPool(p.spawn, p.level, x, p.group, x);
    }
    if (count >= PORTAL_MAX * 0.5) w.commandGroup(1, p.group, 100);
  }

  /** Drapeau du héros (groupe -1) ou d'un emplacement d'unités (0..5). */
  setFlag(slot: number, x: number) {
    this.commands.push({ step: this.steps, kind: 'flag', slot, x });
    x = Math.max(0, Math.min(this.length, x));
    if (slot < 0) {
      this.heroFlag = x;
      this.world.commandGroup(0, HERO_GROUP, x);
    } else if (this.slots[slot]) {
      this.slots[slot].flag = x;
      this.world.commandGroup(0, this.slots[slot].group, x);
    }
  }

  /**
   * Lance un sort du joueur (SpellMgr.summonSpell) s'il reste assez de mana, et le paie ;
   * renvoie false s'il n'a pas pu être lancé.
   */
  castSpell(name: string, x: number, cost: number): boolean {
    this.commands.push({ step: this.steps, kind: 'spell', name, x, cost });
    if (this.result || !SPELLS[name] || this.mana < cost) return false;
    if (!this.world.fx.cast(name, Math.max(0, Math.min(this.length, x)))) return false;
    this.mana -= cost;
    return true;
  }

  /** Applique un ordre enregistré (replay). */
  apply(c: BattleCommand) {
    if (c.kind === 'flag') this.setFlag(c.slot, c.x);
    else this.castSpell(c.name, c.x, c.cost);
  }

  /**
   * Rejoue depuis le début jusqu'au pas n° steps, avec cette liste d'ordres (ceux d'une autre
   * bataille du même niveau, de la même graine). Le hasard global est rendu tel qu'il était.
   */
  replay(commands: readonly BattleCommand[], steps: number) {
    const saved = random.state;
    this.reset();
    let c = 0;
    while (this.steps < steps) {
      while (c < commands.length && commands[c].step <= this.steps) this.apply(commands[c++]);
      this.step();
    }
    while (c < commands.length && commands[c].step <= this.steps) this.apply(commands[c++]);
    random.state = saved;
  }

  /**
   * Empreinte de l'état de la simulation (unités, effets, mana, temps, hasard) : deux batailles
   * identiques ont la même, pas après pas. Liste de champs fixe, reprise telle quelle par la
   * version Rust (sim/src/stage.rs) : la changer ici, c'est la changer là-bas.
   */
  checksum(): number {
    const w = this.world, fx = w.fx, n = w.high, m = fx.count;
    return fingerprint([
      new Float64Array([this.steps, this.time, this.mana, this.manaTimer, random.state, n, m, w.aliveCount, w.kills[0], w.kills[1]]),
      ...[w.alive, w.team, w.kind, w.state, w.anim, w.group, w.role, w.dir, w.nextEvent, w.x, w.prevX, w.y, w.lift, w.prevLift, w.liftV,
        w.vx, w.hp, w.maxHp, w.atk, w.scale, w.speed, w.post, w.moveTo, w.actionTimer, w.animTime, w.tRage, w.tShield, w.tRegen,
        w.tRecover, w.tRegen2, w.tBurn, w.tPoison, w.tFreeze, w.tShock, w.burnDmg, w.poisonDmg].map((a) => a.subarray(0, n)),
      ...[fx.kind, fx.mode, fx.team, fx.owner, fx.x, fx.y, fx.prevX, fx.prevY, fx.vx, fx.vy, fx.rot, fx.scale, fx.flip, fx.frame,
        fx.life, fx.atk, fx.atkB, fx.fixed, fx.gore].map((a) => a.subarray(0, m)),
    ]);
  }

  /** Sort de construction : un bâtiment allié à la position x (4 au maximum). */
  private build(name: string, x: number): boolean {
    const w = this.world;
    // getTotalPlayerBuilding : compté à l'instant (plusieurs sorts peuvent partir dans le même pas)
    let n = 0;
    for (let i = 0; i < w.high; i++) if (w.alive[i] && w.team[i] === 0 && w.group[i] === BUILD_GROUP && w.state[i] !== State.Dead) n++;
    if (n >= MAX_BUILDINGS) return false;
    return this.spawnKnown(name, 0, x, { group: BUILD_GROUP, y: -LANE_DEPTH - random.next() * 5 }) >= 0;
  }

  heroHp() {
    return this.hero >= 0 ? this.world.hp[this.hero] / this.world.maxHp[this.hero] : 0;
  }

  bossHp() {
    let hp = 0, max = 0;
    for (const i of this.boss) { hp += this.world.hp[i]; max += this.world.maxHp[i]; }
    return max ? hp / max : 0;
  }

  step() {
    const w = this.world;
    this.steps++;
    if (!this.result) {
      this.time += DT;
      // Mana : +1 toutes les 24 images Flash, jusqu'à 100
      this.manaTimer += DT;
      while (this.manaTimer >= 24 / FLASH_FPS) {
        this.manaTimer -= 24 / FLASH_FPS;
        this.mana = Math.min(this.manaMax, this.mana + 1);
      }
      // Groupes du joueur : apparition hors écran à gauche, puis marche vers le drapeau
      for (const s of this.slots) {
        if (w.groupCount[s.group] >= s.type.pop) continue;
        s.timer -= DT;
        if (s.timer > 0) continue;
        s.timer = s.type.spawnDelay * 24 / FLASH_FPS;
        w.spawn(s.kind, 0, -100, -random.next() * LANE_DEPTH, { group: s.group, post: s.flag - 50 + random.next() * 100 });
      }
      // Vagues : renforts depuis la droite, qui marchent vers le joueur (x = 0)
      for (const wv of this.waves) {
        if (w.groupCount[WAVE_GROUP] >= WAVE_MAX) continue;
        wv.timer -= DT;
        if (wv.timer > 0) continue;
        wv.timer = wv.delay + random.next() * 50 / FLASH_FPS;
        this.spawnFromPool(wv.pool, wv.level, this.length + 100 + random.next() * 100, WAVE_GROUP, random.next() * 100 - 50);
      }
    }
    w.step();
    if (this.hero >= 0 && w.state[this.hero] === State.Dead && !this.result) this.result = 'lose';
  }
}
