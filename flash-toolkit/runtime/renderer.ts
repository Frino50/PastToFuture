// Rendu WebGL2 par instanciation : chaque pièce (morceau d'unité ou tuile de décor) est un
// quad texturé décrit par 40 octets (matrice 2x3, région de l'atlas, couleurs, page).
// Les pages de l'atlas forment deux tableaux de textures : les planches compressées (BC7)
// d'abord, puis les images décodées (RGBA) ; le shader lit l'un ou l'autre selon la page.
// Tout l'écran = 1 appel GPU.

import type { Bc7Texture } from './unitData';

const VS = `#version 300 es
layout(location=0) in vec2 aQuad;
layout(location=1) in vec4 aMat;   // a b c d (matrice Flash)
layout(location=2) in vec2 aPos;   // tx ty
layout(location=3) in vec4 aUV;    // u0 v0 u1 v1
layout(location=4) in vec4 aMul;   // multiplicateur couleur (rgba)
layout(location=5) in vec4 aAdd;   // ajout couleur (rgb) + page de l'atlas (a)
uniform vec4 uView;                // monde -> clip : échelle xy, décalage zw
out vec3 vUV;
out vec4 vMul;
out vec3 vAdd;
void main() {
  vec2 w = vec2(aMat.x * aQuad.x + aMat.z * aQuad.y + aPos.x,
                aMat.y * aQuad.x + aMat.w * aQuad.y + aPos.y);
  gl_Position = vec4(w * uView.xy + uView.zw, 0.0, 1.0);
  vUV = vec3(mix(aUV.xy, aUV.zw, aQuad), aAdd.a * 255.0);
  vMul = aMul;
  vAdd = aAdd.rgb;
}`;

const FS = `#version 300 es
precision mediump float;
precision mediump sampler2DArray;
uniform sampler2DArray uTex;      // pages BC7 : 0 .. uSplit - 1
uniform sampler2DArray uTexRgba;  // pages RGBA : uSplit et suivantes
uniform float uSplit;
in vec3 vUV;
in vec4 vMul;
in vec3 vAdd;
out vec4 outColor;
void main() {
  // les deux lectures se font toujours (calcul des mipmaps valable), on garde la bonne
  vec4 c = texture(uTex, vUV);
  vec4 r = texture(uTexRgba, vec3(vUV.xy, vUV.z - uSplit));
  vec4 t = vUV.z < uSplit - 0.5 ? c : r;  // texture prémultipliée
  vec3 rgb = t.rgb * vMul.rgb + vAdd * t.a;
  float a = t.a * vMul.a;
  outColor = vec4(rgb * vMul.a, a);
}`;

/** Octets par instance. */
const STRIDE = 40;

export interface View {
  sx: number;
  sy: number;
  ox: number;
  oy: number;
}

export class InstancedRenderer {
  readonly gl: WebGL2RenderingContext;
  private program: WebGLProgram;
  private uView: WebGLUniformLocation;
  private instanceBuffer: WebGLBuffer;
  private capacity = 0;
  private data!: ArrayBuffer;
  private u8!: Uint8Array;
  /** Vues sur le tampon d'instances : 10 mots de 32 bits par instance (voir STRIDE). */
  f32!: Float32Array;
  u32!: Uint32Array;
  /** Nombre d'instances écrites depuis begin(). */
  count = 0;

  constructor(readonly canvas: HTMLCanvasElement) {
    const gl = canvas.getContext('webgl2', {
      alpha: false, antialias: false, depth: false, stencil: false,
      premultipliedAlpha: true, powerPreference: 'high-performance', desynchronized: true,
    });
    if (!gl) throw new Error('WebGL2 indisponible sur ce navigateur');
    this.gl = gl;

    this.program = link(gl, VS, FS);
    this.uView = gl.getUniformLocation(this.program, 'uView')!;

    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);

    // Quad unité partagé (2 triangles en bande)
    const quad = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, quad);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);

    this.instanceBuffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instanceBuffer);
    const attr = (loc: number, size: number, type: number, norm: boolean, offset: number) => {
      gl.enableVertexAttribArray(loc);
      gl.vertexAttribPointer(loc, size, type, norm, STRIDE, offset);
      gl.vertexAttribDivisor(loc, 1);
    };
    attr(1, 4, gl.FLOAT, false, 0);
    attr(2, 2, gl.FLOAT, false, 16);
    attr(3, 4, gl.UNSIGNED_SHORT, true, 24);
    attr(4, 4, gl.UNSIGNED_BYTE, true, 32);
    attr(5, 4, gl.UNSIGNED_BYTE, true, 36);
    this.grow(4096);

    gl.useProgram(this.program);
    gl.uniform1i(gl.getUniformLocation(this.program, 'uTex'), 0);
    gl.uniform1i(gl.getUniformLocation(this.program, 'uTexRgba'), 1);
    this.uSplit = gl.getUniformLocation(this.program, 'uSplit')!;
    // Rendu logiciel SwiftShader (navigateur sans accélération graphique) : il perd le contexte
    // avec un tableau de plusieurs pages BC7, on le considère donc comme sans BC7.
    const info = gl.getExtension('WEBGL_debug_renderer_info');
    const software = /swiftshader/i.test(String(info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER)));
    this.bptc = software ? null : gl.getExtension('EXT_texture_compression_bptc');
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  }

  private uSplit: WebGLUniformLocation;
  private bptc: EXT_texture_compression_bptc | null;
  private textures: WebGLTexture[] = [];
  private zeros: Uint8Array | null = null;

  /** La carte graphique lit-elle les textures compressées BC7 (presque tous les PC) ? */
  get supportsBc7() { return this.bptc !== null; }

  /**
   * Crée les tableaux de textures et y copie chaque planche à sa place. Remplace les
   * précédents (changement de niveau).
   * - pages 0 .. compressedLayers - 1 : BC7, size × size, 5 niveaux de mipmap fournis par
   *   les fichiers (planches et positions alignées sur 64 px) ;
   * - pages suivantes : RGBA, rgbaSize × rgbaSize, mipmaps calculés ici.
   */
  setSheets(size: number, layers: number, sheets: { bitmap?: ImageBitmap; bc7?: Bc7Texture; layer: number; x: number; y: number }[],
    { compressedLayers = 0, rgbaSize = size }: { compressedLayers?: number; rgbaSize?: number } = {}) {
    const gl = this.gl;
    for (const t of this.textures) gl.deleteTexture(t);
    this.textures = [];
    const params = () => {
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    };

    // --- Pages BC7 (unité 0) ; sans elles, une page vide pour que le shader soit valide
    gl.activeTexture(gl.TEXTURE0);
    const c = gl.createTexture()!;
    this.textures.push(c);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, c);
    if (compressedLayers > 0 && this.bptc) {
      const fmt = this.bptc.COMPRESSED_RGBA_BPTC_UNORM_EXT;
      const levels = 5;
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, levels, fmt, size, size, compressedLayers);
      // pages d'abord remplies de blocs nuls (transparents) : une copie partielle sur une
      // texture non initialisée oblige sinon le navigateur à l'effacer lui-même, lentement
      if (!this.zeros || this.zeros.length < size * size) this.zeros = new Uint8Array(size * size);
      for (let l = 0; l < compressedLayers; l++) {
        for (let m = 0; m < levels; m++) {
          const s = size >> m;
          gl.compressedTexSubImage3D(gl.TEXTURE_2D_ARRAY, m, 0, 0, l, s, s, 1, fmt, this.zeros.subarray(0, s * s));
        }
      }
      for (const sh of sheets) {
        if (!sh.bc7) continue;
        const t = sh.bc7;
        for (let m = 0; m < Math.min(levels, t.levels.length); m++) {
          gl.compressedTexSubImage3D(gl.TEXTURE_2D_ARRAY, m, sh.x >> m, sh.y >> m, sh.layer, t.pw >> m, t.ph >> m, 1, fmt, t.levels[m]);
        }
      }
    } else {
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.RGBA8, 1, 1, 1);
      gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, 0, 1, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
    }
    params();

    // --- Pages RGBA (unité 1)
    gl.activeTexture(gl.TEXTURE1);
    const r = gl.createTexture()!;
    this.textures.push(r);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, r);
    const rgbaLayers = Math.max(1, layers - compressedLayers);
    gl.texStorage3D(gl.TEXTURE_2D_ARRAY, Math.floor(Math.log2(rgbaSize)) + 1, gl.RGBA8, rgbaSize, rgbaSize, rgbaLayers);
    // Les planches ne couvrent qu'une partie des pages : on les efface d'abord sur la carte
    // graphique (rapide), sinon le navigateur le fait lui-même avant la première copie partielle,
    // plus lentement, avec un avertissement dans la console.
    const fb = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
    for (let l = 0; l < rgbaLayers; l++) {
      gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, r, 0, l);
      gl.clearBufferfv(gl.COLOR, 0, [0, 0, 0, 0]);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(fb);
    for (const sh of sheets) {
      // pas de close() : les planches sont gardées en cache et resservent à la bataille suivante
      if (sh.bitmap) gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, sh.x, sh.y, sh.layer - compressedLayers, sh.bitmap.width, sh.bitmap.height, 1, gl.RGBA, gl.UNSIGNED_BYTE, sh.bitmap);
    }
    gl.generateMipmap(gl.TEXTURE_2D_ARRAY); // net quand on dézoome beaucoup
    params();
    gl.activeTexture(gl.TEXTURE0);
    gl.useProgram(this.program);
    gl.uniform1f(this.uSplit, compressedLayers);
  }

  private grow(min: number) {
    let cap = Math.max(this.capacity, 1024);
    while (cap < min) cap *= 2;
    const old = this.u8;
    this.data = new ArrayBuffer(cap * STRIDE);
    this.f32 = new Float32Array(this.data);
    this.u32 = new Uint32Array(this.data);
    this.u8 = new Uint8Array(this.data);
    if (old) this.u8.set(old.subarray(0, this.count * STRIDE));
    this.capacity = cap;
    const gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instanceBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
  }

  begin() {
    this.count = 0;
  }

  /**
   * Réserve n instances et renvoie l'index de la première. Écrire ensuite directement
   * dans f32 / u32 au mot index * 10 : [a, b, c, d, tx, ty] en flottants, puis
   * uv0, uv1, couleur multipliée, couleur ajoutée + page déjà encodés (voir packRegion).
   */
  alloc(n: number): number {
    if (this.count + n > this.capacity) this.grow(this.count + n);
    const i = this.count;
    this.count += n;
    return i;
  }

  /** Efface l'écran puis envoie toutes les instances en un seul appel. */
  draw(view: View, clear: [number, number, number]) {
    const gl = this.gl;
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(clear[0], clear[1], clear[2], 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (this.count === 0) return;
    gl.uniform4f(this.uView, view.sx, view.sy, view.ox, view.oy);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instanceBuffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.u8, 0, this.count * STRIDE);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, this.count);
  }
}

function link(gl: WebGL2RenderingContext, vs: string, fs: string): WebGLProgram {
  const compile = (type: number, src: string) => {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? 'shader');
    return s;
  };
  const p = gl.createProgram()!;
  gl.attachShader(p, compile(gl.VERTEX_SHADER, vs));
  gl.attachShader(p, compile(gl.FRAGMENT_SHADER, fs));
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) ?? 'link');
  return p;
}
