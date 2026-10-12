<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { audio } from 'flash-toolkit/runtime/audio';
import { InstancedRenderer } from 'flash-toolkit/runtime/renderer';
import { assetDirs } from 'flash-toolkit/runtime/unitData';
import { loadGameData } from './game/gameData';
import { Save } from './game/save';
import PerfPanel from './ui/battle/PerfPanel.vue';
import BattleBar from './ui/battle/BattleBar.vue';
import CoverScreen from './ui/cover/CoverScreen.vue';
import AchievementScreen from './ui/menus/AchievementScreen.vue';
import CreditsScreen from './ui/menus/CreditsScreen.vue';
import FormationScreen from './ui/formation/FormationScreen.vue';
import HeroScreen from './ui/hero/HeroScreen.vue';
import ResultDialog from './ui/battle/ResultDialog.vue';
import OptionsScreen from './ui/menus/OptionsScreen.vue';
import BattleMenu from './ui/battle/BattleMenu.vue';
import LevelDialog from './ui/map/LevelDialog.vue';
import LoadingBar from './ui/battle/LoadingBar.vue';
import WorldMapScreen from './ui/map/WorldMapScreen.vue';
import CutsceneScreen from './ui/cutscene/CutsceneScreen.vue';
import BattleEndBanner from './ui/battle/BattleEndBanner.vue';
import { loadRustSim } from './game/rustSim';
import { preloadMenuArt } from './ui/common/menuData';
import { startApp } from './ui/navigation';
import { hud, menu, ui } from './ui/store';

const canvas = ref<HTMLCanvasElement>();
const hudHost = ref<HTMLDivElement>();

/** PLAY : l'accueil a fini sur du noir ; le rideau reste le temps de construire le choix du héros, puis s'efface. */
function playFromCover() {
  ui.curtain = true;
  const onPlay = ui.screen?.onPlay;
  onPlay?.();
  // minuteur plutôt que requestAnimationFrame : il tourne aussi quand l'onglet n'est pas affiché
  setTimeout(() => { ui.curtain = false; }, 50);
}

onMounted(async () => {
  try {
    // dossiers des assets de la version HD (le moteur commun garde ses noms par défaut)
    audio.base = '/assets/audio';
    assetDirs.backgrounds = 'backgrounds';
    assetDirs.units = 'sprites';
    assetDirs.spriteIndex = true;
    const [data] = await Promise.all([loadGameData(), audio.init()]);
    const renderer = new InstancedRenderer(canvas.value!);
    // planches et décors en textures compressées BC7 (.ktx2) : la carte graphique doit les lire
    if (!renderer.supportsBc7) {
      throw new Error("Ce jeu a besoin de l'accélération graphique. Active-la dans les paramètres du navigateur (« Utiliser l'accélération graphique si disponible »), mets à jour le pilote de ta carte graphique, puis recharge la page.");
    }
    canvas.value!.style.display = 'none';
    const save = new Save(data);
    ui.loading = false;
    // médaillons et portraits de la formation, chargés en fond dès le démarrage
    void preloadMenuArt();
    // simulation de bataille en Rust (WebAssembly), chargée en fond
    void loadRustSim();
    startApp({ canvas: canvas.value!, renderer, hudHost: hudHost.value!, data, save });
  } catch (e) {
    console.error(e);
    ui.error = e instanceof Error ? e.message : String(e);
    ui.loading = false;
  }
});
</script>

<template>
  <canvas ref="canvas" class="game" />
  <div ref="hudHost" class="hud" />
  <BattleBar v-if="hud.active && menu.hud" :actions="menu.hud" />
  <BattleEndBanner v-if="ui.battleEnd" :kind="ui.battleEnd" />
  <WorldMapScreen v-if="ui.map" :view="ui.map" />
  <CoverScreen v-if="ui.screen?.name === 'cover'" @play="playFromCover" />
  <HeroScreen v-if="ui.hero && menu.hero" :actions="menu.hero" />
  <!-- formation, compétences, objets : par-dessus la carte ; masqués pendant l'aide d'origine -->
  <FormationScreen v-if="ui.formation && menu.ctx" :ctx="menu.ctx" />
  <LevelDialog v-if="ui.level && menu.level" :level="menu.level" />
  <BattleMenu v-if="ui.battleMenu && menu.battle" :actions="menu.battle" />
  <ResultDialog v-if="ui.result && menu.result" :result="menu.result" />
  <OptionsScreen v-if="ui.options && menu.save" :save="menu.save" :apply-volumes="menu.applyVolumes" @close="ui.options = false" />
  <CreditsScreen v-if="ui.credits" @close="ui.credits = false" />
  <AchievementScreen v-if="ui.achievements && menu.save" :save="menu.save" @close="ui.achievements = false" />
  <!-- prologue (par-dessus la carte) ou fin du héros (par-dessus la bataille, avant les résultats) -->
  <CutsceneScreen v-if="ui.cutscene" :key="ui.cutscene.name" :name="ui.cutscene.name" :close="ui.cutscene.close" />
  <!-- rideau noir : l'accueil finit sur du noir, le choix du héros apparaît en fondu -->
  <Transition name="curtain"><div v-if="ui.curtain" class="curtain" /></Transition>
  <PerfPanel v-if="ui.showPerf" />
  <!-- chargement : pas d'écran à part (l'original n'en a pas), on bloque juste les clics -->
  <div v-if="ui.loading" class="busy" />
  <LoadingBar v-if="ui.loadProgress !== null" :progress="ui.loadProgress" />
  <div v-if="ui.error" class="center-msg error">{{ ui.error }}</div>
</template>

<style scoped>
.game { position: fixed; inset: 0; width: 100vw; height: 100vh; display: block; touch-action: none; }
.hud { position: fixed; left: 0; top: 0; width: 0; height: 0; }
.center-msg {
  position: fixed; inset: 0; display: grid; place-items: center; pointer-events: none;
  font-size: 22px; color: var(--gold); text-shadow: 0 2px 4px #000;
}
.busy { position: fixed; inset: 0; z-index: 100; cursor: progress; }
.curtain { position: fixed; inset: 0; z-index: 90; background: #000; pointer-events: none; }
.curtain-leave-active { transition: opacity 0.6s ease-out; }
.curtain-leave-to { opacity: 0; }
@media (prefers-reduced-motion: reduce) {
  .curtain-leave-active { transition: none; }
}
.error { color: #ff8a7a; padding: 24px; text-align: center; }
</style>
