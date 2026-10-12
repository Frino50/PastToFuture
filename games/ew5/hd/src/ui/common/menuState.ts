// Message qui s'efface en haut des écrans Vue (UtilityManager.messagePop : 100 images à
// 22 images par seconde, fondu sur les 20 dernières).
import { ref } from 'vue';

export const toast = ref<{ text: string; key: number } | null>(null);
let timer = 0, key = 0;

export function showToast(text: string) {
  toast.value = { text, key: ++key };
  clearTimeout(timer);
  timer = window.setTimeout(() => { toast.value = null; }, (100 / 22) * 1000);
}
