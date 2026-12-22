import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { Analysis } from './engine.ts'
import { defaultOption, EMPTY_REEL, FULL_REEL, mayNotPlay, reelRadius, toOptions } from './options.ts'
import { errorText, folderName, formatDuration, formatSize, progressText, updateText } from './text.ts'

const analysis = (videos: Analysis['videos'], audio: Analysis['audio'] = null): Analysis => ({
  id: 'x',
  title: 't',
  thumbnail: null,
  duration: 10,
  videos,
  audio,
})

test('tape length follows the square root of the size, with a minimum', () => {
  const { videos, audios } = toOptions(
    analysis([{ quality: 2160, size: 1000 }, { quality: 720, size: 250 }, { quality: 144, size: null }], {
      mp3Size: 1,
      m4aSize: 90,
    }),
  )
  assert.deepEqual(videos.map((v) => v.length), [1, 0.5, 0.1])
  assert.deepEqual(audios.map((a) => a.length), [0.1, 0.3])
})

test('passing tape from one reel to the other keeps the same amount', () => {
  assert.equal(reelRadius(0), EMPTY_REEL)
  assert.equal(reelRadius(1), FULL_REEL)
  const area = (amount: number) => reelRadius(amount) ** 2 - EMPTY_REEL ** 2
  for (const done of [0.1, 0.5, 0.9]) {
    assert.ok(Math.abs(area(0.6 * (1 - done)) + area(0.6 * done) - area(0.6)) < 1e-9)
  }
})

test('chooses the best quality that plays everywhere', () => {
  const pick = (qualities: number[], audio = false) => {
    const sizes = audio ? { mp3Size: 1, m4aSize: 1 } : null
    const { videos, audios } = toOptions(analysis(qualities.map((quality) => ({ quality, size: 1 })), sizes))
    return defaultOption(videos, audios)?.id
  }
  assert.equal(pick([2160, 1080, 720]), 'video-1080')
  assert.equal(pick([480, 360]), 'video-480')
  assert.equal(pick([2160, 1440]), 'video-1440')
  assert.equal(pick([], true), 'mp3')
  assert.equal(pick([]), undefined)
})

test('warns only above 1080p', () => {
  assert.deepEqual([{ video: 1440 }, { video: 1080 }, 'mp3' as const].map(mayNotPlay), [true, false, false])
})

test('formats sizes and durations in Spanish', () => {
  assert.deepEqual([292_480_667, 1_479_000_000, 3_870_000, null].map(formatSize), [
    '292 MB',
    '1,5 GB',
    '3,9 MB',
    'peso desconocido',
  ])
  assert.deepEqual([635, 5, 3723].map(formatDuration), ['10:35', '0:05', '1:02:03'])
})

test('describes the progress', () => {
  assert.equal(progressText(null), 'Preparando la descarga')
  assert.equal(
    progressText({ stage: 'downloading', downloaded: 120e6, total: 240e6 }),
    'Descargando, 120 de 240 MB',
  )
  assert.equal(
    progressText({ stage: 'downloading', downloaded: 500e6, total: 1.5e9 }),
    'Descargando, 0,5 de 1,5 GB',
  )
  assert.equal(progressText({ stage: 'converting' }), 'Convirtiendo a MP3')
})

test('names the folder and the update', () => {
  assert.equal(folderName({ name: null, path: 'C:\\Users\\x\\Downloads' }), 'Descargas')
  assert.equal(folderName({ name: 'Música', path: 'D:\\Música' }), 'Música')
  assert.match(updateText({ version: '2026.12.12', updated: true }), /actualizado.*2026\.12\.12/)
  assert.match(updateText({ version: '2026.12.12', updated: false }), /ya está al día/)
})

test('says nothing after cancelling', () => {
  assert.equal(errorText({ kind: 'cancelled' }), null)
  assert.match(errorText({ kind: 'private' }) ?? '', /privado/)
})
