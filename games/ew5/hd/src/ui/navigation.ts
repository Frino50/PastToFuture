// Enchaînement des écrans, comme le jeu d'origine :
//   écran titre (Cover.as) → choix du héros (CoverHeroSelect.as) → [prologue] →
//   carte du monde (WorldMap.as) → zone (WorldMapArea1..4.as) → confirmation
//   (WorldMapAreaConfirm.as) → bataille → résultats → carte du monde.
//   Tous les écrans sont des composants Vue (dossiers de ui/), choisis ici par l'état de store.ts.
import { audio } from 'flash-toolkit/runtime/audio';
import { startBattle, type AppContext, preloadBattle, warmArmy } from '../game/battle';
import type { Save } from '../game/save';
import { menu, ui, type MapActions } from './store';

/** Thème musical de chaque héros (SoundManager.playBgmHeroTheme1..3). */
const heroTheme = (hero: number) => `bgm_hero_theme_${hero}`;


/** Niveau ajouté par la version HD (id 90, game.json) : forêt en pixel art à calques. */
const BONUS = {
  stage: 90,
  title: 'Bonus - The Twilight Forest',
  desc: 'A forest that appears on no map of the Realms, where dusk never ends. Something still guards its paths. \nDifficulty: Medium',
  target: 'Defeat the guardian of the forest',
};

export function startApp(ctx: AppContext) {
  const { save, data } = ctx;

  /** Ferme tous les écrans (avant d'en ouvrir un autre). */
  function clearScreens() {
    ui.screen = null;
    ui.hero = false;
    ui.map = null;
    ui.cutscene = null;
    ui.level = false;
    ui.formation = ui.achievements = ui.credits = ui.options = false;
  }

  /** Prologue ou fin d'un héros (CutsceneScreen.vue) : prologue-1..3, ending-1..3. */
  function cutscene(name: string) {
    ui.cutscene = { name, close: () => { ui.cutscene = null; } };
  }

  // --- Écran titre et choix du héros ------------------------------------------------

  function showCover() {
    ctx.canvas.style.display = 'none';
    audio.playBgm('bgm_cover');
    // écran Vue 21:9 (CoverScreen.vue)
    clearScreens();
    ui.screen = { name: 'cover', onPlay: showHeroSelect };
  }

  /** Choix du héros : écran Vue 21:9 (hero/HeroScreen.vue). */
  function showHeroSelect() {
    clearScreens();
    menu.hero = {
      save,
      theme: (hero) => audio.playBgm(heroTheme(hero)),
      back: showCover,
      // l'emplacement du héros est déjà chargé (clic sur sa carte)
      start: (hero, isNew) => {
        if (isNew) {
          save.equipStarting();
          save.write();
        }
        applyVolumes();
        showWorldMap();
        if (isNew) cutscene(`prologue-${hero}`);
      },
    };
    ui.hero = true;
  }

  // --- Carte du monde -----------------------------------------------------------------

  /** Quit : retour direct à l'écran titre (la confirmation de l'original, WorldMap.quitClick, est retirée). */
  function quitGame() {
    showCover();
  }

  /** GameFramework.achievementCheck : au plus un succès débloqué par appel (sans message : la version HD n'a pas de fenêtres surgissantes). */
  function achievementCheck() {
    if (save.achievementUpdate() > 0) save.write();
  }

  // --- Succès, options, crédits (WorldMapAchievement / Option / Credit.as) ------------

  /** Succès : écran Vue 21:9 (menus/AchievementScreen.vue). */
  function showAchievements() {
    menu.save = save;
    ui.achievements = true;
  }

  /** Options : écran Vue 21:9 (menus/OptionsScreen.vue). */
  function showOptions() {
    menu.save = save;
    menu.applyVolumes = applyVolumes;
    ui.options = true;
  }

  /** Crédits : écran Vue 21:9 (menus/CreditsScreen.vue). */
  function showCredits() {
    ui.credits = true;
  }

  /** Barre du bas de la carte et des zones (WorldMapBar.vue) ; back : retour à la carte depuis une zone. */
  const barActions = (back?: () => void): MapActions => ({
    formation: showFormation, achievements: showAchievements, options: showOptions, credits: showCredits, quit: quitGame, back,
  });

  /** WorldMap.init : zones 2, 3, 4 débloquées après les niveaux 3, 6, 9. */
  const unlockedAreas = () => [true, save.stageValue(3) >= 1, save.stageValue(6) >= 1, save.stageValue(9) >= 1];

  /** Carte du monde (WorldMapScreen.vue) : drapeaux des zones débloquées et du niveau bonus. */
  function showWorldMap() {
    ctx.canvas.style.display = 'none';
    audio.playBgm('bgm_worldmap');
    clearScreens();
    // l'armée du joueur sert à toutes les batailles : chargée dès la carte, gardée en mémoire
    warmArmy(ctx, setupOf(0));
    achievementCheck();
    ui.map = {
      area: 0,
      areas: unlockedAreas(),
      nodes: [],
      openArea: showArea,
      // niveau ajouté par la version HD : son propre drapeau, qui ouvre directement le niveau
      bonus: { title: BONUS.title, open: () => confirm(BONUS.stage, BONUS.title, BONUS.desc, BONUS.target) },
      bar: barActions(),
    };
  }

  /** Écran d'une zone : ses niveaux débloqués, « CLEAR ! » sous ceux déjà gagnés. */
  function showArea(a: number) {
    clearScreens();
    const nodes = data.worldMap.find((m) => m.area === a)?.nodes ?? [];
    ui.map = {
      area: a,
      areas: unlockedAreas(),
      nodes: nodes.map((n) => ({
        button: n.button,
        title: n.title,
        visible: save.unlocked(n.unlock),
        cleared: save.stageValue(n.stage) >= 1,
        open: () => confirm(n.stage, n.title, n.desc, n.target),
        // le niveau commence à se charger dès que la souris passe sur son point
        hover: () => preloadBattle(ctx, setupOf(n.stage)),
      })),
      openArea: showArea,
      bonus: { title: BONUS.title, open: () => confirm(BONUS.stage, BONUS.title, BONUS.desc, BONUS.target) },
      bar: barActions(showWorldMap),
    };
    // et sans attendre : le premier niveau de la zone pas encore gagné, le plus probable
    const next = nodes.find((n) => save.unlocked(n.unlock) && save.stageValue(n.stage) < 1);
    if (next) preloadBattle(ctx, setupOf(next.stage));
  }

  /** Boss d'un niveau (première unité « boss » de game.json) ; une variante ennemie montre le médaillon de son unité de base. */
  function bossOf(stage: number) {
    const boss = data.stages.find((s) => s.id === stage)?.units.find((u) => u.type === 'boss');
    if (!boss) return null;
    // même sprite qu'une unité jouable (l'« imp » du niveau 7 est le Devil Goblin), sinon son unité de base
    const sym = data.unitSymbols[boss.unit];
    const unit = data.units.find((u) => u.name_id === boss.unit)
      ?? data.units.find((u) => sym && u.name_id !== sym.base && data.unitSymbols[u.name_id]?.symbol === sym.symbol)
      ?? data.units.find((u) => u.name_id === sym?.base);
    return unit ? { id: unit.id, name: unit.name_str } : null;
  }

  /** WorldMapAreaConfirm : titre, description, objectif, puis Back ou Start (LevelDialog.vue). */
  function confirm(stage: number, title: string, desc: string, target: string) {
    menu.level = {
      title, desc, target,
      cleared: save.stageValue(stage) >= 1,
      boss: bossOf(stage),
      close: () => { ui.level = false; },
      start: () => { ui.level = false; void launch(stage); },
    };
    ui.level = true;
    // le niveau se charge pendant que le joueur lit : la bataille démarre dès Start
    preloadBattle(ctx, setupOf(stage));
  }

  /** Héros, formation, sorts et bonus de la sauvegarde pour une bataille. */
  function setupOf(stage: number) {
    const hero = save.heroName();
    const formation = save.formation();
    const spells: Record<string, string[]> = {};
    const bonus: Record<string, ReturnType<Save['bonus']>> = {};
    for (const u of [hero, ...formation]) {
      spells[u] = save.spellsOf(u);
      bonus[u] = save.bonus(u);
    }
    return { stage, hero, formation, spells, bonus };
  }
  async function launch(stage: number) {
    // Comme l'original (pas d'écran de chargement) : la carte reste affichée pendant le
    // chargement du niveau, puis la bataille la remplace d'un coup.
    try {
      await startBattle(ctx, setupOf(stage), showWorldMap);
    } catch (e) {
      console.error(e);
      ui.error = e instanceof Error ? e.message : String(e);
      ui.loading = false;
    }
    ui.map = null;
  }

  // --- Formation, compétences, objets (WorldMapFormation*.as) --------------------------
  // Écrans Vue 21:9 (formation/) : FormationScreen.vue ouvre SkillsScreen.vue et
  // AccessoryScreen.vue pour l'unité choisie.

  function showFormation() {
    audio.playBgm(heroTheme(save.data.heroId));
    menu.ctx = {
      data, save,
      closed: () => {
        ui.formation = false;
        menu.ctx = null;
        achievementCheck();
        save.write(); // requestSave
        audio.playBgm('bgm_worldmap');
        // la formation a pu changer : la nouvelle armée est chargée et gardée en mémoire
        warmArmy(ctx, setupOf(0));
      },
    };
    ui.formation = true;
  }

  function applyVolumes() {
    // Réglages d'origine du volume (DataManager : bgm_volume 1, se_volume 3)
    audio.bgmLevel = save.data.bgmVolume;
    audio.sfxLevel = save.data.seVolume;
    audio.applyLevels();
  }

  // Outils de développement : lancer une bataille, aller à un écran, sauvegarde
  if (import.meta.env.DEV) Object.assign(window, {
    __save: save,
    // partie terminée à 100 % pour les 3 héros (niveaux, succès, unités, compétences, objets),
    // enregistrée, puis la page est rechargée
    __finishGame: () => {
      for (const hero of [1, 2, 3]) {
        if (!save.load(hero)) save.equipStarting();
        save.completeAll();
        save.write();
      }
      location.reload();
    },
    __launch: launch,
    __map: showWorldMap,
    __cover: showCover,
    __formation: showFormation,
    __options: showOptions,
    __achievements: showAchievements,
    __credits: showCredits,
    __area: showArea,
    __cutscene: cutscene,
  });

  applyVolumes();
  showCover();
}
