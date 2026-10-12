// CutScene.as : prologues et fins des héros. Une page par stop() de la timeline ;
// « Suivant » joue la page suivante, « Fermer » quitte (à la dernière image, Suivant aussi).
import type { FlashUi } from 'flash-toolkit/runtime/flash';
import type { ScreenLayer } from './screen';

export function playCutscene(flash: FlashUi, screen: ScreenLayer, symbol: string, onClose?: () => void) {
  const cs = flash.create(symbol);
  screen.show(cs, { base: true }); // plein écran, fond noir
  cs.gotoAndPlay(1);
  const close = () => { screen.hide(cs); onClose?.(); };
  cs.get('btn_next').onClick(() => {
    if (cs.currentFrame >= cs.totalFrames) close();
    else cs.gotoAndPlay(cs.currentFrame + 1);
  });
  cs.get('btn_close').onClick(close);
  return cs;
}

/** PopInfoMenu : fenêtre d'information fixe (worldmap_first_popup_mc, worldmap_ending_note_mc). */
export function showInfo(flash: FlashUi, screen: ScreenLayer, symbol: string) {
  const p = flash.create(symbol);
  p.gotoAndStop(1);
  screen.show(p);
  p.get('btn_close').onClick(() => screen.hide(p));
  return p;
}
