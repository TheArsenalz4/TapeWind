import { mount } from 'svelte'
import '@fontsource/familjen-grotesk/latin-400.css'
import '@fontsource/familjen-grotesk/latin-500.css'
import './app.css'
import App from './App.svelte'
import { loadLanguage } from './lib/language.svelte'

await loadLanguage()

const app = mount(App, {
  target: document.getElementById('app')!,
})

export default app
