#!/usr/bin/env node
// flash-toolkit : transforme un jeu Flash en version web fidèle, puis en version HD.
//   node flash-toolkit/cli.mjs <dossier du jeu> <commande> [arguments…]
// Le dossier du jeu contient sa configuration (game.config.mjs) : voir README.md.
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';

const TOOLKIT = path.dirname(fileURLToPath(import.meta.url));
const tool = (name) => path.join(TOOLKIT, 'tools', name);

/** Commandes génériques (tout jeu Flash). */
const COMMANDS = {
  'flash:xml': { desc: 'SWF → XML (ffdec -swf2xml), lu par tous les outils', run: 'ffdec-xml' },
  'flash:export': { desc: 'Export ffdec des scripts, sons et classes (flash/export/)', run: 'ffdec-export' },
  atlas: { desc: 'Planches d\'unités et d\'effets (config.atlas) ; ou les symboles donnés en argument', script: 'extract-unit.mjs' },
  ui: { desc: 'Écrans d\'interface (config.ui) : ui.json, SVG, images, polices', script: 'extract-ui.mjs' },
  sounds: { desc: 'Sons et musiques (config.sounds)', script: 'extract-sounds.mjs' },
  compress: { desc: 'Planches et décors PNG → AVIF', script: 'compress-assets.mjs' },
  'hd-sync': { desc: 'Copie les assets de la version fidèle dans la version HD (base des versions HD)', script: 'hd-sync.mjs' },
  hd: { desc: 'Images HD ×4 (Real-ESRGAN) des écrans de config.hd.screens, versions larges de art/', script: 'upscale-hd.mjs' },
  art: { desc: 'Images faites à la main rangées par nom (config.art) : art/<dossier>/… → ui/<dossier>/<nom>.avif', script: 'named-art.mjs' },
  anim: { desc: 'Animations d\'interface pré-calculées (config.hd.anims)', script: 'bake-anim.mjs' },
  explore: { desc: 'Classes exportées du SWF ; avec <id|classe> : arbre d\'un symbole', script: 'explore.mjs' },
};

const [gameArg, cmd, ...args] = process.argv.slice(2);
const usage = (config) => {
  console.log('Usage : node flash-toolkit/cli.mjs <dossier du jeu> <commande> [arguments…]\n\nCommandes :');
  for (const [k, c] of Object.entries(COMMANDS)) console.log(`  ${k.padEnd(14)}${c.desc}`);
  for (const k of Object.keys(config?.commands ?? {})) console.log(`  ${k.padEnd(14)}(propre au jeu) ${config.commands[k]}`);
  for (const [k, l] of Object.entries(config?.pipelines ?? {})) console.log(`  ${k.padEnd(14)}enchaîne : ${l.join(' → ')}`);
};
if (!gameArg) { usage(); process.exit(1); }
const GAME = path.resolve(gameArg);
const cfgFile = path.join(GAME, 'game.config.mjs');
if (!fs.existsSync(cfgFile)) { console.error(`Pas de configuration : ${cfgFile}`); process.exit(1); }
const config = (await import(pathToFileURL(cfgFile).href)).default;
if (!cmd) { usage(config); process.exit(1); }

const env = { ...process.env, FLASH_GAME: GAME };
function run(name, extra) {
  console.log(`\n▶ ${name}`);
  const swf = path.join(GAME, config.paths?.flash ?? 'flash', config.swf);
  const ffdec = path.join(TOOLKIT, 'vendor', 'ffdec', 'ffdec.jar');
  let r;
  if (COMMANDS[name]?.run === 'ffdec-xml') {
    r = spawnSync('java', ['-jar', ffdec, '-swf2xml', swf, swf.replace(/\.swf$/i, '.xml')], { stdio: 'inherit' });
  } else if (COMMANDS[name]?.run === 'ffdec-export') {
    r = spawnSync('java', ['-jar', ffdec, '-export', 'script,sound,symbolClass', path.join(path.dirname(swf), 'export'), swf], { stdio: 'inherit' });
  } else {
    const script = COMMANDS[name]?.script ? tool(COMMANDS[name].script) : config.commands?.[name] && path.join(GAME, config.commands[name]);
    if (!script) { console.error(`Commande inconnue : ${name}`); usage(config); process.exit(1); }
    r = spawnSync(process.execPath, [script, ...extra], { stdio: 'inherit', env, cwd: GAME });
  }
  if (r.status !== 0) process.exit(r.status ?? 1);
}

const pipeline = config.pipelines?.[cmd];
// une étape peut avoir ses arguments (ex. « atlas --hd »)
if (pipeline) for (const step of pipeline) { const [name, ...extra] = step.split(' '); run(name, extra); }
else run(cmd, args);
