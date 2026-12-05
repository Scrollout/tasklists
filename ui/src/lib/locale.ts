import { isLocale, overwriteGetLocale } from '#lib/paraglide/runtime.js';

const LANG_PARAM = 'lang';

/** Selects the locale from `?lang=` (e.g. `en-XA` for the pseudo-locale run); default `en`. */
export function initLocale(search: string): void {
  const requested = new URLSearchParams(search).get(LANG_PARAM);
  if (requested !== null && isLocale(requested)) {
    overwriteGetLocale(() => requested);
  }
}
