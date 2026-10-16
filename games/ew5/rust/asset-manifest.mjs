// Manifeste des assets du site publié : chemin → empreinte du contenu (12 caractères), écrit
// dans <dossier>/manifest.json. Le jeu demande chaque fichier avec son empreinte dans l'adresse :
// le navigateur le garde sans redemander au serveur, et un fichier remplacé change d'adresse
// (voir crates/app/src/assets.rs).
// Usage : node asset-manifest.mjs dist/assets   (après « trunk build », par pnpm ew5-rust:build)
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

const dir = process.argv[2];
if (!dir || !fs.existsSync(dir)) {
  console.error('Usage : node asset-manifest.mjs <dossier des assets>');
  process.exit(1);
}

const versions = {};
function walk(sub) {
  for (const e of fs.readdirSync(path.join(dir, sub), { withFileTypes: true })) {
    const rel = sub ? `${sub}/${e.name}` : e.name;
    if (e.isDirectory()) walk(rel);
    else if (rel !== 'manifest.json') {
      const hash = crypto.createHash('sha256').update(fs.readFileSync(path.join(dir, rel))).digest('hex');
      versions[rel] = hash.slice(0, 12);
    }
  }
}
walk('');
const sorted = Object.fromEntries(Object.entries(versions).sort(([a], [b]) => a.localeCompare(b)));
fs.writeFileSync(path.join(dir, 'manifest.json'), JSON.stringify(sorted));
console.log(`${Object.keys(sorted).length} fichiers dans ${path.join(dir, 'manifest.json')}`);
