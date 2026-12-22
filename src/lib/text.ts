import type { EngineError, Folder, Progress, Theme, Update } from './engine.ts'

export type Language = 'es' | 'en'

type ErrorKind = Exclude<EngineError['kind'], 'cancelled'>

/** What changes from one language to another. TypeScript fails if one is missing. */
interface Words {
  /** For the format of numbers */
  locale: string
  pasteLink: string
  search: string
  searching: string
  noVideo: string
  videoFound: string
  whatToDownload: string
  video: string
  audio: string
  mayNotPlay: string
  downloads: string
  savesIn: (folder: string) => string
  savedIn: (folder: string) => string
  alreadyIn: (folder: string) => string
  changeFolder: string
  chooseFolder: string
  openFolder: string
  download: (option: string) => string
  progress: string
  preparing: string
  downloading: (done: string, total?: string) => string
  merging: string
  converting: string
  cancel: string
  cancelling: string
  done: string
  unknownSize: string
  updateEngine: string
  updating: string
  updated: (version: string) => string
  upToDate: (version: string) => string
  details: string
  theme: string
  themes: Record<Theme, string>
  language: string
  errors: Record<ErrorKind, string>
}

const es: Words = {
  locale: 'es',
  pasteLink: 'Pega un link de YouTube',
  search: 'Buscar',
  searching: 'Buscando el video',
  noVideo: 'Aquí aparecerá tu video',
  videoFound: 'Video encontrado',
  whatToDownload: 'Qué descargar',
  video: 'Video MP4',
  audio: 'Solo audio',
  mayNotPlay: 'Puede que QuickTime no lo abra. Usa VLC si no se reproduce',
  downloads: 'Descargas',
  savesIn: (folder) => `Se guarda en ${folder}`,
  savedIn: (folder) => `Guardado en ${folder}`,
  alreadyIn: (folder) => `Ese archivo ya estaba en ${folder}`,
  changeFolder: 'Cambiar carpeta',
  chooseFolder: 'Elige dónde guardar',
  openFolder: 'Abrir carpeta',
  download: (option) => `Descargar ${option}`,
  progress: 'Descarga',
  preparing: 'Preparando la descarga',
  downloading: (done, total) => `Descargando, ${done}${total ? ` de ${total}` : ''}`,
  merging: 'Uniendo video y audio',
  converting: 'Convirtiendo a MP3',
  cancel: 'Cancelar',
  cancelling: 'Cancelando',
  done: 'Listo',
  unknownSize: 'peso desconocido',
  updateEngine: 'Actualizar motor',
  updating: 'Actualizando el motor',
  updated: (version) => `Motor actualizado a la versión ${version}`,
  upToDate: (version) => `El motor ya está al día, versión ${version}`,
  details: 'Ver detalle',
  theme: 'Tema',
  themes: { system: 'Automático', light: 'Claro', dark: 'Oscuro' },
  language: 'Idioma',
  errors: {
    invalidLink: 'Ese link no es de un video de YouTube. Revísalo y pégalo de nuevo',
    private: 'Este video es privado. Prueba con otro link',
    unavailable: 'Este video ya no está disponible. Prueba con otro link',
    ageRestricted:
      'YouTube pide iniciar sesión para ver este video y Tapewind no puede hacerlo. Prueba con otro link',
    regionBlocked: 'Este video no se puede ver en tu país. Prueba con otro link',
    live: 'Este video se está transmitiendo en vivo. Vuelve a intentar cuando termine',
    offline: 'No hay conexión. Revisa tu internet y vuelve a intentar',
    rejected: 'YouTube rechazó la descarga. Actualiza el motor y vuelve a intentar',
    noSpace: 'No queda espacio en esta carpeta. Elige otra o libera espacio',
    cannotWrite: 'No se puede guardar en esta carpeta. Elige otra',
    unexpected: 'Algo falló y no sabemos qué fue. Vuelve a intentar',
  },
}

const en: Words = {
  locale: 'en-US',
  pasteLink: 'Paste a YouTube link',
  search: 'Search',
  searching: 'Finding the video',
  noVideo: 'Your video will appear here',
  videoFound: 'Video found',
  whatToDownload: 'What to download',
  video: 'MP4 video',
  audio: 'Audio only',
  mayNotPlay: 'QuickTime may not open it. Use VLC if it does not play',
  downloads: 'Downloads',
  savesIn: (folder) => `Saves to ${folder}`,
  savedIn: (folder) => `Saved to ${folder}`,
  alreadyIn: (folder) => `That file was already in ${folder}`,
  changeFolder: 'Change folder',
  chooseFolder: 'Choose where to save',
  openFolder: 'Open folder',
  download: (option) => `Download ${option}`,
  progress: 'Download',
  preparing: 'Preparing the download',
  downloading: (done, total) => `Downloading, ${done}${total ? ` of ${total}` : ''}`,
  merging: 'Merging video and audio',
  converting: 'Converting to MP3',
  cancel: 'Cancel',
  cancelling: 'Cancelling',
  done: 'Done',
  unknownSize: 'unknown size',
  updateEngine: 'Update engine',
  updating: 'Updating the engine',
  updated: (version) => `Engine updated to version ${version}`,
  upToDate: (version) => `The engine is up to date, version ${version}`,
  details: 'See details',
  theme: 'Theme',
  themes: { system: 'Automatic', light: 'Light', dark: 'Dark' },
  language: 'Language',
  errors: {
    invalidLink: 'That link is not a YouTube video. Check it and paste it again',
    private: 'This video is private. Try another link',
    unavailable: 'This video is no longer available. Try another link',
    ageRestricted:
      'YouTube asks you to sign in to watch this video, and Tapewind cannot do that. Try another link',
    regionBlocked: 'This video cannot be watched in your country. Try another link',
    live: 'This video is streaming live. Try again when it ends',
    offline: 'There is no connection. Check your internet and try again',
    rejected: 'YouTube rejected the download. Update the engine and try again',
    noSpace: 'There is no space left in this folder. Choose another one or free up space',
    cannotWrite: 'Cannot save in this folder. Choose another one',
    unexpected: 'Something failed and we do not know what. Try again',
  },
}

export function createText(language: Language) {
  const words = language === 'es' ? es : en

  const number = (value: number, decimals: number) =>
    value.toLocaleString(words.locale, { maximumFractionDigits: decimals })

  function size(bytes: number | null): string {
    if (bytes === null) return words.unknownSize
    const mb = bytes / 1e6
    if (mb >= 1000) return `${number(mb / 1000, 1)} GB`
    return `${number(mb, mb < 10 ? 1 : 0)} MB`
  }

  function progressOf(progress: Progress | null): string {
    if (!progress) return words.preparing
    if (progress.stage === 'merging') return words.merging
    if (progress.stage === 'converting') return words.converting
    const { downloaded, total } = progress
    if (total === null) return words.downloading(size(downloaded))
    // Both numbers share the unit of the total: "120 de 240 MB"
    const inGb = total >= 1e9
    return words.downloading(number(downloaded / (inGb ? 1e9 : 1e6), inGb ? 1 : 0), size(total))
  }

  return {
    ...words,
    size,
    progressOf,
    folderName: (folder: Folder | null) => folder?.name ?? words.downloads,
    updateResult: ({ version, updated }: Update) =>
      updated ? words.updated(version) : words.upToDate(version),
    /** Null when there is nothing to tell: the person already knows they cancelled. */
    errorOf: (error: EngineError) => (error.kind === 'cancelled' ? null : words.errors[error.kind]),
  }
}

/** Spanish for people who use the computer in Spanish, English for everyone else. */
export const systemLanguage = (locale: string): Language =>
  locale.toLowerCase().startsWith('es') ? 'es' : 'en'

export function formatDuration(seconds: number): string {
  const total = Math.round(seconds)
  const h = Math.floor(total / 3600)
  const m = Math.floor((total % 3600) / 60)
  const pad = (value: number) => String(value).padStart(2, '0')
  return h ? `${h}:${pad(m)}:${pad(total % 60)}` : `${m}:${pad(total % 60)}`
}
