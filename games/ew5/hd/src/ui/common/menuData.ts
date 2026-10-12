// Données communes des écrans Formation, Skills et Accessory (version HD, en Vue) :
// portraits, fiche d'une unité, images des compétences et des objets.
import { totalStats, type AbilityRow, type GameData } from '../../game/gameData';
import type { Save } from '../../game/save';

export const UI = '/assets/ui';

/**
 * Nom de fichier de chaque héros et unité (son nom dans le jeu) : médaillon carré
 * ui/medallions/<nom>.avif et, quand il existe, grand portrait ui/portraits/<nom>.avif.
 */
const UNIT_FILES: Record<number, string> = {
  1: 'viegraf-the-red', 2: 'queen-etheriea', 3: 'skull-knight',
  10: 'little-hobbit', 11: 'dwarf-defender', 12: 'elf-hunter', 13: 'elderly-wizard', 14: 'amazon', 15: 'paladin',
  16: 'centaurion', 17: 'witch', 18: 'vampire-warrior', 19: 'anubis-spawn', 20: 'goblin', 21: 'succubus',
  22: 'troll', 23: 'gorilla', 24: 'hell-raider', 25: 'dwarf-engineer', 26: 'bomber', 27: 'taurus-oxen', 28: 'tank',
  50: 'lamia', 51: 'golem', 52: 'death', 53: 'white-tiger', 54: 'legendary-phoenix', 55: 'divine-angel',
  56: 'iron-fortress', 57: 'earth-dragon', 58: 'black-dragon', 59: 'inferno', 60: 'lord-of-hell',
  // unité ajoutée par la version HD : le démon du niveau 7 (imp_mc), jouable
  61: 'devil-goblin',
  // le boss de l'Extra 7 (angelevil_mc), jouable
  62: 'dark-angel',
};

/**
 * Médaillons (icon_unit de l'original) : pour chaque unité, le fond de sa famille puis son
 * portrait, deux images posées l'une sur l'autre. Les portraits retravaillés avec Adobe Firefly
 * sont pleins et couvrent le fond. Renvoie les adresses des deux images (fond, portrait).
 */
export function portraitOf(unitId: number): { bg: string; fg: string } | null {
  const name = UNIT_FILES[unitId];
  if (!name) return null;
  const bg = unitId < 10 ? 'hero' : unitId < 50 || unitId === 61 ? 'unit' : 'titan';
  return { bg: `${UI}/medallions/bg-${bg}.avif`, fg: `${UI}/medallions/${name}.avif` };
}

/**
 * Grands portraits en hauteur (9:16), retravaillés avec Adobe Firefly (sources dans
 * art/portraits/) : les trois héros et les unités déjà traitées ; null pour les autres, qui
 * n'ont encore que leur médaillon carré (portraitOf).
 */
const TALL = new Set([1, 2, 3, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62]);
export const tallPortraitOf = (unitId: number): string | null => (TALL.has(unitId) ? `${UI}/portraits/${UNIT_FILES[unitId]}.avif` : null);

/** Unités débloquables, dans l'ordre des 3 pages d'origine (WorldMapFormation.updateView). */
export const ROSTER = [
  10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
  22, 23, 24, 25, 26, 27, 28, 61,
  50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 62,
];
/** Les 3 pages de la réserve, comme dans l'original : 12, 8 et 12 unités. */
export const ROSTER_PAGES = [ROSTER.slice(0, 12), ROSTER.slice(12, 20), ROSTER.slice(20)];

/** Aspect de l'engrenage (une seule image, trois filtres) : normal, choisi, éteint. */
export type GearLook = 'normal' | 'selected' | 'off' | 'dim';

/** CharTotalStat.getResistanceStr */
export function resistStr(v: number) {
  return ({ 0: 'normal', 1: 'strong', 2: 'block', [-1]: 'weak', [-2]: 'vulnerable', [-3]: 'death' } as Record<number, string>)[v] ?? 'undefined';
}

export interface StatLine { k: string; v: string; x: string; delta?: string }

/** Fiche d'une unité (CharTotalStat + unlockAbilityPlayer) ; lignes vides si aucune unité. */
export function unitSheet(data: GameData, save: Save, unitId: number): { name: string; stats: StatLine[] } {
  const row = data.units.find((u) => u.id === unitId);
  const st = row ? totalStats(data, row, save.bonus(row.name_id)) : null;
  const res = (r: string) => (st ? resistStr(st.resist[r]) : '');
  return {
    name: row?.name_str ?? '',
    stats: [
      { k: 'Health', v: st ? String(st.health) : '', x: '' },
      { k: 'Power', v: st ? String(st.attack) : '', x: row?.attack_type ?? '' },
      { k: 'Pop. Size', v: st ? String(st.pop) : '', x: '' },
      { k: 'Resist Strike', v: '', x: res('strike') },
      { k: 'Resist Slash', v: '', x: res('slash') },
      { k: 'Resist Pierce', v: '', x: res('pierce') },
      { k: 'Resist Magic', v: '', x: res('magic') },
    ],
  };
}

/** Coût d'une compétence en expérience (WorldMapFormationSkill : rank × 15). */
export const skillCost = (ab: AbilityRow | undefined) => (ab?.rank ?? 0) * 15;

/**
 * WorldMapFormation.testSurplusExp : l'unité a-t-elle assez d'expérience pour apprendre
 * une compétence accessible (la première non apprise de chaque ligne de 3) ?
 */
export function surplusExp(data: GameData, save: Save, unitId: number): boolean {
  if (unitId <= 0) return false;
  const row = data.units.find((u) => u.id === unitId);
  if (!row) return false;
  const u = save.unit(unitId);
  for (let line = 0; line < 9; line += 3) {
    for (let k = line; k < line + 3; k++) {
      if ((u.abilities[k] ?? 0) > 0) continue;
      const name = row.abilities[k];
      if (!name) break;
      const ab = data.abilities.find((a) => a.name_id === name);
      if (u.exp >= skillCost(ab)) return true;
      break;
    }
  }
  return false;
}

// --- Images des compétences et des objets ----------------------------------------------

/**
 * Images des compétences, en deux couches posées l'une sur l'autre :
 *  - bg : le disque de couleur de la série, en SVG (ui/skills/bg-green.svg pour les passives,
 *    bg-orange.svg pour les sorts, bg-blue.svg pour les constructions) ;
 *  - fg : l'icône sur fond transparent. Les 30 passives à chiffres (Health, Attack, Damage, Defense,
 *    Max Pop : identifiants 1 à 25 et 46 à 50) sont redessinées en SVG (ui/skills/skill-<id>.svg) ;
 *    les autres gardent l'image HD du jeu, ui/skills/<nom>.avif (son name_id de game.json).
 */
const ABILITY_FILES: Record<number, string> = {
  26: 'p_strike', 27: 'p_slash', 28: 'p_pierce', 29: 'p_magic', 30: 'p_fire', 31: 'p_ice', 32: 'p_thunder', 33: 'p_dark', 34: 'p_poison',
  35: 'p_offensive', 36: 'p_defensive', 37: 'p_haste', 38: 'p_resist', 39: 'p_regen', 40: 'p_berserk', 41: 'p_guardian', 42: 'p_destroyer', 43: 'p_special',
  51: 's_firstaid', 52: 's_heal', 53: 's_heal2', 54: 's_heal3', 55: 's_heal4', 56: 's_heal5', 57: 's_rage', 58: 's_shield', 59: 's_regen', 60: 's_arrow',
  61: 's_fire', 62: 's_fire2', 63: 's_fire3', 64: 's_ice', 65: 's_ice2', 66: 's_thunder', 67: 's_tornado', 68: 's_poison', 69: 's_meteor', 70: 's_meteor2',
  71: 'b_towerarrow', 72: 'b_towerfire', 73: 'b_towerice', 74: 'b_towerthunder', 75: 'b_altar', 76: 'b_wall', 77: 'b_castle',
};
export function skillImage(abilityId: number): { bg: string; fg: string } | null {
  const id = abilityId;
  const bg = (color: string) => `${UI}/skills/bg-${color}.svg`;
  if ((id >= 1 && id <= 25) || (id >= 46 && id <= 50)) return { bg: bg('green'), fg: `${UI}/skills/skill-${id}.svg` };
  const name = ABILITY_FILES[id];
  if (!name) return null;
  return { bg: bg(id <= 43 ? 'green' : id <= 70 ? 'orange' : 'blue'), fg: `${UI}/skills/${name}.avif` };
}

/** Images gardées en mémoire par preloadMenuArt (sinon le navigateur peut les décharger). */
const kept: HTMLImageElement[] = [];
/**
 * Charge et décode à l'avance les médaillons et les grands portraits, pour qu'ils s'affichent
 * tout de suite dans la formation. Appelé une fois au démarrage ; une image après l'autre, pour
 * ne pas gêner le chargement de l'écran affiché.
 */
export async function preloadMenuArt() {
  if (kept.length) return;
  const urls = new Set<string>(['hero', 'unit', 'titan'].map((n) => `${UI}/medallions/bg-${n}.avif`));
  const ids = Object.keys(UNIT_FILES).map(Number);
  for (const id of ids) { const p = portraitOf(id); if (p) urls.add(p.fg); }
  for (const id of ids) { const t = tallPortraitOf(id); if (t) urls.add(t); }
  for (const url of urls) {
    const img = new Image();
    img.src = url;
    kept.push(img);
    await img.decode().catch(() => {});
  }
}

/**
 * Rangement des objets (identifiants 1..30) : une colonne par famille (épées, boucliers,
 * armures, anneaux : du cuivre au platine), les 5 runes sur deux colonnes, puis les spéciaux
 * en 3 × 3. Quatre rangées au plus, pour de grands engrenages où l'image se voit bien.
 */
export const ITEM_FAMILIES = [[[1, 2, 3, 4]], [[5, 6, 7, 8]], [[9, 10, 11, 12]], [[13, 14, 15], [16, 17]], [[18, 19, 20, 21]]];
export const ITEM_SPECIALS = [22, 23, 24, 25, 26, 27, 28, 29, 30];

/**
 * Images HD des objets : un fond commun (ui/items/background.svg) et l'image de l'objet,
 * ui/items/<nom>.avif (son nom dans le jeu), dans l'ordre des identifiants 1 à 30.
 */
const ITEM_FILES = [
  'copper-sword', 'silver-sword', 'gold-sword', 'platinum-sword',
  'copper-shield', 'silver-shield', 'gold-shield', 'platinum-shield',
  'copper-armor', 'silver-armor', 'gold-armor', 'platinum-armor',
  'fire-rune', 'ice-rune', 'thunder-rune', 'dark-rune', 'poison-rune',
  'ring-of-strike', 'ring-of-slash', 'ring-of-pierce', 'ring-of-magic',
  'hercules-grip', 'turtle-shield', 'flaming-chariot', 'omega-seal', 'phoenix-badge',
  'devils-pact', 'super-robo-suit', 'portable-mjolnir', 'artlogics-badge',
];
export const ITEM_BG = `${UI}/items/background.svg`;
export const itemImage = (id: number) => `${UI}/items/${ITEM_FILES[id - 1]}.avif`;
