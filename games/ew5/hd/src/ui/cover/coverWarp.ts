// Déformations animées de l'illustration de l'écran titre. C'est une seule image : on la redessine
// en WebGL2 par-dessus le fond <img>, en déplaçant un peu certains pixels :
//   - cheveux de l'ange : onde qui part de la racine de quelques mèches et grandit vers la pointe,
//     comme une brise (le visage, le cou et l'épaulière sont protégés) ;
//   - chaleur du démon : l'air tremble au-dessus de ses flammes (petites ondulations qui montent).
// Si WebGL2 manque, rien n'est dessiné et l'image fixe reste visible.

/** Taille de l'illustration élargie (art/fonds/accueil-21x9.png). */
const IMG_W = 4387, IMG_H = 1880;

/** Mèches : racine → pointe (fractions de l'image) et demi-largeur (px de l'image). */
const LOCKS: { root: [number, number]; tip: [number, number]; radius: number; phase: number }[] = [
  // boucles en haut à gauche du visage (au-dessus du cou et de l'épaulière)
  { root: [0.385, 0.01], tip: [0.35, 0.075], radius: 55, phase: 0 },
  { root: [0.383, 0.04], tip: [0.35, 0.12], radius: 50, phase: 1.7 },
  // mèches qui tombent derrière le visage, à droite (s'arrêtent avant les cheveux du chevalier,
  // qui commencent vers y = 0.18)
  { root: [0.449, 0.035], tip: [0.455, 0.15], radius: 40, phase: 3.1 },
];
/** Zones immobiles : ellipses (centre et rayons en fractions de l'image). */
const PROTECT = [
  { x: 0.414, y: 0.124, rx: 0.03, ry: 0.085 }, // visage
  { x: 0.385, y: 0.195, rx: 0.02, ry: 0.045 }, // cou
  { x: 0.321, y: 0.166, rx: 0.03, ry: 0.07 }, // épaulière gauche
];
/** Amplitude du mouvement à la pointe (px de l'image d'origine). */
const AMPLITUDE = 7;
/** Air qui tremble : ellipses au-dessus des flammes (centre et rayons en fractions de l'image). */
const HEAT = [
  { x: 0.65, y: 0.19, rx: 0.045, ry: 0.07 }, // flammes au-dessus de la tête du démon
  { x: 0.86, y: 0.55, rx: 0.12, ry: 0.3 }, // grand foyer à droite du démon
];
/** Amplitude du tremblement de chaleur (px de l'image d'origine). */
const HEAT_AMPLITUDE = 3;

const VERT = `#version 300 es
in vec2 aPos;
out vec2 vScreen;
void main() { vScreen = aPos * 0.5 + 0.5; gl_Position = vec4(aPos, 0.0, 1.0); }`;

const FRAG = `#version 300 es
precision highp float;
in vec2 vScreen;
out vec4 outColor;
uniform sampler2D uImg;
uniform vec2 uView;     // taille de l'écran (px)
uniform vec2 uOffset;   // position de l'image à l'écran (px)
uniform float uScale;   // px d'écran par px d'image
uniform float uTime;
uniform vec4 uLock[${LOCKS.length}];   // racine.xy, pointe.xy (px d'image)
uniform vec2 uLockInfo[${LOCKS.length}]; // demi-largeur (px d'image), phase
uniform vec4 uProtect[${PROTECT.length}]; // zones immobiles : centre.xy, rayons.xy (px d'image)
uniform vec4 uHeat[${HEAT.length}];       // chaleur : centre.xy, rayons.xy (px d'image)
const vec2 IMG = vec2(${IMG_W.toFixed(1)}, ${IMG_H.toFixed(1)});
void main() {
  // pixel d'écran → pixel de l'image (même cadrage que object-fit: cover, calé en haut)
  vec2 screen = vec2(vScreen.x, 1.0 - vScreen.y) * uView;
  vec2 p = (screen - uOffset) / uScale;
  vec2 d = vec2(0.0);
  for (int i = 0; i < ${LOCKS.length}; i++) {
    vec2 a = uLock[i].xy, b = uLock[i].zw, ab = b - a;
    float t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);   // 0 à la racine, 1 à la pointe
    float dist = length(p - (a + ab * t));
    float w = (1.0 - smoothstep(uLockInfo[i].x * 0.4, uLockInfo[i].x, dist)) * t * t;
    // onde qui descend le long de la mèche, perpendiculaire à son axe
    vec2 side = normalize(vec2(-ab.y, ab.x));
    float wave = sin(uTime * 1.3 - t * 5.0 + uLockInfo[i].y) + 0.35 * sin(uTime * 2.9 - t * 9.0 + uLockInfo[i].y * 2.0);
    d += side * wave * w * ${AMPLITUDE.toFixed(1)};
  }
  // visage et épaulière immobiles
  for (int i = 0; i < ${PROTECT.length}; i++) d *= smoothstep(0.85, 1.25, length((p - uProtect[i].xy) / uProtect[i].zw));
  // chaleur : ondulations qui montent (phase en y qui défile), plus fortes au centre des zones
  float heat = 0.0;
  for (int i = 0; i < ${HEAT.length}; i++) heat += 1.0 - smoothstep(0.55, 1.0, length((p - uHeat[i].xy) / uHeat[i].zw));
  vec2 q = p * 0.045;
  float rise = uTime * 2.2;
  d.x += heat * ${HEAT_AMPLITUDE.toFixed(1)} * (0.6 * sin(q.y * 1.7 + rise * 1.3 + sin(q.x * 0.9 + uTime)) + 0.4 * sin(q.y * 3.1 + rise * 2.1));
  d.y += heat * ${HEAT_AMPLITUDE.toFixed(1)} * 0.6 * sin(q.x * 1.3 + q.y + rise * 1.7);
  vec2 uv = (p - d) / IMG;
  if (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0) discard;
  outColor = texture(uImg, uv);
}`;

export function startWarp(canvas: HTMLCanvasElement, src: string): () => void {
  const gl = canvas.getContext('webgl2', { premultipliedAlpha: false, alpha: true });
  if (!gl || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return () => {};

  const shader = (type: number, code: string) => {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, code);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? 'shader');
    return s;
  };
  const prog = gl.createProgram()!;
  gl.attachShader(prog, shader(gl.VERTEX_SHADER, VERT));
  gl.attachShader(prog, shader(gl.FRAGMENT_SHADER, FRAG));
  gl.linkProgram(prog);
  gl.useProgram(prog);
  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
  const aPos = gl.getAttribLocation(prog, 'aPos');
  gl.enableVertexAttribArray(aPos);
  gl.vertexAttribPointer(aPos, 2, gl.FLOAT, false, 0, 0);
  const u = (n: string) => gl.getUniformLocation(prog, n);
  gl.uniform4fv(u('uLock'), LOCKS.flatMap((l) => [l.root[0] * IMG_W, l.root[1] * IMG_H, l.tip[0] * IMG_W, l.tip[1] * IMG_H]));
  gl.uniform2fv(u('uLockInfo'), LOCKS.flatMap((l) => [l.radius, l.phase]));
  gl.uniform4fv(u('uProtect'), PROTECT.flatMap((z) => [z.x * IMG_W, z.y * IMG_H, z.rx * IMG_W, z.ry * IMG_H]));
  gl.uniform4fv(u('uHeat'), HEAT.flatMap((z) => [z.x * IMG_W, z.y * IMG_H, z.rx * IMG_W, z.ry * IMG_H]));
  const uView = u('uView'), uOffset = u('uOffset'), uScale = u('uScale'), uTime = u('uTime');

  let raf = 0, ready = false, stopped = false;
  function resize() {
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    const w = canvas.clientWidth, h = canvas.clientHeight;
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    const scale = Math.max(w / IMG_W, h / IMG_H) * dpr;
    gl!.viewport(0, 0, canvas.width, canvas.height);
    gl!.uniform2f(uView, canvas.width, canvas.height);
    gl!.uniform2f(uOffset, (canvas.width - IMG_W * scale) / 2, 0);
    gl!.uniform1f(uScale, scale);
  }
  function frame(t: number) {
    gl!.uniform1f(uTime, t / 1000);
    gl!.drawArrays(gl!.TRIANGLE_STRIP, 0, 4);
    raf = requestAnimationFrame(frame);
  }

  // Texture : la même image que le fond, avec mipmaps (elle est réduite à l'écran)
  const img = new Image();
  img.src = src;
  img.decode().then(() => {
    if (stopped) return;
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    ready = true;
    resize();
    raf = requestAnimationFrame(frame);
  }).catch(() => { /* image indisponible : le fond fixe reste */ });

  const onResize = () => { if (ready) resize(); };
  window.addEventListener('resize', onResize);
  return () => {
    stopped = true;
    cancelAnimationFrame(raf);
    window.removeEventListener('resize', onResize);
  };
}
