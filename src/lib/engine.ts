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
        | 'cancelled'
    }
  | { kind: 'unexpected'; detail: string }

export const analyze = (link: string) => invoke<Analysis>('analyze', { link })

export const download = (choice: Choice, onProgress: (progress: Progress) => void) =>
  invoke<Saved>('download', { choice, onProgress: new Channel<Progress>(onProgress) })

export const cancel = () => invoke<void>('cancel')

export const openFolder = () => invoke<void>('open_folder')

/** Rust sends an object with a kind. Anything else is a problem of the app itself. */
export function toEngineError(error: unknown): EngineError {
  if (typeof error === 'object' && error !== null && 'kind' in error) return error as EngineError
  return { kind: 'unexpected', detail: String(error) }
}
