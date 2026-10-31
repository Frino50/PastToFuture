// Epic War 4 : seules les unités sont extraites (pas de version jouable).
//   pnpm ew4 <commande>   (raccourci de « node flash-toolkit/cli.mjs games/ew4 <commande> »)
export default {
  name: 'Epic War 4',
  swf: 'Epic_War_4.swf', // dans flash/
  paths: {
    faithful: 'assets', // planches à l'échelle du jeu → assets/units/
    hd: 'assets-hd', //    planches agrandies (atlas --hd) → assets-hd/units/
  },
  atlas: {
    symbols: [
      // unités
      'goblin_mc', 'elves_mc', 'centaur_mc', 'tigre_mc', 'gorilla_mc', 'paladin_mc',
      'valkyrie_mc', 'succubus_mc', 'pixie_mc', 'sylph_mc', 'taurus_mc', 'yeti_mc',
      'enginer_mc', 'bomber_mc', 'tank_mc', 'black_knight_mc', 'phantom_mc', 'angel_mc',
      'trojan_mc', 'mrBoom_mc',
      // boss et titans
      'dragon_mc', 'devil_mc', 'diablos_mc', 'balrog_mc',
      // héros
      'hero1_mc', 'hero2_mc', 'hero3_mc', 'hero4_mc', 'hero5_mc',
    ],
    // EW4 nomme ses boîtes autrement qu'EW5 : nom dans le SWF → clé du JSON
    boxes: { bodyBox: 'boxBody', hitBox: 'boxHit', rangeBox: 'boxRange' },
    looping: ['standby', 'move'],
  },
  hd: { atlasScale: 2, atlasAi: true, page: 2048 },
};
