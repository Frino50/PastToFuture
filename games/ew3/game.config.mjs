// Epic War 3 : seules les unités sont extraites (pas de version jouable).
//   pnpm ew3 <commande>   (raccourci de « node flash-toolkit/cli.mjs games/ew3 <commande> »)
export default {
  name: 'Epic War 3',
  swf: 'Epic_War_3.swf', // dans flash/
  paths: {
    faithful: 'assets', // planches à l'échelle du jeu → assets/units/
    hd: 'assets-hd', //    planches agrandies (atlas --hd) → assets-hd/units/
  },
  atlas: {
    symbols: [
      // unités (classe FZGame.Defender3.Unit.* : Avenger, Bomber, Cannon, Centaur, Devil, Diablos, Dragon…)
      'goblin_mc', 'dwarf_mc', 'centaur_mc', 'paladin_mc', 'witch_mc', 'succubus_mc', 'taurus_mc',
      'yetti_mc', 'zombie_mc', 'healer_mc', 'mermaid_mc', 'bomberman_mc', 'canon_mc', 'flyingArmor_mc',
      'piramid_mc', 'dragonRider_mc',
      // boss, titans et démons
      'dragon_mc', 'devil_mc', 'diablos_mc', 'demon_mc',
      // projectiles des unités (sorcière, sirène)
      'witch_magic_mc', 'mermaid_magic_mc',
      // héros
      'hero_player_mc', 'hero_enemy_mc',
    ],
    // les boîtes portent les mêmes noms qu'en EW4 : nom dans le SWF → clé du JSON
    boxes: { bodyBox: 'boxBody', hitBox: 'boxHit', rangeBox: 'boxRange' },
    looping: ['standby', 'move'],
  },
  hd: { atlasScale: 2, atlasAi: true, page: 2048 },
};
