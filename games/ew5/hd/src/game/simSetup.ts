// Ce dont la simulation Rust (sim/) a besoin pour jouer une bataille, tiré d'une StageBattle
// déjà construite : types d'unités et leurs animations (durées, boîtes), effets, tables des
// projectiles, magies et sorts, et le niveau. Le TypeScript garde la lecture de game.json et
// des planches ; la version Rust ne reçoit que ce JSON, la graine et les ordres du joueur.
import { AMMO, BLOOD, bodyPartSymbols, HIT_FX, MAGIC, SPELLS } from './effects';
import { STAGE_RULES, type StageBattle } from './stage';

export function simSetup(b: StageBattle) {
  const w = b.world, fx = w.fx, stage = b.stage, data = b.data;
  // réserves de vagues et variantes d'ennemis du niveau
  const pools: Record<string, Record<string, string[]>> = {};
  const variants: Record<string, { unit: string; hp: number; attack: number; scale: number }> = {};
  for (const [pool, level] of [...stage.portals.map((p) => [p.spawn, p.level] as const), ...stage.waves.map((v) => [v.pool, v.level] as const)]) {
    const list = data.wavePools[pool]?.[level];
    if (!list) continue;
    (pools[pool] ??= {})[level] = list;
    for (const v of list) {
      const e = data.enemyVariants[v];
      if (e) variants[v] = { unit: e.unit, hp: e.hp, attack: e.attack, scale: e.scale };
    }
  }
  return {
    fps: w.fps,
    length: b.length,
    manaMax: b.manaMax,
    rules: STAGE_RULES,
    hero: b.heroType.key,
    slots: b.slots.map((s) => ({ kind: s.kind, group: s.group, pop: s.type.pop, spawnDelay: s.type.spawnDelay })),
    kinds: w.kinds.map((k) => {
      const t = k.type;
      return {
        key: t.key, nameId: t.nameId, hp: t.hp, attack: t.attack, attackType: t.attackType, speed: t.speed, cooldown: t.cooldown,
        resist: t.resist, elemental: t.elemental, guard: t.guard, structure: t.structure, canHit: t.canHit,
        reduceDamage: t.reduceDamage, regen: t.regen, attackBuilding: t.attackBuilding, blood: t.blood, size: t.size,
        bodyParts: bodyPartSymbols(t.nameId),
        anims: k.anims, body: k.data.body, reach: k.data.reach, attacks: k.attacks, ranged: k.ranged,
        events: k.events.map((e) => (e.type === 'hit' ? { time: e.time, type: e.type, hit: e.hit, box: e.box, fx: e.fx ?? null, sounds: e.sounds ?? null }
          : e.type === 'shot' ? { time: e.time, type: e.type, ammo: e.ammo, dy: e.dy, speed: e.speed, speedRand: e.speedRand, aimed: e.aimed }
          : e.type === 'sound' ? { time: e.time, type: e.type, name: e.name, volume: e.volume }
          : { time: e.time, type: e.type })),
      };
    }),
    fxKinds: fx.kinds.map((k) => ({ name: k.name, all: k.all, boom: k.boom ?? null, frames: k.data.frameCount.length, reach: k.data.reach, hitBoxes: k.data.hitBoxes })),
    ammo: AMMO,
    magic: MAGIC,
    spells: SPELLS,
    hitFx: HIT_FX,
    blood: BLOOD,
    stage: { units: stage.units, portals: stage.portals, waves: stage.waves },
    pools,
    variants,
  };
}
export type SimSetup = ReturnType<typeof simSetup>;
