// Contexte commun des outils : le jeu traité et ses dossiers, lus dans sa configuration
// (<jeu>/game.config.mjs). Le dossier du jeu est donné par la variable FLASH_GAME, que
// cli.mjs remplit (« node flash-toolkit/cli.mjs games/ew5 <commande> »).
//
// Organisation d'un jeu (chemins relatifs à son dossier, modifiables dans sa config) :
//   flash/      le SWF d'origine, son XML (ffdec -swf2xml), model.json et export/ (scripts, sons, classes)
//   faithful/   version fidèle : ses assets (public/assets) sont produits par l'extraction
//   hd/         version HD : assets de la version fidèle + versions HD
//   art/        images HD faites à la main (<bitmap>.png, <bitmap>_wide.png, ou rangées par nom : config.art)
//   .cache/     cache des exports ffdec et des formes rastérisées (recréé si supprimé)
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { loadSwfModel } from './swfxml.mjs';

/** Dossier de l'utilitaire (flash-toolkit/). */
export const TOOLKIT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
/** Outils tiers : ffdec (JPEXS), Real-ESRGAN (téléchargé au premier usage). */
export const FFDEC = path.join(TOOLKIT, 'vendor', 'ffdec', 'ffdec.jar');
export const ESRGAN_DIR = path.join(TOOLKIT, 'vendor', 'esrgan');

if (!process.env.FLASH_GAME) {
  console.error('Jeu non indiqué : lance les outils par « node flash-toolkit/cli.mjs <dossier du jeu> <commande> ».');
  process.exit(1);
}
/** Dossier du jeu traité. */
export const GAME = path.resolve(process.env.FLASH_GAME);
/** Configuration du jeu (game.config.mjs). */
export const config = (await import(pathToFileURL(path.join(GAME, 'game.config.mjs')).href)).default;

const dir = (rel, def) => path.resolve(GAME, rel ?? def);
export const FLASH = dir(config.paths?.flash, 'flash');
export const SWF = path.join(FLASH, config.swf);
export const EXPORT = path.join(FLASH, 'export');
/** Assets de la version fidèle (sortie de l'extraction). */
export const ASSETS = dir(config.paths?.faithful, 'faithful/public/assets');
/** Assets de la version HD. */
export const HD_ASSETS = dir(config.paths?.hd, 'hd/public/assets');
export const ART = dir(config.paths?.art, 'art');
export const CACHE = dir(config.paths?.cache, '.cache');

/** Modèle du SWF (timelines, formes, textes…), mis en cache dans model.json. */
export const loadModel = () => {
  const base = SWF.replace(/\.swf$/i, '');
  return loadSwfModel(`${base}.xml`, path.join(FLASH, 'model.json'));
};

/**
 * Classes exportées du SWF (symbols.csv de ffdec) : nom → id. Le préfixe du document
 * principal (« <Document>_fla. », ex. Defender5_fla) est retiré.
 */
export function loadSymbols({ stripDocument = false } = {}) {
  const symbols = {};
  for (const line of fs.readFileSync(path.join(EXPORT, 'symbolClass/symbols.csv'), 'utf8').split(/\r?\n/)) {
    const m = line.match(/^(\d+);"(.+)"$/);
    if (m) symbols[stripDocument ? m[2].replace(/^\w+_fla\./, '') : m[2]] = Number(m[1]);
  }
  return symbols;
}

/** Exporte des éléments du SWF avec ffdec (ex. ffdecExport('image', 'image:png', ids, dossier)). */
export function ffdecExport(kind, format, ids, out) {
  execFileSync('java', ['-Xmx1100m', '-jar', FFDEC, '-format', format, '-selectid', ids.join(','), '-export', kind, out, SWF], { stdio: 'ignore' });
}
