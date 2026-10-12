// La simulation de bataille en Rust (sim/, compilée en WebAssembly : ew5_sim.wasm), branchée sur
// le jeu à la place de StageBattle.step : le module calcule chaque pas, puis son état est
// recopié dans la StageBattle (unités, effets, mana, résultat) que le dessin, l'interface et
// les outils (__replayCheck) lisent comme avant ; ses sons et textes passent par
// world.onSound / world.onText.
// Choix de la simulation : Rust par défaut ; `__useRust(false)` dans la console revient au
// TypeScript (choix retenu par le navigateur). Si le module ne se charge pas, TypeScript.
import wasmUrl from './ew5_sim.wasm?url';
import { random } from './random';
import { simSetup } from './simSetup';
import type { StageBattle } from './stage';

/** Ce que la boucle de bataille demande à la simulation. */
export interface SimEngine {
  step(): void;
  setFlag(slot: number, x: number): void;
  castSpell(name: string, x: number, cost: number): boolean;
  dispose(): void;
}

interface Exports {
  memory: WebAssembly.Memory;
  ew5_alloc(len: number): number;
  ew5_free(ptr: number, len: number): void;
  ew5_out_ptr(): number;
  ew5_out_len(): number;
  ew5_battle_new(ptr: number, len: number, seed: number): number;
  ew5_battle_drop(b: number): void;
  ew5_step(b: number): void;
  ew5_set_flag(b: number, slot: number, x: number): void;
  ew5_cast(b: number, ptr: number, len: number, x: number, cost: number): number;
  ew5_checksum(b: number): number;
  ew5_scalar(b: number, id: number): number;
  ew5_array(b: number, id: number): number;
  ew5_take_events(b: number): void;
}

type TypedArrayCtor = Uint8ArrayConstructor | Int8ArrayConstructor | Uint16ArrayConstructor | Int32ArrayConstructor | Float32ArrayConstructor;
/** Tableaux des unités, dans l'ordre des numéros de Battle::array_ptr (sim/src/battle.rs). */
const UNIT_ARRAYS: [string, TypedArrayCtor][] = [
  ['alive', Uint8Array], ['team', Uint8Array], ['kind', Uint8Array], ['state', Uint8Array], ['anim', Uint8Array], ['group', Uint8Array],
  ['role', Uint8Array], ['dir', Int8Array], ['nextEvent', Uint8Array], ['x', Float32Array], ['prevX', Float32Array], ['y', Float32Array],
  ['lift', Float32Array], ['prevLift', Float32Array], ['liftV', Float32Array], ['vx', Float32Array], ['hp', Float32Array], ['maxHp', Float32Array],
  ['atk', Float32Array], ['scale', Float32Array], ['speed', Float32Array], ['post', Float32Array], ['moveTo', Float32Array],
  ['actionTimer', Float32Array], ['animTime', Float32Array], ['tRage', Float32Array], ['tShield', Float32Array], ['tRegen', Float32Array],
  ['tRecover', Float32Array], ['tRegen2', Float32Array], ['tBurn', Float32Array], ['tPoison', Float32Array], ['tFreeze', Float32Array],
  ['tShock', Float32Array], ['burnDmg', Float32Array], ['poisonDmg', Float32Array], ['fresh', Uint8Array],
];
/** Tableaux des effets (numéros 100 et suivants). */
const FX_ARRAYS: [string, TypedArrayCtor][] = [
  ['kind', Uint16Array], ['mode', Uint8Array], ['team', Uint8Array], ['owner', Int32Array], ['x', Float32Array], ['y', Float32Array],
  ['prevX', Float32Array], ['prevY', Float32Array], ['vx', Float32Array], ['vy', Float32Array], ['rot', Float32Array], ['scale', Float32Array],
  ['flip', Int8Array], ['frame', Float32Array], ['life', Float32Array], ['atk', Float32Array], ['atkB', Float32Array], ['fixed', Uint8Array],
  ['gore', Uint8Array],
];
/** Numéros de Battle::scalar. */
const enum Scalar { Steps, Time, Mana, ManaTimer, Result, High, FxCount, AliveCount, Kills0, Kills1, SpawnVersion, RandomState, Hero }

const KEY = 'ew5-sim';
/** Simulation Rust choisie (par défaut) ou TypeScript. */
export function rustChosen(): boolean {
  try { return localStorage.getItem(KEY) !== 'ts'; } catch { return true; }
}
export function chooseRust(on: boolean) {
  try { localStorage.setItem(KEY, on ? 'rust' : 'ts'); } catch { /* stockage indisponible */ }
}

let loading: Promise<Exports | null> | null = null;
/** Charge le module une fois ; null s'il ne se charge pas (la bataille reste en TypeScript). */
export function loadRustSim(): Promise<Exports | null> {
  return (loading ??= WebAssembly.instantiateStreaming(fetch(wasmUrl), {})
    .then(({ instance }) => instance.exports as unknown as Exports)
    .catch((e) => { console.warn('Simulation Rust indisponible, simulation TypeScript', e); return null; }));
}

const encoder = new TextEncoder(), decoder = new TextDecoder();

/** La bataille calculée par le module Rust, recopiée dans `battle` après chaque pas. */
export class RustBattle implements SimEngine {
  private readonly b: number;

  constructor(private readonly x: Exports, private readonly battle: StageBattle) {
    const json = encoder.encode(JSON.stringify(simSetup(battle)));
    const p = x.ew5_alloc(json.length);
    new Uint8Array(x.memory.buffer, p, json.length).set(json);
    this.b = x.ew5_battle_new(p, json.length, battle.seed);
    x.ew5_free(p, json.length);
    if (!this.b) throw new Error(`Simulation Rust : ${this.out()}`);
    this.sync();
  }

  step() {
    this.x.ew5_step(this.b);
    this.sync();
    this.dispatch();
  }

  setFlag(slot: number, x: number) {
    this.battle.commands.push({ step: this.battle.steps, kind: 'flag', slot, x });
    this.x.ew5_set_flag(this.b, slot, x);
    this.sync();
  }

  castSpell(name: string, x: number, cost: number): boolean {
    this.battle.commands.push({ step: this.battle.steps, kind: 'spell', name, x, cost });
    const bytes = encoder.encode(name);
    const p = this.x.ew5_alloc(bytes.length);
    new Uint8Array(this.x.memory.buffer, p, bytes.length).set(bytes);
    const ok = this.x.ew5_cast(this.b, p, bytes.length, x, cost) === 1;
    this.x.ew5_free(p, bytes.length);
    this.sync();
    this.dispatch();
    return ok;
  }

  /** Empreinte calculée par le module (même liste de champs que StageBattle.checksum). */
  checksum() { return this.x.ew5_checksum(this.b) >>> 0; }

  dispose() { this.x.ew5_battle_drop(this.b); }

  private out() {
    return decoder.decode(new Uint8Array(this.x.memory.buffer, this.x.ew5_out_ptr(), this.x.ew5_out_len()));
  }

  /** Recopie l'état du module dans la StageBattle. */
  private sync() {
    const x = this.x, b = this.b, battle = this.battle, w = battle.world, fx = w.fx;
    const s = (id: Scalar) => x.ew5_scalar(b, id);
    const n = s(Scalar.High), m = s(Scalar.FxCount);
    w.reserve(n);
    fx.reserve(m);
    const buf = x.memory.buffer;
    const copy = (target: Record<string, unknown>, list: [string, TypedArrayCtor][], first: number, count: number) => {
      list.forEach(([name, C], k) => (target[name] as Uint8Array).set(new C(buf, x.ew5_array(b, first + k), count) as Uint8Array));
    };
    copy(w as unknown as Record<string, unknown>, UNIT_ARRAYS, 0, n);
    copy(fx as unknown as Record<string, unknown>, FX_ARRAYS, 100, m);
    w.groupCount.set(new Int32Array(buf, x.ew5_array(b, 200), w.groupCount.length));
    w.high = n;
    fx.count = m;
    w.aliveCount = s(Scalar.AliveCount);
    w.kills[0] = s(Scalar.Kills0);
    w.kills[1] = s(Scalar.Kills1);
    w.spawnVersion = s(Scalar.SpawnVersion);
    battle.hero = w.heroIndex = s(Scalar.Hero);
    battle.steps = s(Scalar.Steps);
    battle.time = s(Scalar.Time);
    battle.mana = s(Scalar.Mana);
    battle.manaTimer = s(Scalar.ManaTimer);
    battle.result = [null, 'win', 'lose'][s(Scalar.Result)] as StageBattle['result'];
    // le hasard du TypeScript suit celui du module : StageBattle.checksum donne la même empreinte
    random.state = s(Scalar.RandomState);
  }

  /** Sons et textes émis par le module. */
  private dispatch() {
    this.x.ew5_take_events(this.b);
    const events = JSON.parse(this.out()) as ([0, string, number, number] | [1, string, number, number, number])[];
    const w = this.battle.world;
    for (const e of events) {
      if (e[0] === 0) w.onSound(e[1], e[2], e[3]);
      else w.onText(e[1], e[2], e[3], e[4]);
    }
  }
}
