import type { EngineError, Folder, Progress, Update } from './engine.ts'

const number = (value: number, decimals: number) =>
  value.toLocaleString('es', { maximumFractionDigits: decimals })

export function formatSize(bytes: number | null): string {
  if (bytes === null) return 'peso desconocido'
  const mb = bytes / 1e6
  if (mb >= 1000) return `${number(mb / 1000, 1)} GB`
  return `${number(mb, mb < 10 ? 1 : 0)} MB`
}

export function formatDuration(seconds: number): string {
  const total = Math.round(seconds)
  const h = Math.floor(total / 3600)
  const m = Math.floor((total % 3600) / 60)
  const pad = (value: number) => String(value).padStart(2, '0')
  return h ? `${h}:${pad(m)}:${pad(total % 60)}` : `${m}:${pad(total % 60)}`
}

export function progressText(progress: Progress | null): string {
  if (!progress) return 'Preparando la descarga'
  if (progress.stage === 'merging') return 'Uniendo video y audio'
  if (progress.stage === 'converting') return 'Convirtiendo a MP3'
  const { downloaded, total } = progress
  if (total === null) return `Descargando, ${formatSize(downloaded)}`
  // Both numbers share the unit of the total: "120 de 240 MB"
  const [size, unit] = formatSize(total).split(' ')
  const done = number(downloaded / (unit === 'GB' ? 1e9 : 1e6), unit === 'GB' ? 1 : 0)
  return `Descargando, ${done} de ${size} ${unit}`
}

export const folderName = (folder: Folder | null) => folder?.name ?? 'Descargas'

export const updateText = ({ version, updated }: Update) =>
  updated ? `Motor actualizado a la versión ${version}` : `El motor ya está al día, versión ${version}`

const ERRORS: Record<Exclude<EngineError['kind'], 'cancelled'>, string> = {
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
}

/** Null when there is nothing to tell: the person already knows they cancelled. */
export const errorText = (error: EngineError) =>
  error.kind === 'cancelled' ? null : ERRORS[error.kind]
