// Sauvegarde, calquée sur DataManager.as (stockée dans le navigateur, localStorage).
// Comme l'original, un emplacement par héros (EW5_SAVE_01..03), choisi sur l'écran titre.
//   unités : par identifiant (CharBaseStat) → statut (0 verrouillée, 1 débloquée, 2 équipée),
//            expérience, objet, compétences 1..9 (identifiant de compétence débloquée, 0 sinon)
//   niveaux : nombre de victoires par niveau normal (12), extra (8) et épreuve (5)
import type { GameData } from './gameData';

// nom historique gardé tel quel : changer la clé ferait perdre les sauvegardes existantes
const KEY = (hero: number) => `ew5-remake-save-${hero}`;
/** ancienne sauvegarde unique (avant les emplacements par héros) */
const OLD_KEY = 'ew5-remake-save';
/** niveaux comptés dans la progression (getStageClear : 12 normaux, 8 extra, 5 épreuves) */
const STAGE_TOTAL = 25;

export interface UnitSave { stat: number; exp: number; item: number; abilities: number[] }

export interface SaveData {
  version: 1;
  heroId: number;
  units: Record<number, UnitSave>;
  /** unit_equip1..6_id */
  equip: number[];
  items: number[];
  stageNormal: number[];
  stageExtra: number[];
  stageTrial: number[];
  /** niveaux ajoutés par la version HD (ids à partir de 90) : victoires par id */
  stageBonus?: Record<number, number>;
  bgmVolume: number;
  seVolume: number;
  helpBattle: number;
  /** opt_show_blood, opt_show_health_bar (1 par défaut) */
  showBlood?: number;
  showHealthBar?: number;
  /** achiev_stat : 10 succès (0 non obtenu, 2 obtenu) */
  achiev?: number[];
  /** total_kill */
  totalKill?: number;
}

/** Succès (WorldMapAchievement) : nom, description, récompense. */
export const ACHIEVEMENTS = [
  { name: 'Perservering Warrior', desc: 'Beat half of normal stages', reward: 'Portable Mjolnir' },
  { name: 'Ruler of the Worlds', desc: 'Beat all normal stages', reward: 'Phoenix Badge' },
  { name: 'Complete Conquest', desc: 'Beat all extra stages', reward: 'Unlock Black Dragon' },
  { name: 'Glorious Achievement', desc: 'Beat all trial stages', reward: 'Unlock Lord Of Hell' },
  { name: 'The Doombringer', desc: 'Slay 5000 Units', reward: 'Unlock White Tiger' },
  { name: 'Living Deity', desc: 'Complete All Hero Upgrade', reward: 'Unlock Golem' },
  { name: 'Master of the Wilds', desc: 'Defeat Goblin Ranger', reward: 'Unlock Iron Fortress' },
  { name: 'The Ultimate Foe', desc: 'Defeat The End Of Hope', reward: 'Unlock Inferno' },
  { name: 'Inspiring Hero', desc: 'Unlock 20 Units', reward: ' Omega Seal' },
  { name: 'Absolute Tyrant', desc: 'Unlock All Units', reward: "Artlogic's Badge" },
];

const emptyUnit = (): UnitSave => ({ stat: 0, exp: 0, item: 0, abilities: [0, 0, 0, 0, 0, 0, 0, 0, 0] });

export class Save {
  data: SaveData;

  constructor(private game: GameData) {
    this.data = this.fresh(1);
    // reprise de l'ancienne sauvegarde unique dans l'emplacement de son héros
    try {
      const old = localStorage.getItem(OLD_KEY);
      if (old) {
        const d = JSON.parse(old) as SaveData;
        if (d?.version === 1 && !localStorage.getItem(KEY(d.heroId))) localStorage.setItem(KEY(d.heroId), old);
        localStorage.removeItem(OLD_KEY);
      }
    } catch { /* stockage indisponible */ }
  }

  private static read(hero: number): SaveData | null {
    try {
      const raw = localStorage.getItem(KEY(hero));
      const d = raw ? JSON.parse(raw) : null;
      return d?.version === 1 ? d : null;
    } catch {
      return null;
    }
  }

  write() {
    try { localStorage.setItem(KEY(this.data.heroId), JSON.stringify(this.data)); } catch { /* stockage indisponible */ }
  }

  /** loadData : charge l'emplacement du héros ; false (et partie vierge) s'il est vide. */
  load(heroId: number): boolean {
    const d = Save.read(heroId);
    this.data = d ?? this.fresh(heroId);
    return d !== null;
  }

  /** deleteData : efface l'emplacement du héros. */
  erase(heroId: number) {
    try { localStorage.removeItem(KEY(heroId)); } catch { /* stockage indisponible */ }
    if (this.data.heroId === heroId) this.data = this.fresh(heroId);
  }

  /** getStageClear : pourcentage des 25 niveaux gagnés au moins une fois. */
  progress(): number {
    const d = this.data;
    const n = [...d.stageNormal, ...d.stageExtra, ...d.stageTrial].filter((v) => v >= 1).length;
    return Math.floor((n * 100) / STAGE_TOTAL);
  }

  /** Progression de l'emplacement d'un héros, sans le charger ; null s'il est vide. */
  progressOf(heroId: number): number | null {
    const d = Save.read(heroId);
    if (!d) return null;
    const n = [...d.stageNormal, ...d.stageExtra, ...d.stageTrial].filter((v) => v >= 1).length;
    return Math.floor((n * 100) / STAGE_TOTAL);
  }

  /** CoverHeroSelect.startClick (nouvelle partie) : les deux unités de départ du héros. */
  equipStarting() {
    const starting: Record<number, [number, number]> = { 1: [10, 11], 2: [18, 16], 3: [20, 27] };
    const [a, b] = starting[this.data.heroId] ?? starting[1];
    this.data.equip[0] = a;
    this.data.equip[1] = b;
    this.unit(a).stat = 2;
    this.unit(b).stat = 2;
  }

  /** DataManager.resetGameData : chaque héros commence avec sa 1re compétence. */
  fresh(heroId: number): SaveData {
    const d: SaveData = {
      version: 1, heroId, units: {}, equip: [0, 0, 0, 0, 0, 0], items: new Array(30).fill(0),
      stageNormal: new Array(12).fill(0), stageExtra: new Array(8).fill(0), stageTrial: new Array(5).fill(0),
      bgmVolume: 1, seVolume: 3, helpBattle: 0,
    };
    for (const u of this.game.units) d.units[u.id] = emptyUnit();
    // unit_heroknight = "0,0,0,51,…", heroqueen 59, herodemon 51
    d.units[1].abilities[0] = 51;
    d.units[2].abilities[0] = 59;
    d.units[3].abilities[0] = 51;
    return d;
  }

  /**
   * Outil de développement : partie terminée à 100 %. Les 25 niveaux gagnés, les 10 succès,
   * les 30 unités débloquées, toutes les compétences apprises (unités et héros), et chaque objet
   * en 10 exemplaires. Les unités déjà équipées le restent.
   */
  completeAll() {
    const d = this.data;
    d.stageNormal.fill(1);
    d.stageExtra.fill(1);
    d.stageTrial.fill(1);
    d.achiev = new Array(10).fill(2);
    d.totalKill = Math.max(d.totalKill ?? 0, 5000);
    d.items = d.items.map(() => 11); // itemGetValue : n + 1 = n en réserve
    for (const row of this.game.units) {
      if (row.id !== d.heroId && (row.id < 10 || row.id > 60)) continue;
      const u = this.unit(row.id);
      if (row.id !== d.heroId && u.stat === 0) u.stat = 1;
      u.abilities = Array.from({ length: 9 }, (_, k) => this.game.abilities.find((a) => a.name_id === row.abilities[k])?.id ?? 0);
    }
    d.helpBattle = 1;
  }

  unit(id: number): UnitSave {
    return (this.data.units[id] ??= emptyUnit());
  }

  unitName(id: number) { return this.game.units.find((u) => u.id === id)?.name_id ?? ''; }
  unitId(name: string) { return this.game.units.find((u) => u.name_id === name)?.id ?? 0; }

  heroName() { return this.unitName(this.data.heroId); }

  /** Les 9 compétences apprises (identifiants) et l'objet porté : stats en bataille. */
  bonus(name: string) {
    const u = this.unit(this.unitId(name));
    return { abilities: u.abilities.slice(), item: u.item };
  }
  /** Unités équipées (formation), dans l'ordre des emplacements. */
  formation(): string[] { return this.data.equip.filter((id) => id > 0).map((id) => this.unitName(id)); }

  /** Sorts et constructions débloqués d'une unité (compétences s_* / b_* dont l'emplacement est acquis). */
  spellsOf(name: string): string[] {
    const row = this.game.units.find((u) => u.name_id === name);
    if (!row) return [];
    const save = this.unit(row.id);
    return row.abilities.filter((ab, k) => save.abilities[k] > 0 && /^[sb]_/.test(ab));
  }

  // --- Options et succès ------------------------------------------------------------
  get showBlood() { return (this.data.showBlood ?? 1) > 0; }
  set showBlood(v: boolean) { this.data.showBlood = v ? 1 : 0; }
  get showHealthBar() { return (this.data.showHealthBar ?? 1) > 0; }
  set showHealthBar(v: boolean) { this.data.showHealthBar = v ? 1 : 0; }
  get totalKill() { return this.data.totalKill ?? 0; }

  /** achievGetValue(n), n = 1..10 */
  achievement(n: number) { return this.data.achiev?.[n - 1] ?? 0; }

  /** getTotalUnitUnlock : unités débloquées hors héros (30 au total). */
  unitsUnlocked() {
    let n = 0;
    for (const u of this.game.units) if (u.id >= 10 && u.id <= 60 && this.unit(u.id).stat > 0) n++;
    return n;
  }

  /**
   * DataManager.achievementUpdate : débloque au plus UN succès par appel (le premier
   * rempli dans l'ordre), avec sa récompense. Renvoie son numéro, ou 0.
   */
  achievementUpdate(): number {
    const a = (this.data.achiev ??= new Array(10).fill(0));
    const giveItem = (id: number) => { this.data.items[id - 1] = 2; };
    const unlock = (id: number) => { if (this.unit(id).stat <= 0) this.unit(id).stat = 1; };
    const all = (arr: number[]) => arr.every((v) => v > 0);
    const hero = this.unit(this.data.heroId).abilities;
    // unité ajoutée par la version HD (hors succès) : le Devil Goblin, après avoir vaincu le niveau 7
    if (this.stageValue(7) > 0) unlock(61);
    if (this.stageValue(37) > 0) unlock(62); // Dark Angel, après l'Extra 7
    const rules: [boolean, () => void][] = [
      [this.stageValue(6) > 0, () => giveItem(29)],
      [this.stageValue(12) > 0, () => giveItem(26)],
      [all(this.data.stageExtra), () => unlock(58)],
      [all(this.data.stageTrial), () => unlock(60)],
      [this.totalKill >= 5000, () => unlock(53)],
      [hero.length >= 9 && all(hero.slice(0, 9)), () => unlock(51)],
      [this.stageValue(53) > 0, () => unlock(56)],
      [this.stageValue(55) > 0, () => unlock(59)],
      [this.unitsUnlocked() >= 20, () => giveItem(25)],
      [this.unitsUnlocked() >= 30, () => giveItem(30)],
    ];
    for (let k = 0; k < rules.length; k++) {
      if (rules[k][0] && a[k] <= 0) {
        a[k] = 2;
        rules[k][1]();
        return k + 1;
      }
    }
    return 0;
  }

  // --- Niveaux ---------------------------------------------------------------------
  /** stageGetValue : nombre de victoires (ids : 1..12 normaux, 31..38 extra, 51..55 épreuves). */
  stageValue(stageId: number): number {
    if (stageId >= 90) return this.data.stageBonus?.[stageId] ?? 0;
    if (stageId >= 51) return this.data.stageTrial[stageId - 51] ?? 0;
    if (stageId >= 31) return this.data.stageExtra[stageId - 31] ?? 0;
    return this.data.stageNormal[stageId - 1] ?? 0;
  }
  clearStage(stageId: number) {
    if (stageId >= 90) { const b = (this.data.stageBonus ??= {}); b[stageId] = (b[stageId] ?? 0) + 1; }
    else if (stageId >= 51) this.data.stageTrial[stageId - 51]++;
    else if (stageId >= 31) this.data.stageExtra[stageId - 31]++;
    else if (stageId >= 1) this.data.stageNormal[stageId - 1]++;
  }
  normalClear() { return this.data.stageNormal.filter((v) => v > 0).length; }
  extraClear() { return this.data.stageExtra.filter((v) => v > 0).length; }

  /**
   * Évalue une condition de déblocage de la carte, telle qu'extraite du code d'origine :
   *   stageGetValue("normal",1) >= 1 · getStageNormalClear() >= 12 · getStageExtraClear() >= 8
   */
  unlocked(cond: string | null): boolean {
    if (!cond) return true;
    return cond.split('&&').every((part) => {
      const m = /(stageGetValue\("(\w+)",(\d+)\)|getStageNormalClear\(\)|getStageExtraClear\(\))\s*(>=|>|==)\s*(\d+)/.exec(part);
      if (!m) return true;
      let v = 0;
      if (m[2]) v = this.stageValue(m[2] === 'normal' ? Number(m[3]) : m[2] === 'extra' ? 30 + Number(m[3]) : 50 + Number(m[3]));
      else if (m[1].startsWith('getStageNormal')) v = this.normalClear();
      else v = this.extraClear();
      const n = Number(m[5]);
      return m[4] === '>=' ? v >= n : m[4] === '>' ? v > n : v === n;
    });
  }

  /**
   * BattleResult : expérience au héros et aux unités équipées, unité / objet débloqués,
   * victoire comptée. Renvoie ce que l'écran des résultats affiche.
   */
  applyResult(stage: { id: number; expReward?: number; unitReward?: string; itemReward?: string }, win: boolean, kills: number) {
    let exp = win ? stage.expReward ?? 0 : 0;
    let bonus = Math.floor(kills * 0.3);
    if (!win) bonus = Math.floor(bonus * 0.5);
    let unitId = 0, unitName = '', itemId = 0, itemName = '';
    for (const id of [this.data.heroId, ...this.data.equip]) if (id > 0) this.unit(id).exp += exp + bonus;
    this.data.totalKill = Math.min(this.totalKill + kills, 9999999);
    if (win) {
      const reward = stage.unitReward ? this.unitId(stage.unitReward) : 0;
      if (reward && this.unit(reward).stat === 0) {
        this.unit(reward).stat = 1;
        unitId = reward;
        unitName = this.game.units.find((u) => u.id === reward)?.name_str ?? '';
      }
      const item = this.game.items.find((it) => it.name_id === stage.itemReward);
      if (item) {
        // itemGetValue : 0 jamais trouvé, sinon nombre en réserve + 1
        const k = item.id - 1;
        this.data.items[k] = Math.max(this.data.items[k] ?? 0, 1) + 1;
        itemId = item.id;
        itemName = item.name_str;
      }
      this.clearStage(stage.id);
    } else exp = 0;
    this.write();
    return { exp, bonus, unitId, unitName, itemId, itemName };
  }
}
