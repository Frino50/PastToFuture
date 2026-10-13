// Vérifie que la simulation de bataille est déterministe, sans navigateur ni rendu :
//   pnpm --filter ew5-hd check:sim
// La bataille tourne dans Node avec les vraies données (game.json) et une planche d'unités
// factice (mêmes durées d'animation et mêmes boîtes pour tous les symboles) : on ne teste pas
// l'équilibre du jeu, seulement que mêmes graine et ordres donnent la même bataille, pas à pas.
// Servira de référence pour comparer la version Rust.
import fs from 'node:fs';
import type { GameData } from '../src/game/gameData';
import { RustBattle } from '../src/game/rustSim';
import { simSetup } from '../src/game/simSetup';
import { fingerprint, Random } from '../src/game/random';
import { requiredAssets, StageBattle } from '../src/game/stage';
import { assetDirs, loadUnitAtlas } from 'flash-toolkit/runtime/unitData';

// game.json de la version HD (assets locaux) ; à défaut celui de la version fidèle
const file = ['public/assets/data/game.json', '../faithful/public/assets/data/game.json'].find((f) => fs.existsSync(f));
if (!file) throw new Error('game.json introuvable (public/assets/data/)');
const data = JSON.parse(fs.readFileSync(file, 'utf8')) as GameData;

const range = (start: number, length: number, loop = false) => ({ start, length, loop });
function fakeUnit(name: string) {
  const n = 60;
  return {
    name, frameStart: new Uint32Array(n), frameCount: new Uint16Array(n), inst: new Float32Array(0), packed: new Uint32Array(0),
    anims: { standby: range(0, 10, true), move: range(10, 10, true), attack: range(20, 12), hit: range(32, 6), dead: range(38, 10), all: range(0, 40), destroy: range(30, 10) },
    body: [-20, -80, 20, 0], reach: [-50, -60, 0, 0], hitBoxes: Array.from({ length: n }, (_, i) => (i % 5 === 0 ? [-60, -70, 10, 0] : null)),
  };
}
/** Toutes les unités « chargées » : chaque symbole demandé reçoit la planche factice. */
class FakeUnits extends Map<string, unknown> {
  get(k: string) { if (!super.has(k)) super.set(k, fakeUnit(k)); return super.get(k); }
  has() { return true; }
}
const atlas = { fps: 24, page: 0, layers: 0, sheets: [], compressedLayers: 0, rgbaPage: 0, units: new FakeUnits(), background: null, extras: [] } as never;

const STAGE = 3, HERO = 'heroknight', FORMATION = ['hobbit', 'dwarf', 'elf', 'wizard'], STEPS = 3000;
/** Partie jouée : ordres du joueur à des pas donnés. */
const SCRIPT: [number, (b: StageBattle) => void][] = [
  [30, (b) => b.setFlag(-1, 900)], [60, (b) => b.setFlag(0, 1200)], [300, (b) => b.setFlag(1, 1800)],
  [600, (b) => b.setFlag(-1, 400)], [1500, (b) => b.castSpell('s_meteor', 1500, 40)], [2400, (b) => b.castSpell('s_arrow', 1600, 20)],
];

function play(seed: number, blood = true) {
  const b = new StageBattle(data, atlas, STAGE, HERO, FORMATION, () => undefined, seed);
  b.world.fx.showBlood = blood;
  const sums: number[] = [];
  let k = 0;
  while (b.steps < STEPS) {
    while (k < SCRIPT.length && SCRIPT[k][0] === b.steps) SCRIPT[k++][1](b);
    b.step();
    if (b.steps % 100 === 0) sums.push(b.checksum());
  }
  return { b, sums };
}
const same = (x: number[], y: number[]) => x.length === y.length && x.every((v, i) => v === y[i]);

const a = play(1234);
const checks: [string, boolean][] = [
  ['même graine, mêmes ordres → même bataille', same(a.sums, play(1234).sums)],
  ['l\'option « sang » ne change pas la bataille', same(a.sums, play(1234, false).sums)],
  ['le journal des ordres rejoue la bataille', (() => {
    const r = new StageBattle(data, atlas, STAGE, HERO, FORMATION, () => undefined, 1234);
    r.replay(a.b.commands, a.b.steps);
    return r.checksum() === a.b.checksum();
  })()],
  ['une autre graine donne une autre bataille', !same(a.sums, play(99).sums)],
];
for (const [name, ok] of checks) console.log(`${ok ? 'ok  ' : 'ÉCHEC'} ${name}`);

console.log(`(${STEPS} pas, ${a.b.commands.length} ordres, dernière empreinte ${a.sums[a.sums.length - 1]})`);

// Batailles de référence pour la version Rust (sim/tests/reference.rs) : données, graine,
// ordres et empreinte tous les 100 pas. Plusieurs niveaux, héros et formations (corps à
// corps, tireurs, mages, bombes), et des ordres tirés au hasard (graine fixe) : drapeaux, et
// tous les sorts, sans coût en mana pour qu'ils partent.
const SPELL_NAMES = ['s_firstaid', 's_heal', 's_heal3', 's_rage', 's_shield', 's_regen', 's_arrow', 's_fire', 's_fire2', 's_fire3', 's_ice', 's_ice2',
  's_thunder', 's_tornado', 's_poison', 's_meteor', 's_meteor2', 'b_towerarrow', 'b_towerfire', 'b_towerice', 'b_towerthunder', 'b_altar', 'b_wall'];
const SCENARIOS: [number, string, string[]][] = [
  [STAGE, HERO, FORMATION],
  [7, 'heroqueen', ['elf', 'wizard', 'witch', 'dwarfenginer', 'bomber', 'centaurion']],
  [12, 'herodemon', ['valkyrie', 'cavalry', 'vampire', 'anubis', 'succubus', 'tank']],
  [33, 'heroknight', ['troll', 'gorila', 'beastrider', 'taurus', 'lamia', 'golem']],
  [55, 'heroqueen', ['lich', 'phoenix', 'angel', 'dragon', 'devil', 'gaia']],
];
/**
 * Empreinte des sons et textes émis (onSound, onText) : type, texte, puis les nombres en
 * flottants 64 bits, comme sim/tests/reference.rs.
 */
class EventLog {
  private bytes: number[] = [];
  sound(name: string, volume: number, x: number) { this.push(0, name, [volume, x]); }
  text(text: string, style: number, x: number, y: number) { this.push(1, text, [style, x, y]); }
  private push(type: number, s: string, nums: number[]) {
    this.bytes.push(type, ...new TextEncoder().encode(s), 0, ...new Uint8Array(new Float64Array(nums).buffer));
  }
  /** empreinte de ce qui a été émis depuis le dernier appel */
  take() { const h = fingerprint([new Uint8Array(this.bytes)]); this.bytes = []; return h; }
}

const references = SCENARIOS.map(([stage, hero, formation], n) => {
  const b = new StageBattle(data, atlas, stage, hero, formation, () => undefined, 1000 + n);
  const log = new EventLog();
  b.world.onSound = (name, volume, x) => log.sound(name, volume, x);
  b.world.onText = (text, style, x, y) => log.text(text, style, x, y);
  const orders = new Random(77 + n);
  const steps = 6000, sums: number[] = [], eventSums: number[] = [];
  while (b.steps < steps) {
    if (b.steps % 45 === 0) {
      const x = orders.next() * b.length;
      if (orders.next() < 0.6) b.setFlag(Math.floor(orders.next() * 7) - 1, x);
      else b.castSpell(SPELL_NAMES[Math.floor(orders.next() * SPELL_NAMES.length)], x, 0);
    }
    b.step();
    if (b.steps % 100 === 0) { sums.push(b.checksum()); eventSums.push(log.take()); }
  }
  console.log(`référence ${n + 1} : niveau ${stage}, ${hero}, ${b.world.kills[0]} + ${b.world.kills[1]} morts, ${b.world.fx.count} effets, résultat ${b.result}`);
  return { setup: simSetup(b), seed: b.seed, steps, commands: b.commands, checksums: sums, events: eventSums };
});
fs.writeFileSync('references/reference.json', JSON.stringify(references));
console.log('références pour Rust : references/reference.json');
// La version WebAssembly (sim/, ew5_sim.wasm) branchée comme dans le jeu (RustBattle) : même
// bataille, pas après pas, que le TypeScript seul, sons et textes compris.
{
  const wasm = await WebAssembly.instantiate(fs.readFileSync('src/game/ew5_sim.wasm'), {});
  const exports = wasm.instance.exports as unknown as ConstructorParameters<typeof RustBattle>[0];
  const [stage, hero, formation] = SCENARIOS[2];
  const run = (rust: boolean) => {
    const b = new StageBattle(data, atlas, stage, hero, formation, () => undefined, 4321);
    const log = new EventLog();
    b.world.onSound = (name, volume, x) => log.sound(name, volume, x);
    b.world.onText = (text, style, x, y) => log.text(text, style, x, y);
    const engine = rust ? new RustBattle(exports, b) : { step: () => b.step(), setFlag: b.setFlag.bind(b), castSpell: b.castSpell.bind(b), dispose: () => {} };
    const orders = new Random(5), sums: number[] = [];
    while (b.steps < 3000) {
      if (b.steps % 45 === 0) {
        const x = orders.next() * b.length;
        if (orders.next() < 0.6) engine.setFlag(Math.floor(orders.next() * 7) - 1, x);
        else engine.castSpell(SPELL_NAMES[Math.floor(orders.next() * SPELL_NAMES.length)], x, 0);
      }
      engine.step();
      sums.push(b.checksum(), log.take());
    }
    engine.dispose();
    return sums;
  };
  const t0 = performance.now(); const ts = run(false); const t1 = performance.now(); const rs = run(true); const t2 = performance.now();
  const ok = same(ts, rs);
  checks.push(['la version WebAssembly donne la même bataille, pas après pas', ok]);
  console.log(`${ok ? 'ok  ' : 'ÉCHEC'} la version WebAssembly donne la même bataille, pas après pas (TypeScript ${(t1 - t0).toFixed(0)} ms, WebAssembly ${(t2 - t1).toFixed(0)} ms pour 3000 pas)`);
}

// Avec les vraies planches (public/assets) : données de batailles préparées par le TypeScript,
// que la version Rust doit retrouver champ par champ (app/tests/setup.rs), et batailles de
// référence aux vraies animations (sim/tests/reference.rs).
if (fs.existsSync('public/assets/sprites/index.json')) {
  globalThis.fetch = (async (url: string) => {
    const path = `public${url}`;
    return fs.existsSync(path) ? new Response(fs.readFileSync(path)) : new Response(null, { status: 404 });
  }) as typeof fetch;
  assetDirs.units = 'sprites';
  assetDirs.backgrounds = 'backgrounds';
  assetDirs.spriteIndex = true;
  const id = (name: string) => data.abilities.find((a) => a.name_id === name)?.id ?? 0;
  const REAL: { stage: number; hero: string; formation: string[]; spells: string[]; bonus: Record<string, { abilities: number[]; item: number }> }[] = [
    { stage: 1, hero: 'heroknight', formation: ['hobbit', 'dwarf'], spells: ['s_firstaid', 's_shield', 'b_wall'],
      bonus: { heroknight: { abilities: [id('p_hp250'), id('p_atk20'), id('p_pierce')], item: 3 } } },
    { stage: 7, hero: 'heroqueen', formation: ['elf', 'wizard', 'witch', 'dwarfenginer'], spells: ['s_regen', 's_heal', 'b_altar', 's_fire2'],
      bonus: { elf: { abilities: [id('p_hp500')], item: 6 } } },
    { stage: 12, hero: 'herodemon', formation: ['valkyrie', 'cavalry', 'vampire', 'anubis', 'succubus', 'tank'], spells: ['s_rage', 's_meteor', 's_tornado'], bonus: {} },
    { stage: 33, hero: 'heroknight', formation: ['troll', 'gorila', 'bomber', 'taurus'], spells: ['s_thunder', 's_ice2', 's_arrow', 'b_towerarrow'], bonus: {} },
    { stage: 90, hero: 'heroqueen', formation: ['centaurion', 'goblin', 'beastrider'], spells: ['s_poison', 's_fire3'], bonus: {} },
  ];
  const setups = [], realRefs = [];
  for (const [n, r] of REAL.entries()) {
    const need = requiredAssets(data, r.stage, r.hero, r.formation, r.spells);
    const realAtlas = await loadUnitAtlas('/assets', need.symbols, need.background, [], 4096);
    const make = () => new StageBattle(data, realAtlas, r.stage, r.hero, r.formation, (u) => r.bonus[u], 7000 + n);
    setups.push({ ...r, symbols: need.symbols, background: need.background, setup: simSetup(make()) });
    const b = make();
    const log = new EventLog();
    b.world.onSound = (name, volume, x) => log.sound(name, volume, x);
    b.world.onText = (text, style, x, y) => log.text(text, style, x, y);
    const orders = new Random(300 + n), sums: number[] = [], eventSums: number[] = [];
    while (b.steps < 6000) {
      if (b.steps % 60 === 0) {
        const x = orders.next() * b.length;
        if (orders.next() < 0.7) b.setFlag(Math.floor(orders.next() * 7) - 1, x);
        else b.castSpell(r.spells[Math.floor(orders.next() * r.spells.length)], x, 0);
      }
      b.step();
      if (b.steps % 100 === 0) { sums.push(b.checksum()); eventSums.push(log.take()); }
    }
    console.log(`vraies planches ${n + 1} : niveau ${r.stage}, ${r.hero}, ${b.world.kills[0]} + ${b.world.kills[1]} morts, résultat ${b.result}`);
    realRefs.push({ setup: simSetup(b), seed: b.seed, steps: 6000, commands: b.commands, checksums: sums, events: eventSums });
  }
  fs.writeFileSync('references/setups-real.json', JSON.stringify(setups));
  fs.writeFileSync('references/reference-real.json', JSON.stringify(realRefs));
  console.log('vraies planches : references/setups-real.json, references/reference-real.json');
}

if (checks.some(([, ok]) => !ok)) process.exit(1);
