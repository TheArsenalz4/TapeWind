import { currentLanguage, setLanguage } from './engine'
import { createText, systemLanguage, type Language } from './text'

let language = $state<Language>(systemLanguage(navigator.language))
const text = $derived(createText(language))

/** The texts in the current language. Call it where it is used, so it stays up to date. */
export const t = () => text

export const getLanguage = () => language

function show(next: Language) {
  language = next
  document.documentElement.lang = next
}

/** Before showing the app, so it does not start in one language and jump to another. */
export async function loadLanguage() {
  show((await currentLanguage().catch(() => null)) ?? language)
}

export function changeLanguage(next: Language) {
  show(next)
  setLanguage(next)
}
