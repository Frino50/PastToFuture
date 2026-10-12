// Particules de l'écran titre, dans le style de l'illustration :
//   - côté démon (à droite) : des braises montent de ses flammes, et une lueur pulse sur le foyer ;
//   - côté ange (à gauche) : des lueurs bleu-blanc naissent en haut de l'aile et tombent très
//     lentement dessus, en scintillant (les plus grosses avec un éclat en croix) ;
//   - l'œil du démon rougeoie et pulse lentement.
// Tout est placé en fractions de l'image de fond et suit son cadrage (object-fit: cover, calé en
// haut), quelle que soit la fenêtre. Pas d'allocation par image : particules en tableaux fixes.

/** Taille de l'illustration élargie (art/fonds/accueil-21x9.png). */
const IMG_W = 4387, IMG_H = 1880;

interface Emitter {
  /** zone de départ (fractions de l'image) */
  x0: number; x1: number; y0: number; y1: number;
  /**
   * dégradé de hauteur, de gauche (x0) à droite (x1) : haut de la zone de départ au bord gauche
   * (y0 étant celui du bord droit) et part de la durée de vie au bord gauche (1 au bord droit)
   */
  slope?: { y0: number; life: number };
  /** particules créées par seconde, et nombre maximal à l'écran */
  rate: number; max: number;
  /** vitesse de départ (fractions de l'image par seconde) : moyenne et écart */
  vx: number; vy: number; spread: number;
  /** ondulation latérale (amplitude, fractions par seconde) */
  sway: number;
  /** durée de vie (s) et taille (px de l'image d'origine) : minimum et étendue */
  life: [number, number]; size: [number, number];
  /** dégradé du sprite : centre, milieu, bord */
  colors: [string, string, string];
  /** part des particules qui ont un éclat en croix */
  flare: number;
}

const EMBERS: Emitter = {
  // flammes et aile du démon, à partir du milieu de l'épée (sa moitié qui touche le sol, x ≈ 0.7) ;
  // en pente : près de l'épée elles naissent bas et vivent peu, à droite elles montent haut
  x0: 0.7, x1: 0.98, y0: 0.45, y1: 1.02,
  slope: { y0: 0.85, life: 0.45 },
  rate: 110, max: 360,
  vx: -0.004, vy: -0.035, spread: 0.02, sway: 0.008,
  life: [2.4, 3], size: [3, 10],
  colors: ['rgba(255,245,200,1)', 'rgba(255,150,40,0.8)', 'rgba(255,40,0,0)'],
  flare: 0,
};

const SPARKLES: Emitter = {
  // côté ange : elles naissent en haut de l'aile (sur sa largeur seulement) et tombent très
  // lentement sur toute sa hauteur, avec une légère dérive à droite
  x0: 0, x1: 0.3, y0: -0.05, y1: 0.04,
  rate: 12, max: 260,
  vx: 0.004, vy: 0.04, spread: 0.006, sway: 0.003,
  life: [12, 8], size: [3, 11],
  colors: ['rgba(255,255,255,1)', 'rgba(170,215,255,0.75)', 'rgba(80,150,255,0)'],
  flare: 0.22,
};

/** Lueur pulsante sur le foyer du démon. */
const GLOW = { x: 0.85, y: 0.68, r: 0.15 };
/** Œil du démon (de profil, un seul visible) : centre (fractions) et rayon du halo (px de l'image). */
const EYE = { x: 0.6108, y: 0.353, r: 70 };

function makeSprite(colors: [string, string, string]): HTMLCanvasElement {
  const c = document.createElement('canvas');
  c.width = c.height = 64;
  const s = c.getContext('2d')!;
  const g = s.createRadialGradient(32, 32, 0, 32, 32, 32);
  g.addColorStop(0, colors[0]);
  g.addColorStop(0.3, colors[1]);
  g.addColorStop(1, colors[2]);
  s.fillStyle = g;
  s.fillRect(0, 0, 64, 64);
  return c;
}

/** Éclat en croix (reflet de lumière), en mode additif sur les grosses lueurs. */
function makeFlare(): HTMLCanvasElement {
  const c = document.createElement('canvas');
  c.width = c.height = 128;
  const s = c.getContext('2d')!;
  for (const horizontal of [true, false]) {
    const g = horizontal ? s.createLinearGradient(0, 0, 128, 0) : s.createLinearGradient(0, 0, 0, 128);
    g.addColorStop(0, 'rgba(180,220,255,0)');
    g.addColorStop(0.5, 'rgba(235,245,255,0.9)');
    g.addColorStop(1, 'rgba(180,220,255,0)');
    s.fillStyle = g;
    if (horizontal) s.fillRect(0, 62, 128, 4); else s.fillRect(62, 0, 4, 128);
  }
  return c;
}

/** Un système de particules (tableaux fixes) pour un émetteur. */
function particles(e: Emitter) {
  const px = new Float32Array(e.max), py = new Float32Array(e.max), vx = new Float32Array(e.max), vy = new Float32Array(e.max);
  const age = new Float32Array(e.max), life = new Float32Array(e.max), size = new Float32Array(e.max);
  const bright = new Float32Array(e.max), phase = new Float32Array(e.max), flare = new Uint8Array(e.max);
  const sprite = makeSprite(e.colors);
  let count = 0, acc = 0;

  function spawn() {
    if (count >= e.max) return;
    const i = count++;
    const u = Math.random(); // 0 au bord gauche, 1 au bord droit
    const top = e.slope ? e.slope.y0 + (e.y0 - e.slope.y0) * u : e.y0;
    px[i] = e.x0 + (e.x1 - e.x0) * u;
    py[i] = top + (e.y1 - top) * Math.random();
    vx[i] = e.vx + (Math.random() - 0.5) * e.spread;
    vy[i] = e.vy * (0.6 + Math.random() * 0.8);
    age[i] = 0;
    life[i] = (e.life[0] + Math.random() * e.life[1]) * (e.slope ? e.slope.life + (1 - e.slope.life) * u : 1);
    size[i] = e.size[0] + Math.random() * Math.random() * e.size[1]; // surtout des petites
    bright[i] = Math.random();
    phase[i] = Math.random() * Math.PI * 2;
    flare[i] = Math.random() < e.flare && size[i] > e.size[0] + e.size[1] * 0.25 ? 1 : 0;
  }

  /** Remplit l'écran au départ (pas de zone vide au premier affichage). */
  function prefill() {
    const n = Math.round(e.rate * (e.life[0] + e.life[1] / 2) * 0.8);
    for (let k = 0; k < n; k++) spawn();
    for (let i = 0; i < count; i++) {
      age[i] = Math.random() * life[i];
      px[i] += vx[i] * age[i];
      py[i] += vy[i] * age[i];
    }
  }

  function update(dt: number) {
    acc += dt * e.rate;
    while (acc >= 1) { spawn(); acc--; }
    for (let i = 0; i < count; i++) {
      age[i] += dt;
      if (age[i] >= life[i]) {
        // remplacée par la dernière (pas de trou dans les tableaux)
        count--;
        px[i] = px[count]; py[i] = py[count]; vx[i] = vx[count]; vy[i] = vy[count];
        age[i] = age[count]; life[i] = life[count]; size[i] = size[count];
        bright[i] = bright[count]; phase[i] = phase[count]; flare[i] = flare[count];
        i--;
        continue;
      }
      px[i] += (vx[i] + Math.sin(age[i] * 2.3 + phase[i]) * e.sway) * dt;
      py[i] += vy[i] * dt;
    }
  }

  function draw(ctx: CanvasRenderingContext2D, flareSprite: HTMLCanvasElement, t: number, k: number, ox: number) {
    const grow = Math.max(1, k * 2.2);
    for (let i = 0; i < count; i++) {
      const f = age[i] / life[i];
      // apparition rapide, extinction lente, scintillement propre à chaque particule
      const fade = Math.min(1, f * 6) * (1 - f) * (1 - f);
      const twinkle = 0.65 + 0.35 * Math.sin(t / 90 + phase[i] * 5);
      const a = Math.min(1, fade * twinkle * (0.7 + 0.6 * bright[i]));
      const x = ox + px[i] * IMG_W * k, y = py[i] * IMG_H * k;
      const r = size[i] * (1 - 0.4 * f) * grow;
      ctx.globalAlpha = a;
      ctx.drawImage(sprite, x - r, y - r, r * 2, r * 2);
      if (flare[i]) {
        // éclat en croix qui palpite lentement
        const fr = r * (2.5 + 1.5 * Math.sin(t / 400 + phase[i]));
        ctx.globalAlpha = a * 0.8;
        ctx.drawImage(flareSprite, x - fr, y - fr, fr * 2, fr * 2);
      }
    }
  }

  return { prefill, update, draw };
}

export function startEmbers(canvas: HTMLCanvasElement): () => void {
  const ctx = canvas.getContext('2d')!;
  const systems = [particles(EMBERS), particles(SPARKLES)];
  const flareSprite = makeFlare();
  let last = 0, raf = 0;

  // Cadrage du fond : même calcul que object-fit: cover + object-position: center top
  let scale = 1, offX = 0, dpr = 1;
  function resize() {
    dpr = Math.min(2, window.devicePixelRatio || 1);
    const w = canvas.clientWidth, h = canvas.clientHeight;
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    scale = Math.max(w / IMG_W, h / IMG_H);
    offX = (w - IMG_W * scale) / 2;
  }

  function frame(t: number) {
    const dt = last ? Math.min(0.05, (t - last) / 1000) : 0;
    last = t;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.globalCompositeOperation = 'lighter';
    const k = scale * dpr, ox = offX * dpr;

    // Lueur du foyer du démon : pulsation lente et irrégulière (somme de deux sinus)
    const pulse = 0.55 + 0.25 * Math.sin(t / 700) + 0.2 * Math.sin(t / 263 + 1.3);
    const gx = ox + GLOW.x * IMG_W * k, gy = GLOW.y * IMG_H * k, gr = GLOW.r * IMG_W * k;
    const lg = ctx.createRadialGradient(gx, gy, 0, gx, gy, gr);
    lg.addColorStop(0, `rgba(255,110,20,${0.22 * pulse})`);
    lg.addColorStop(1, 'rgba(255,60,0,0)');
    ctx.globalAlpha = 1;
    ctx.fillStyle = lg;
    ctx.fillRect(gx - gr, gy - gr, gr * 2, gr * 2);

    // Œil du démon : rougeoiement lent (période ~3,5 s), cœur jaune et halo rouge
    const eye = 0.5 + 0.5 * Math.sin(t / 560);
    const ex = ox + EYE.x * IMG_W * k, ey = EYE.y * IMG_H * k, er = EYE.r * k * (1 + 0.25 * eye);
    const eg = ctx.createRadialGradient(ex, ey, 0, ex, ey, er);
    eg.addColorStop(0, `rgba(255,230,140,${0.35 + 0.45 * eye})`);
    eg.addColorStop(0.25, `rgba(255,90,20,${0.25 + 0.35 * eye})`);
    eg.addColorStop(1, 'rgba(255,0,0,0)');
    ctx.fillStyle = eg;
    ctx.fillRect(ex - er, ey - er, er * 2, er * 2);

    for (const s of systems) {
      s.update(dt);
      s.draw(ctx, flareSprite, t, k, ox);
    }
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = 'source-over';
    raf = requestAnimationFrame(frame);
  }

  resize();
  window.addEventListener('resize', resize);
  // Accessibilité : pas d'animation si le système demande de réduire les mouvements
  if (!window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    for (const s of systems) s.prefill();
    raf = requestAnimationFrame(frame);
  }
  return () => {
    cancelAnimationFrame(raf);
    window.removeEventListener('resize', resize);
  };
}
