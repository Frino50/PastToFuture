// Epic War 2 : seules les unités sont extraites (pas de version jouable).
//   pnpm ew2 <commande>   (raccourci de « node flash-toolkit/cli.mjs games/ew2 <commande> »)
export default {
  name: 'Epic War 2',
  swf: 'Epic_War_2.swf', // dans flash/
  paths: {
    faithful: 'assets', // planches à l'échelle du jeu → assets/units/
    hd: 'assets-hd', //    planches agrandies (atlas --hd) → assets-hd/units/
  },
  atlas: {
    symbols: [
      // humains
      'human_squire_mc', 'human_archer_mc', 'human_crossbowman_mc', 'human_knight_mc', 'human_paladin_mc',
      'human_cleric_mc', 'human_wizard_mc',
      // elfes
      'elf_fighter_mc', 'elf_hunter_mc', 'elf_assasin_mc', 'elf_protector_mc', 'elf_healer_mc',
      'elf_dryad_mc', 'elf_phantom_archer_mc',
      // orcs
      'orc_goblin_mc', 'orc_fighter_mc', 'orc_archer_mc', 'orc_beast_rider_mc', 'orc_ogre_mc',
      'orc_troll_mc', 'orc_totem_mc',
      // spéciaux
      'special_angel_mc', 'special_black_dragon_mc', 'special_red_dragon_mc', 'special_bomberman_mc',
      'special_devil_mc', 'special_dwarf_mc', 'special_hobbit_mc',
      // titans et boss
      'titan_human_mc', 'titan_elf_mc', 'titan_orc_mc', 'boss_lord_frog_mc', 'boss_balrog_mc', 'boss_the_end_mc',
    ],
    boxes: { bodyBox: 'boxBody', hitBox: 'boxHit', rangeBox: 'boxRange' },
    looping: ['standby', 'move'],
  },
  hd: { atlasScale: 2, atlasAi: true, page: 2048 },
};
