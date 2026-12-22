import { Channel, invoke } from '@tauri-apps/api/core'

// These types mirror the ones in src-tauri/engine. Sizes are in bytes.

export interface VideoOption {
  quality: number
  size: number | null
}

export interface Analysis {
  id: string
  title: string
  thumbnail: string | null
  duration: number | null
  videos: VideoOption[]
  audio: { mp3Size: number | null; m4aSize: number | null } | null
}

export type Choice = { video: number } | 'mp3' | 'm4a'

export type Progress =
  | { stage: 'downloading'; downloaded: number; total: number | null }
  | { stage: 'merging' }
  | { stage: 'converting' }

export interface Saved {
  path: string
  alreadyExisted: boolean
}

/** The name is null for the Downloads folder of the system. */
export interface Folder {
  name: string | null
  path: string
}

export interface Update {
  version: string
  updated: boolean
}

export type EngineError =
  | {
      kind:
        | 'invalidLink'
        | 'private'
        | 'unavailable'
        | 'ageRestricted'
        | 'regionBlocked'
        | 'live'
        | 'offline'
        | 'rejected'
        | 'noSpace'
        | 'cannotWrite'
        | 'cancelled'
    }
  | { kind: 'unexpected'; detail: string }

export const analyze = (link: string) => invoke<Analysis>('analyze', { link })

export const download = (choice: Choice, onProgress: (progress: Progress) => void) =>
  invoke<Saved>('download', { choice, onProgress: new Channel<Progress>(onProgress) })

export const cancel = () => invoke<void>('cancel')

export const currentFolder = () => invoke<Folder>('current_folder')

/** Shows the dialog of the system. Returns the same folder if it was closed. */
export const chooseFolder = (title: string) => invoke<Folder>('choose_folder', { title })

export type Theme = 'system' | 'light' | 'dark'

export const currentTheme = () => invoke<Theme>('current_theme')

export const setTheme = (theme: Theme) => invoke<void>('set_theme', { theme })

/** Null until the person chooses one. */
export const currentLanguage = () => invoke<'es' | 'en' | null>('current_language')

export const setLanguage = (language: 'es' | 'en') => invoke<void>('set_language', { language })

export const updateEngine = () => invoke<Update>('update_engine')

export const openFolder = () => invoke<void>('open_folder')

/** Rust sends an object with a kind. Anything else is a problem of the app itself. */
export function toEngineError(error: unknown): EngineError {
  if (typeof error === 'object' && error !== null && 'kind' in error) return error as EngineError
  return { kind: 'unexpected', detail: String(error) }
}
