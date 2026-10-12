// État partagé de l'interface : écran affiché, chargement, erreur, panneau de performance.
// Tous les écrans sont des composants Vue ; navigation.ts et battle.ts choisissent lesquels.
import { reactive } from 'vue';
import type { GameData } from '../game/gameData';
import type { Save } from '../game/save';
import { sceneScale } from './common/useScene';

/** Écran titre affiché et son action (null : autre écran). */
export type VueScreen = { name: 'cover'; onPlay: () => void };

/**
 * Ce dont les écrans Formation, Skills et Accessory (formation/) ont besoin : données du
 * jeu, sauvegarde, et ce qui reste géré par l'enchaînement des écrans (navigation.ts).
 * Gardé hors de l'état réactif : la sauvegarde et les données ne sont pas observées par Vue.
 */
export interface MenuContext {
  data: GameData;
  save: Save;
  /** fermeture : succès, sauvegarde, musique de la carte */
  closed: () => void;
}
/** Actions de la barre du bas de la carte du monde et des zones (WorldMapBar.vue), fournies par navigation.ts. */
export interface MapActions {
  formation: () => void; achievements: () => void; options: () => void; credits: () => void; quit: () => void;
  /** écran d'une zone : retour à la carte du monde (le bouton Back remplace Quit) */
  back?: () => void;
}
/** Niveau d'une zone sur la carte (WorldMapScreen.vue). */
export interface MapNode {
  /** nom du niveau dans l'écran de la zone d'origine (level1, extra2, trial1…) : sa place et son image */
  button: string;
  title: string;
  /** débloqué (affiché) et déjà gagné (« CLEAR ! ») */
  visible: boolean; cleared: boolean;
  /** clic : choix du niveau ; survol : le niveau commence à se charger */
  open: () => void; hover: () => void;
}
/** Carte du monde (area 0) ou écran d'une zone (1 à 4), fourni par navigation.ts. */
export interface MapView {
  area: number;
  /** zones débloquées (1 à 4) */
  areas: boolean[];
  /** niveaux de la zone */
  nodes: MapNode[];
  openArea: (area: number) => void;
  /** niveau bonus de la version HD : son drapeau sur la carte du monde */
  bonus: { title: string; open: () => void };
  /** barre du bas (WorldMapBar.vue) */
  bar: MapActions;
}
/** Ce dont l'écran du choix du héros (HeroScreen.vue) a besoin, fourni par navigation.ts. */
export interface HeroActions {
  save: Save;
  /** joue le thème du héros choisi */
  theme: (hero: number) => void;
  /** retour à l'écran titre */
  back: () => void;
  /** lance la partie du héros choisi (isNew : pas de sauvegarde, nouvelle partie) */
  start: (hero: number, isNew: boolean) => void;
}
/** Niveau proposé dans une zone (LevelDialog.vue), fourni par navigation.ts. */
export interface LevelInfo {
  /** titre, description (avec sa ligne « Difficulty: … ») et objectif de game.json */
  title: string; desc: string; target: string;
  /** niveau déjà gagné */
  cleared: boolean;
  /** boss du niveau : unité dont on montre le médaillon (0 : pas d'image) et son nom */
  boss: { id: number; name: string } | null;
  /** lance la bataille */
  start: () => void;
  close: () => void;
}
/** Hauteur de la barre de bataille (BattleBar.vue), en px de la scène 1920 × 824. */
export const BAR_H = 150;
/** Échelle de la barre de bataille : celle des autres écrans (scène 1920 × 824 dans la fenêtre). */
export const barScale = () => sceneScale(window.innerWidth, window.innerHeight);
/** Actions de la barre de bataille (BattleBar.vue), fournies par battle.ts. */
export interface BattleHudActions {
  /** choisit ou retire le héros (-1) ou un groupe (0 à 5) */
  toggle: (sel: number) => void;
  /** choisit ou retire le sort affiché n (0 à 3) */
  spell: (n: number) => void;
  allForward: () => void; allRetreat: () => void; selForward: () => void; selRetreat: () => void;
  menu: () => void;
}
/** Résultats d'une bataille (ResultDialog.vue), fournis par battle.ts. */
export interface ResultInfo {
  win: boolean;
  /** expérience du niveau terminé, et des ennemis vaincus */
  exp: number; bonus: number;
  /** unité débloquée (0 et '' : aucune) */
  unitId: number; unitName: string;
  /** accessoire gagné (0 et '' : aucun) */
  itemId: number; itemName: string;
  /** retour à la carte */
  close: () => void;
}
/** Actions du menu de bataille (BattleMenu.vue), fournies par battle.ts. */
export interface BattleMenuActions {
  resume: () => void;
  /** vitesse × 1, × 2 ou × 3 (ui.battleSpeed) */
  setSpeed: (n: number) => void;
  /** abandon : résultats comptés comme une défaite */
  giveUp: () => void;
}
export const menu = {
  /** menu de bataille ouvert (ui.battleMenu) */
  /** barre de bataille affichée (hud.active) */
  hud: null as BattleHudActions | null,
  battle: null as BattleMenuActions | null,
  /** résultats affichés (ui.result) */
  result: null as ResultInfo | null,
  hero: null as HeroActions | null,
  /** niveau proposé (ui.level) */
  level: null as LevelInfo | null,
  ctx: null as MenuContext | null,
  save: null as Save | null,
  /** applique les volumes de la sauvegarde au son (écran Options) */
  applyVolumes: () => {},
};

/** État de la barre de bataille (BattleBar.vue), tenu à jour par battle.ts. */
export const hud = reactive({
  active: false,
  heroId: 0, heroHp: 1, heroSelected: false, danger: false, anySelected: false,
  /** groupes d'unités : nombre en vie / maximum, délai de renfort (0 à 1) */
  slots: [] as { id: number; name: string; count: number; pop: number; spawn: number; selected: boolean }[],
  /** sorts de la dernière unité choisie */
  spells: [] as { id: number; name: string; cost: number; selected: boolean }[],
  mana: 0, manaMax: 1,
});

export const ui = reactive({
  screen: null as VueScreen | null,
  /** écran du choix du héros (Vue) affiché ; actions dans menu.hero */
  hero: false,
  /** écran de formation (Vue) ouvert par-dessus la carte ; contexte dans menu.ctx */
  formation: false,
  /** écran des succès (Vue) ouvert par-dessus la carte ; sauvegarde dans menu.save */
  achievements: false,
  /** écran des crédits (Vue) ouvert par-dessus la carte */
  credits: false,
  /** écran des options (Vue) ouvert par-dessus la carte ; sauvegarde dans menu.save */
  options: false,
  /** carte du monde ou zone affichée (WorldMapScreen.vue) */
  map: null as MapView | null,
  /** prologue ou fin d'un héros affiché (CutsceneScreen.vue) : prologue-1..3, ending-1..3 */
  cutscene: null as { name: string; close: () => void } | null,
  /** animation de fin de bataille (BattleEndBanner.vue) */
  battleEnd: null as 'victory' | 'defeat' | null,
  /** choix d'un niveau (Vue) ouvert par-dessus une zone ; niveau dans menu.level */
  level: false,
  /** menu de bataille (Vue) ouvert, bataille en pause ; actions dans menu.battle */
  battleMenu: false,
  /** résultats de la bataille (Vue) affichés ; contenu dans menu.result */
  result: false,
  /** vitesse de la bataille : 1, 2 ou 3 */
  battleSpeed: 1,
  /** rideau noir posé au changement d'écran, qui s'efface en fondu (App.vue) */
  curtain: false,
  loading: true,
  /** avancement du chargement d'un niveau (0 à 1) quand le joueur l'attend, sinon null */
  loadProgress: null as number | null,
  error: '',
  // Réglages
  smooth: true,
  autoQuality: true,
  showPerf: false,
  /** cache : planches d'unités gardées en mémoire, en Mo */
  perf: { fps: 0, refresh: 0, p95: 0, cpu: 0, sim: 0, units: 0, pieces: 0, scale: 1, cache: 0 },
});
