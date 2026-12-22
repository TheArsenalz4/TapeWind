import type { Analysis, Choice } from './engine.ts'

/** One tape on the screen. */
export interface Option {
  id: string
  label: string
  choice: Choice
  size: number | null
  /** How much of the available width the tape takes, from 0.1 to 1 */
  length: number
}

const MIN_LENGTH = 0.1

export function toOptions(analysis: Analysis): { videos: Option[]; audios: Option[] } {
  const videos = analysis.videos.map(({ quality, size }) => ({
    id: `video-${quality}`,
    label: `${quality}p`,
    choice: { video: quality } as Choice,
    size,
  }))
  const audios = analysis.audio
    ? [
        { id: 'mp3', label: 'MP3', choice: 'mp3' as Choice, size: analysis.audio.mp3Size },
        { id: 'm4a', label: 'M4A', choice: 'm4a' as Choice, size: analysis.audio.m4aSize },
      ]
    : []

  const biggest = Math.max(1, ...[...videos, ...audios].map((option) => option.size ?? 0))
  // Square root, because at real scale the MP3 next to a 4K video would be invisible
  const withLength = (option: Omit<Option, 'length'>) => ({
    ...option,
    length: Math.max(MIN_LENGTH, Math.sqrt((option.size ?? 0) / biggest)),
  })
  return { videos: videos.map(withLength), audios: audios.map(withLength) }
}

/** The best quality that plays everywhere, or the closest one the video has. */
export function defaultOption(videos: Option[], audios: Option[]): Option | undefined {
  const quality = (option: Option) => (typeof option.choice === 'object' ? option.choice.video : 0)
  return videos.find((option) => quality(option) <= 1080) ?? videos.at(-1) ?? audios[0]
}

/** Above 1080p YouTube has no H.264, and some players do not open the rest. */
export const mayNotPlay = (choice: Choice) => typeof choice === 'object' && choice.video > 1080

/** Radius of a reel with nothing on it, and with all the tape that fits. */
export const EMPTY_REEL = 20
export const FULL_REEL = 50

/**
 * Radius of a reel that holds some tape, from 0 to 1. Tape covers an area, like in a real
 * cassette, so the radius grows fast at first and slowly at the end.
 */
export const reelRadius = (amount: number) =>
  Math.sqrt(EMPTY_REEL ** 2 + amount * (FULL_REEL ** 2 - EMPTY_REEL ** 2))
