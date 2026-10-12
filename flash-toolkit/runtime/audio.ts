// Sons et musiques (comme un SoundManager Flash) avec la Web Audio API.
// - Les fichiers (public/assets/sfx/<nom>.mp3|wav) sont chargés à la demande puis gardés.
// - Volumes à 4 crans comme l'original (0, 1/4, 1/2, 1) pour la musique et les effets.
// - Limiteur : un même son ne se superpose pas plus de MAX_SAME fois, et pas plus d'une
//   fois toutes les MIN_GAP secondes (avec des centaines d'unités, ce serait une bouillie).
// - Les navigateurs bloquent le son avant la première interaction : le contexte audio n'est
//   créé qu'au premier clic ou à la première touche (sinon avertissement dans la console).

const MAX_SAME = 4;
const MIN_GAP = 0.04;
const LEVELS = [0, 0.25, 0.5, 1];

export class AudioManager {
  private ctx: AudioContext | null = null;
  private sfxGain!: GainNode;
  private bgmGain!: GainNode;
  private formats: Record<string, string> = {};
  private buffers = new Map<string, Promise<AudioBuffer | null>>();
  private playing = new Map<string, { count: number; last: number }>();
  private bgm: { name: string; src: AudioBufferSourceNode; gain: GainNode } | null = null;
  private wantedBgm: string | null = null;
  /** crans de volume 0..3 (DataManager : bgm_volume, se_volume) */
  bgmLevel = 3;
  sfxLevel = 3;

  constructor(public base = '/assets/sfx') {}

  private started = false;

  /** Charge la liste des sons ; le son lui-même démarre au premier geste du joueur (start). */
  async init() {
    if (this.started) return; // déjà prêt (rechargement à chaud)
    this.started = true;
    this.formats = await (await fetch(`${this.base}/index.json`)).json();
    // premier geste : création du contexte ; ensuite, reprise s'il a été suspendu (onglet en arrière-plan…)
    const onGesture = () => {
      if (!this.ctx) this.start();
      else if (this.ctx.state === 'suspended') void this.ctx.resume().then(() => { if (this.wantedBgm && !this.bgm) this.playBgm(this.wantedBgm); });
    };
    for (const ev of ['pointerdown', 'keydown']) window.addEventListener(ev, onGesture, { passive: true });
  }

  /** Crée le contexte audio pendant un geste du joueur (autorisé par le navigateur) et lance la musique demandée. */
  private start() {
    if (this.ctx) return;
    const ctx = new AudioContext();
    this.ctx = ctx;
    this.sfxGain = ctx.createGain();
    this.bgmGain = ctx.createGain();
    this.sfxGain.connect(ctx.destination);
    this.bgmGain.connect(ctx.destination);
    this.applyLevels();
    const play = () => { if (this.wantedBgm && !this.bgm) this.playBgm(this.wantedBgm); };
    if (ctx.state === 'suspended') void ctx.resume().then(play); else play();
  }

  applyLevels() {
    if (!this.ctx) return;
    this.sfxGain.gain.value = LEVELS[this.sfxLevel] ?? 1;
    this.bgmGain.gain.value = (LEVELS[this.bgmLevel] ?? 1) * 0.6;
  }

  private load(name: string): Promise<AudioBuffer | null> {
    let p = this.buffers.get(name);
    if (!p) {
      const ext = this.formats[name];
      // avant le premier geste il n'y a pas encore de contexte pour décoder : rien n'est gardé
      if (!this.ctx) return Promise.resolve(null);
      p = !ext
        ? Promise.resolve(null)
        : fetch(`${this.base}/${name}.${ext}`).then((r) => r.arrayBuffer()).then((b) => this.ctx!.decodeAudioData(b)).catch(() => null);
      this.buffers.set(name, p);
    }
    return p;
  }

  /** Précharge une liste de sons (ceux d'un niveau) pour éviter un retard au premier coup. */
  preload(names: Iterable<string>) {
    for (const n of names) void this.load(n);
  }

  /** playSoundEffect(nom, volume) */
  play(name: string, volume = 1) {
    const ctx = this.ctx;
    if (!ctx || ctx.state !== 'running' || this.sfxLevel === 0 || !this.formats[name]) return;
    const now = ctx.currentTime;
    const st = this.playing.get(name) ?? { count: 0, last: -1 };
    if (st.count >= MAX_SAME || now - st.last < MIN_GAP) return;
    st.count++;
    st.last = now;
    this.playing.set(name, st);
    void this.load(name).then((buf) => {
      if (!buf) { st.count--; return; }
      const src = ctx.createBufferSource();
      src.buffer = buf;
      const g = ctx.createGain();
      g.gain.value = volume;
      src.connect(g).connect(this.sfxGain);
      src.onended = () => { st.count--; };
      src.start();
    });
  }

  /** Musique en boucle, avec un fondu enchaîné si un autre morceau jouait. */
  playBgm(name: string, loop = true) {
    this.wantedBgm = name;
    const ctx = this.ctx;
    if (!ctx) return;
    if (this.bgm?.name === name) return;
    this.stopBgm(0.6);
    if (ctx.state !== 'running') return; // relancée quand le contexte démarre (start)
    void this.load(name).then((buf) => {
      if (!buf || this.wantedBgm !== name) return;
      const src = ctx.createBufferSource();
      src.buffer = buf;
      src.loop = loop;
      const g = ctx.createGain();
      g.gain.setValueAtTime(0, ctx.currentTime);
      g.gain.linearRampToValueAtTime(1, ctx.currentTime + 0.6);
      src.connect(g).connect(this.bgmGain);
      src.start();
      this.bgm = { name, src, gain: g };
    });
  }

  stopBgm(fade = 0.4) {
    const ctx = this.ctx, b = this.bgm;
    if (!ctx || !b) return;
    b.gain.gain.cancelScheduledValues(ctx.currentTime);
    b.gain.gain.setValueAtTime(b.gain.gain.value, ctx.currentTime);
    b.gain.gain.linearRampToValueAtTime(0, ctx.currentTime + fade);
    b.src.stop(ctx.currentTime + fade + 0.05);
    this.bgm = null;
  }
}

export const audio = new AudioManager();
