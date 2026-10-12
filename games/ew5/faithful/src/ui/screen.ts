// Couche des écrans Flash d'origine (carte du monde, zones, boîtes de dialogue, menu,
// résultats…) : chaque écran est posé sur une scène de 700 × 476 (taille du jeu Flash),
// mise à l'échelle de la fenêtre et centrée, avec des bandes noires si besoin.
import type { Clip } from 'flash-toolkit/runtime/flash';

export const STAGE_W = 700;
export const STAGE_H = 476;

interface Shown { clip: Clip; wrap: HTMLDivElement }

export class ScreenLayer {
  readonly el: HTMLDivElement;
  /** écrans affichés, du dessous au dessus */
  readonly shown: Shown[] = [];

  constructor(parent: HTMLElement) {
    this.el = document.createElement('div');
    this.el.className = 'screens';
    parent.appendChild(this.el);
    window.addEventListener('resize', () => this.layout());
    // la taille peut changer sans événement « resize » (panneau masqué, onglet en arrière-plan)
    new ResizeObserver(() => this.layout()).observe(document.documentElement);
  }

  /**
   * Affiche un écran. base : écran plein (fond noir derrière la scène) ; dim : voile sombre
   * derrière (boîte de dialogue) ; passThrough : laisse passer les clics (animation de fin).
   */
  show(clip: Clip, opts: { base?: boolean; dim?: boolean; passThrough?: boolean } = {}) {
    const wrap = document.createElement('div');
    wrap.className = 'screen' + (opts.base ? ' base' : '') + (opts.dim ? ' dim' : '') + (opts.passThrough ? ' pass' : '');
    const stage = document.createElement('div');
    stage.className = 'stage';
    stage.appendChild(clip.el);
    wrap.appendChild(stage);
    this.el.appendChild(wrap);
    this.shown.push({ clip, wrap });
    this.layout();
    return clip;
  }

  hide(clip: Clip) {
    const i = this.shown.findIndex((s) => s.clip === clip);
    if (i < 0) return;
    this.shown[i].clip.stop();
    this.shown[i].wrap.remove();
    this.shown.splice(i, 1);
  }

  clear() {
    for (const s of [...this.shown]) this.hide(s.clip);
  }

  private layout() {
    const s = Math.min(window.innerWidth / STAGE_W, window.innerHeight / STAGE_H);
    const x = (window.innerWidth - STAGE_W * s) / 2, y = (window.innerHeight - STAGE_H * s) / 2;
    for (const { wrap } of this.shown) {
      const stage = wrap.firstElementChild as HTMLDivElement;
      stage.style.transform = `translate(${x}px, ${y}px) scale(${s})`;
    }
  }
}
