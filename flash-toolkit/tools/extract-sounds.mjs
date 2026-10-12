// Sons et musiques : déjà exportés par ffdec dans flash/export/sounds sous la forme
// « <id>_<classe>.mp3|wav » → assets/sfx/<classe>.<ext> + index des formats.
// Les musiques (nom commençant par config.sounds.musicPrefix) sont réencodées en Opus
// (WebM, config.sounds.musicBitrate) : bien plus légères pour une qualité équivalente, et une
// boucle sans blanc. Les effets, déjà minuscules, sont copiés tels quels. Les sons de
// config.sounds.unused (jamais joués par le jeu) sont ignorés.
// Usage : cli.mjs <jeu> sounds   (après flash:export)
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import ffmpeg from 'ffmpeg-static';
import { ASSETS, EXPORT, config } from './context.mjs';

const UNUSED = new Set(config.sounds?.unused ?? []);
const MUSIC_PREFIX = config.sounds?.musicPrefix;
const MUSIC_BITRATE = config.sounds?.musicBitrate ?? '80k';

const SND = path.join(EXPORT, 'sounds');
const SFX = path.join(ASSETS, 'sfx');
fs.rmSync(SFX, { recursive: true, force: true });
fs.mkdirSync(SFX, { recursive: true });
const index = {};
let before = 0, after = 0;
for (const f of fs.readdirSync(SND)) {
  const m = /^\d+_(\w+)\.(mp3|wav)$/.exec(f);
  if (!m || UNUSED.has(m[1])) continue;
  const src = path.join(SND, f);
  if (MUSIC_PREFIX && m[1].startsWith(MUSIC_PREFIX)) {
    const dst = path.join(SFX, `${m[1]}.webm`);
    execFileSync(ffmpeg, ['-hide_banner', '-loglevel', 'error', '-y', '-i', src, '-vn', '-c:a', 'libopus', '-b:a', MUSIC_BITRATE, '-vbr', 'on', dst]);
    before += fs.statSync(src).size;
    after += fs.statSync(dst).size;
    index[m[1]] = 'webm';
  } else {
    fs.copyFileSync(src, path.join(SFX, `${m[1]}.${m[2]}`));
    index[m[1]] = m[2];
  }
}
fs.writeFileSync(path.join(SFX, 'index.json'), JSON.stringify(index));
const mb = (n) => (n / 1048576).toFixed(1);
console.log(`Sons : ${Object.keys(index).length} (${UNUSED.size} inutilisés ignorés) · musiques ${mb(before)} Mo → ${mb(after)} Mo (Opus)`);
