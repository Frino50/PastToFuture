<script setup lang="ts">
// Toutes les briques d'interface, à des places fixes de la scène 1920 × 824 (voir main.ts).
// La même disposition est dessinée par la version Rust (app/tests/bricks.rs).
import BattleEndBanner from '../../src/ui/battle/BattleEndBanner.vue';
import Board from '../../src/ui/common/Board.vue';
import Gear from '../../src/ui/common/Gear.vue';
import GearFrame from '../../src/ui/common/GearFrame.vue';
import Heading from '../../src/ui/common/Heading.vue';
import Medallion from '../../src/ui/common/Medallion.vue';
import MenuButton from '../../src/ui/common/MenuButton.vue';
import MenuScreen from '../../src/ui/common/MenuScreen.vue';
import Panel from '../../src/ui/common/Panel.vue';
import ProgressBar from '../../src/ui/common/ProgressBar.vue';
import { portraitOf, skillImage } from '../../src/ui/common/menuData';

/** ?banner=victory ou ?banner=defeat : l'animation de fin de bataille par-dessus */
const banner = new URLSearchParams(location.search).get('banner') as 'victory' | 'defeat' | null;
const hero = portraitOf(1)!;
const skill = skillImage(58)!;
// place (et taille, si donnée) d'une brique ; sans taille, la brique garde la sienne
const at = (x: number, y: number, w?: number, h?: number) => ({
  position: 'absolute' as const, left: `${x}px`, top: `${y}px`,
  ...(w === undefined ? {} : { width: `${w}px` }), ...(h === undefined ? {} : { height: `${h}px` }),
});
</script>

<template>
  <MenuScreen title="Bricks" :bar-width="1100">
    <Panel :style="{ ...at(30, 30, 560, 300), padding: '26px 30px' }">
      <Heading kicker="Haven hero" title="Viegraf the Red" rule="left" :size="46" />
      <p style="margin: 14px 0 0; font-size: 21px">Swift-moving commander on the battlefield.</p>
    </Panel>
    <Board :style="{ ...at(640, 40, 300, 110), padding: '14px 18px', fontSize: '21px' }">Victory · Defeat</Board>
    <ProgressBar look="gold" :value="0.6" :style="at(640, 200, 300)" />
    <ProgressBar look="life" :value="0.7" :style="at(640, 240, 300)" />
    <ProgressBar look="life" :value="0.3" :style="at(640, 280, 300)" />
    <ProgressBar look="spawn" :value="0.5" :style="at(640, 320, 300)" />
    <ProgressBar look="mana" :value="0.4" :style="at(640, 360, 300)" />
    <ProgressBar look="loading" :value="0.8" :style="at(640, 400, 300)" />
    <Medallion round ring="steel" cover :layers="[hero.bg, hero.fg]" :size="120" :style="at(1010, 40)" />
    <Medallion round ring="gold" cover :layers="[hero.bg, hero.fg]" :size="120" :style="at(1170, 40)" />
    <Medallion round ring="red" cover :layers="[hero.bg, hero.fg]" :size="120" :style="at(1330, 40)" />
    <Medallion :layers="[skill.bg, skill.fg]" :size="100" :style="at(1490, 50)" />
    <Gear :size="120" :style="at(1640, 40)" />
    <GearFrame :unit="1" :style="at(1000, 230, 150, 150)" />
    <GearFrame :unit="1" look="selected" :style="at(1170, 230, 150, 150)" />
    <GearFrame locked look="dim" :style="at(1340, 230, 150, 150)" />
    <GearFrame :layers="[skill.bg, skill.fg]" look="off" :style="at(1510, 230, 150, 150)">
      <template #over><Board tag :style="{ top: '128px', width: '70px', fontSize: '15px' }">MAX</Board></template>
    </GearFrame>
    <GearFrame :unit="1" ring="crown" :style="at(1000, 420, 150, 150)" />
    <GearFrame :unit="1" ring="crown" look="selected" :style="at(1170, 420, 150, 150)" />
    <GearFrame :unit="1" ring="studs" :style="at(1340, 420, 150, 150)" />
    <GearFrame :layers="[skill.bg, skill.fg]" ring="plate" :style="at(1510, 420, 150, 150)" />
    <template #bar>
      <MenuButton :variant="1" :width="220">Formation</MenuButton>
      <MenuButton :variant="2" :width="220">Options</MenuButton>
      <MenuButton :variant="3" :width="220">Start</MenuButton>
      <MenuButton :variant="4" :width="220" disabled>Erase</MenuButton>
    </template>
  </MenuScreen>
  <BattleEndBanner v-if="banner" :kind="banner" style="z-index: 10" />
</template>
