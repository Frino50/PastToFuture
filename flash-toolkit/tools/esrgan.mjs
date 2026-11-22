// Real-ESRGAN (ncnn/Vulkan) : agrandissement ×4 par IA des bitmaps, pour les versions HD.
// Téléchargé une seule fois depuis la page officielle du projet, dans vendor/esrgan.
//
// Pièges vus sur EW5 (aucun ne signale d'erreur) :
//   - deux calculs en même temps sur la carte graphique donnent des images dégradées (floues,
//     baveuses, ou presque transparentes) : un verrou l'empêche ;
//   - avec les tuiles par défaut, certaines images font planter la carte (« device lost ») et
//     sortent vides : on travaille par tuiles de 128 px, puis 64 si la sortie est incorrecte ;
//   - le mode dossier (plusieurs images par appel) rend parfois du bruit opaque, des images
//     coupées, et surtout enregistre des images sous le nom d'une autre (une autre pose de la
//     même unité, indétectable) : chaque image est donc traitée seule, puis vérifiée.
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import sharp from 'sharp';
import { CACHE, ESRGAN_DIR } from './context.mjs';

const ESRGAN_URL = 'https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip';
const ESRGAN = path.join(ESRGAN_DIR, 'realesrgan-ncnn-vulkan.exe');
const MODEL = 'realesrgan-x4plus-anime';
/** Tailles de tuile essayées dans l'ordre (plus petites : plus lent, mais plus de plantage). */
const TILES = [128, 64];
/** Autres cartes graphiques essayées en dernier recours (Vulkan : 0 = la principale). */
const OTHER_GPUS = [1, 2];

async function ensureEsrgan() {
  if (fs.existsSync(ESRGAN)) return;
  fs.mkdirSync(ESRGAN_DIR, { recursive: true });
  const zip = path.join(ESRGAN_DIR, '..', 'esrgan.zip');
  console.log('Téléchargement de Real-ESRGAN…');
  fs.writeFileSync(zip, Buffer.from(await (await fetch(ESRGAN_URL)).arrayBuffer()));
  // le tar de Windows (bsdtar) : celui de Git Bash prend « C: » pour un nom de machine
  const tar = process.platform === 'win32' ? path.join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe') : 'tar';
  execFileSync(tar, ['-xf', zip, '-C', ESRGAN_DIR]);
  fs.rmSync(zip);
}

// Verrou : un seul processus utilise Real-ESRGAN à la fois (libéré à la fin du processus).
const LOCK = path.join(CACHE, 'esrgan.lock');
let locked = false;
function lock() {
  if (locked) return;
  fs.mkdirSync(CACHE, { recursive: true });
  try {
    fs.writeFileSync(LOCK, String(process.pid), { flag: 'wx' });
  } catch {
    const pid = Number(fs.readFileSync(LOCK, 'utf8'));
    let alive = true;
    try { process.kill(pid, 0); } catch { alive = false; }
    if (alive && pid !== process.pid) {
      throw new Error(`Real-ESRGAN est déjà utilisé par un autre calcul (processus ${pid}) : deux calculs en même temps donnent des images dégradées. Attends qu'il se termine.`);
    }
    fs.writeFileSync(LOCK, String(process.pid)); // verrou abandonné par un processus arrêté
  }
  locked = true;
  process.on('exit', () => { try { fs.rmSync(LOCK); } catch { /* déjà retiré */ } });
}

/**
 * Prépare une source pour l'IA : aller-retour en WebP (qualité 90). Les bitmaps Flash sont souvent
 * des JPEG : le modèle reconnaît leur grille de blocs 8 × 8 comme une forte dégradation et lisse
 * toute l'image (portraits baveux, textures effacées). Le WebP casse cette grille sans rien perdre
 * de visible, et le modèle garde alors les détails (vérifié sur les portraits et les soldats d'EW5).
 */
async function prepare(src, dst) {
  const webp = await sharp(src).webp({ quality: 90, alphaQuality: 100 }).toBuffer();
  await sharp(webp).png().toFile(dst);
}

function run(input, output, tile, extra = []) {
  // lancé dans son dossier (modèles) : chemins absolus
  execFileSync(ESRGAN, ['-i', path.resolve(input), '-o', path.resolve(output), '-n', MODEL, '-t', String(tile), ...extra], { cwd: ESRGAN_DIR, stdio: 'ignore' });
}

/** Pixels visibles (alpha > 2) d'une image. */
async function coverage(file) {
  if (!fs.existsSync(file)) return 0;
  const decoded = await sharp(file).ensureAlpha().raw().toBuffer({ resolveWithObject: true }).catch(() => null);
  if (!decoded) return 0; // fichier tronqué ou illisible
  const { data, info } = decoded;
  let n = 0;
  for (let i = info.channels - 1; i < data.length; i += info.channels) if (data[i] > 2) n++;
  return n;
}

/**
 * Écart moyen (0 à 255) entre une sortie ×4 ramenée à la taille de la source et la source,
 * couleurs prémultipliées par l'alpha. Une bonne sortie reste proche de l'original (écart ~3) ;
 * une sortie corrompue (bruit opaque, rayures) s'en éloigne fortement (écart 30 à 80).
 */
async function distance(src, dst) {
  const { width, height } = await sharp(src).metadata();
  const a = await sharp(src).ensureAlpha().raw().toBuffer();
  const b = await sharp(dst).resize(width, height, { fit: 'fill' }).ensureAlpha().raw().toBuffer().catch(() => null);
  if (!b) return 255;
  let d = 0;
  for (let i = 0; i < a.length; i += 4) {
    const aa = a[i + 3] / 255, ba = b[i + 3] / 255;
    for (let k = 0; k < 3; k++) d += Math.abs(a[i + k] * aa - b[i + k] * ba);
    d += Math.abs(a[i + 3] - b[i + 3]);
  }
  return d / (width * height * 4);
}

/**
 * Part des pixels visibles dont la transparence diffère nettement entre la source et la sortie
 * ramenée à sa taille : 0 % pour une bonne sortie, 30 % et plus pour une image coupée ou du bruit.
 */
async function silhouetteMismatch(src, dst) {
  const { width, height } = await sharp(src).metadata();
  const a = await sharp(src).ensureAlpha().raw().toBuffer();
  const b = await sharp(dst).resize(width, height, { fit: 'fill' }).ensureAlpha().raw().toBuffer().catch(() => null);
  if (!b) return 1;
  let visible = 0, wrong = 0;
  for (let i = 3; i < a.length; i += 4) {
    if (a[i] > 32 || b[i] > 32) visible++;
    if (Math.abs(a[i] - b[i]) > 128) wrong++;
  }
  return visible ? wrong / visible : 0;
}

/**
 * Vérifie une sortie ×4 : elle doit couvrir à peu près 16 fois la surface visible de la source
 * (une sortie ratée est vide ou presque transparente) et lui ressembler une fois réduite (une
 * sortie ratée peut aussi être un rectangle de bruit opaque).
 */
export async function upscaledOk(src, dst) {
  if ((await coverage(dst)) < (await coverage(src)) * 16 * 0.7) return false;
  return (await distance(src, dst)) < 20 && (await silhouetteMismatch(src, dst)) < 0.15;
}

/**
 * PNG src → PNG dst agrandi ×4 (modèle « anime », adapté aux illustrations du jeu). Une sortie
 * incorrecte est recalculée avec des tuiles plus petites ; si elle l'est encore, l'image est
 * agrandie sans IA (Lanczos), avec un avertissement.
 */
export async function upscale4(src, dst) {
  await ensureEsrgan();
  lock();
  const prepared = `${dst}.src.png`;
  await prepare(src, prepared);
  try {
    for (const tile of TILES) {
      run(prepared, dst, tile);
      if (await upscaledOk(src, dst)) return;
    }
    // Certaines images font planter la carte principale à chaque fois, quelle que soit la
    // taille des tuiles : on essaie les autres cartes graphiques (ex. GPU intégré d'un portable).
    for (const gpu of OTHER_GPUS) {
      try { run(prepared, dst, TILES[0], ['-g', String(gpu)]); } catch { continue; } // carte absente
      if (await upscaledOk(src, dst)) return;
    }
  } finally {
    fs.rmSync(prepared, { force: true });
  }
  console.warn(`Real-ESRGAN : sortie incorrecte pour ${path.basename(src)}, agrandissement sans IA`);
  const { width, height } = await sharp(src).metadata();
  await sharp(src).resize(width * 4, height * 4, { kernel: 'lanczos3' }).png().toFile(dst);
}

/**
 * Tous les PNG du dossier src → dossier dst, agrandis ×4 un par un (voir plus haut : le mode
 * dossier de Real-ESRGAN mélange parfois les images).
 */
export async function upscale4Dir(src, dst) {
  fs.mkdirSync(dst, { recursive: true });
  const files = fs.readdirSync(src).filter((n) => n.endsWith('.png'));
  for (const [i, f] of files.entries()) {
    await upscale4(path.join(src, f), path.join(dst, f));
    if (files.length > 20 && (i + 1) % 20 === 0) process.stdout.write(`\rReal-ESRGAN : ${i + 1} / ${files.length}`);
  }
  if (files.length > 20) process.stdout.write(`\rReal-ESRGAN : ${files.length} / ${files.length}\n`);
}

/** PNG src → PNG dst agrandi ×scale (≤ 4) : ×4 par Real-ESRGAN, puis réduit (Lanczos) si besoin. */
export async function upscale(src, dst, scale) {
  if (scale === 4) return upscale4(src, dst);
  const x4 = `${dst}.x4.png`;
  await upscale4(src, x4);
  const { width, height } = await sharp(src).metadata();
  await sharp(x4).resize(Math.round(width * scale), Math.round(height * scale), { kernel: 'lanczos3' }).png().toFile(dst);
  fs.rmSync(x4);
}
